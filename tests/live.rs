use std::collections::BTreeSet;

use fuce::{Catalog, Provider, TABLE, TRAINER, download_table, game_key, scan_steam};

#[test]
#[ignore = "requires public provider access; run manually"]
fn live_sources_and_download() {
    let dir = tempfile::tempdir().unwrap();
    let db_path = dir.path().join("catalog.sqlite");
    let mut store = Catalog::open(&db_path).unwrap();
    let mut selected = None;
    for provider in Provider::ALL {
        let rows = provider
            .fetch()
            .unwrap_or_else(|err| panic!("{}: {err:#}", provider.name()));
        store.replace(provider.name(), &rows).unwrap();
        println!("{}: {} source listings", provider.name(), rows.len());
        if provider == Provider::Minnowo {
            selected = rows.into_iter().find(|entry| entry.game == "Fate");
        }
    }
    let entry = selected.expect("Fate source listing");
    let file = download_table(&entry, &dir.path().join("files")).unwrap();
    store
        .record_file(&file, &entry.game, &entry.title, TABLE, Some(&entry))
        .unwrap();
    drop(store);
    let offline = Catalog::open(&db_path).unwrap().entries().unwrap();
    let games = offline
        .iter()
        .map(|entry| game_key(&entry.game))
        .collect::<BTreeSet<_>>()
        .len();
    let trainers = offline.iter().filter(|entry| entry.kind == TRAINER).count();
    let tables = offline
        .iter()
        .filter(|entry| entry.kind == TABLE && entry.provider != "Local")
        .count();
    assert!(offline.iter().any(|copy| copy.provider == "Local"
        && copy.page == entry.page
        && copy.revision == entry.revision
        && copy.digest == entry.digest
        && copy.path.is_some()));
    println!(
        "{games} normalized game keys, {trainers} trainer listings, {tables} table files, 1 verified local copy"
    );
}

#[test]
#[ignore = "requires a Steam installation"]
fn installed_steam_library() {
    let scan = scan_steam();
    println!(
        "Steam: {} manifests with installed directories; {} issues",
        scan.games.len(),
        scan.issues.len()
    );
    assert!(!scan.games.is_empty());
    assert!(scan.games.iter().any(|game| game.build.is_some()));
}
