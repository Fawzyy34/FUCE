use std::collections::BTreeSet;

use fuce::{Catalog, Entry, Provider, TABLE, TRAINER, download_table, game_key, scan_steam};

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
#[ignore = "requires the public FLiNG index and a pinned GitHub blob"]
fn live_fling_listing_and_pinned_table_download() {
    let links = Provider::Fling.fetch().unwrap();
    let games = links
        .iter()
        .map(|entry| game_key(&entry.game))
        .collect::<BTreeSet<_>>()
        .len();
    assert!(links.iter().all(|entry| entry.kind == TRAINER
        && entry.page.is_some()
        && entry.path.is_none()
        && entry.digest.is_none()));
    println!(
        "FLiNG: {} public links, {games} normalized title keys",
        links.len()
    );

    let entry = Entry {
        provider: Provider::Jisopo.name().into(),
        id: "IAmAlive/IAmAlive_game.CT".into(),
        game: "I Am Alive".into(),
        title: "IAmAlive_game.CT".into(),
        kind: TABLE.into(),
        page: None,
        revision: Some("cf3777ed7489ee08ad7f9beed16bf5d1b1ff19c0".into()),
        digest: Some("22723421f9fe1d553aab6425cefdd4e135382765".into()),
        path: None,
    };
    let directory = tempfile::tempdir().unwrap();
    let file = download_table(&entry, directory.path()).unwrap();
    assert_eq!(file.path.metadata().unwrap().len(), 14_076);
    assert_eq!(file.sha256.len(), 64);
    println!("Jisopo: verified a 14,076-byte CT downloaded from the pinned Git revision");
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
