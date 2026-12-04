use std::collections::BTreeSet;

use fuce::{
    Catalog, Entry, Provider, SAVE_EDITOR, TABLE, TRAINER, download_table, game_key,
    is_source_page, scan_steam,
};

fn seed() -> Vec<Entry> {
    serde_json::from_str(include_str!(
        "../impulse/crates/client/src/catalog_seed.json"
    ))
    .unwrap()
}

#[test]
fn save_editor_links_restrict_publisher_and_vetted_guides() {
    let provider = Provider::by_name("Universal Save Editor").unwrap();
    assert_eq!(provider.license(), Some("GPL-3.0"));
    assert!(is_source_page(
        "https://universalsaveeditor.com/darkwood-save-editor/"
    ));
    for rejected in [
        "http://universalsaveeditor.com/darkwood-save-editor/",
        "https://universalsaveeditor.com.evil.example/darkwood-save-editor/",
        "https://universalsaveeditor.com/darkwood-save-editor/?download=1",
        "https://universalsaveeditor.com/app/",
        "https://universalsaveeditor.com/barotrauma-save-editor/",
    ] {
        assert!(
            !is_source_page(rejected),
            "unexpected publisher link: {rejected}"
        );
    }
}

#[test]
fn embedded_catalog_contains_reviewed_sources() {
    let seed = seed();
    let tables: Vec<_> = seed.iter().filter(|entry| entry.kind == TABLE).collect();
    let keys: BTreeSet<_> = tables.iter().map(|entry| game_key(&entry.game)).collect();
    let digests: BTreeSet<_> = tables
        .iter()
        .filter_map(|entry| entry.digest.as_ref())
        .collect();
    let providers: BTreeSet<_> = seed.iter().map(|entry| &entry.provider).collect();
    for (provider, expected) in [("xv", 3), ("pedroVril", 1)] {
        let rows: Vec<_> = seed
            .iter()
            .filter(|entry| entry.provider == provider)
            .collect();
        assert_eq!(rows.len(), expected);
        assert!(rows.iter().all(|entry| entry.kind == TABLE
            && entry.page.as_deref().is_some_and(is_source_page)
            && entry.digest.is_some()
            && entry.revision.is_some()
            && entry.path.is_none()));
    }
    let guides: Vec<_> = seed
        .iter()
        .filter(|entry| entry.kind == SAVE_EDITOR)
        .collect();
    assert_eq!(guides.len(), 44);
    assert!(
        guides
            .iter()
            .all(|entry| entry.provider == Provider::SaveEditor.name()
                && entry.page.as_deref().is_some_and(is_source_page)
                && entry.revision.is_some()
                && entry.digest.is_none()
                && entry.path.is_none())
    );
    for (id, canonical_game) in [
        ("control", "Control Ultimate Edition"),
        ("prey", "Prey"),
        ("the-witcher-3", "The Witcher 3: Wild Hunt"),
    ] {
        let entry = guides.iter().find(|entry| entry.id == id).unwrap();
        assert_eq!(entry.game, canonical_game);
    }
    println!(
        "Embedded seed: {} providers, {} CT listings / {} hashes / {} normalized title keys, {} save-editor guides",
        providers.len(),
        tables.len(),
        digests.len(),
        keys.len(),
        guides.len()
    );
}

#[test]
#[ignore = "requires public access to the publisher's pinned catalog"]
fn live_save_editor_provider_matches_the_seed() {
    let provider = Provider::SaveEditor;
    let expected: Vec<_> = seed()
        .into_iter()
        .filter(|entry| entry.provider == provider.name())
        .collect();
    assert_eq!(expected.len(), 44);
    let fetched = provider.fetch().unwrap();
    assert_eq!(fetched, expected);

    let directory = tempfile::tempdir().unwrap();
    let database = directory.path().join("catalog.sqlite");
    Catalog::open(&database)
        .unwrap()
        .replace(provider.name(), &fetched)
        .unwrap();
    let restored = Catalog::open(&database).unwrap().entries().unwrap();
    assert_eq!(restored.len(), fetched.len());
    assert!(restored.iter().all(|entry| fetched.contains(entry)));
    assert!(download_table(&restored[0], directory.path()).is_err());
    println!(
        "Loaded and cached {} publisher guides from the pinned catalog",
        restored.len()
    );
}

#[test]
#[ignore = "requires public GitHub table files"]
fn added_sources_download_from_embedded_seed() {
    let directory = tempfile::tempdir().unwrap();
    let files = directory.path().join("files");
    let catalog = Catalog::open(&directory.path().join("catalog.sqlite")).unwrap();
    let rows: Vec<_> = seed()
        .into_iter()
        .filter(|entry| matches!(entry.provider.as_str(), "xv" | "pedroVril"))
        .collect();
    assert_eq!(rows.len(), 4);
    for entry in rows {
        let copy = download_table(&entry, &files).unwrap();
        let bytes = std::fs::read(&copy.path).unwrap();
        assert!(String::from_utf8_lossy(&bytes).contains("<CheatTable"));
        catalog
            .record_file(&copy, &entry.game, &entry.title, TABLE, Some(&entry))
            .unwrap();
        let saved = catalog
            .entries()
            .unwrap()
            .into_iter()
            .find(|saved| saved.game == entry.game)
            .unwrap();
        let inspection = fuce::inspect_table(&files, &saved).unwrap();
        assert!(inspection.entries > 0);
        println!(
            "{}: {} verified bytes, {} inspected entries",
            entry.game,
            bytes.len(),
            inspection.entries
        );
    }
}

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
#[ignore = "queries the public FLiNG indexes"]
fn live_fling_archive_coverage() {
    let archive = Provider::FlingArchive.fetch().unwrap();
    let current = Provider::Fling.fetch().unwrap();
    assert!(archive.iter().all(|row| row.path.is_none()
        && row.digest.is_none()
        && row.page.as_deref().is_some_and(fuce::is_source_page)));
    let dir = tempfile::tempdir().unwrap();
    let mut db = Catalog::open(&dir.path().join("catalog.sqlite")).unwrap();
    fuce::discovery::seed(&mut db).unwrap();
    let combined = current
        .into_iter()
        .chain(seed())
        .chain(db.entries().unwrap());
    let before: BTreeSet<_> = combined
        .filter(fuce::is_native_pc)
        .map(|row| game_key(&row.game))
        .collect();
    let keys: BTreeSet<_> = archive.iter().map(|row| game_key(&row.game)).collect();
    let mods = Provider::PcMods.fetch().unwrap();
    assert!(mods.iter().all(|row| row.path.is_none()
        && row.digest.is_none()
        && row.page.as_deref().is_some_and(fuce::is_source_page)));
    let with_mods: BTreeSet<_> = before
        .union(&keys)
        .cloned()
        .chain(mods.iter().map(|row| game_key(&row.game)))
        .collect();
    assert!(with_mods.contains("sol cesto"));
    println!(
        "{} combined native PC title keys after curated mods",
        with_mods.len()
    );
    println!(
        "{} old title keys, {} archive references, {} archive keys, {} new keys, {} combined keys",
        before.len(),
        archive.len(),
        keys.len(),
        keys.difference(&before).count(),
        keys.union(&before).count()
    );
}

#[test]
#[ignore = "requires the public FLiNG index and a pinned GitHub blob"]
fn live_fling_listing_and_pinned_table_download() {
    let links = Provider::Fling.fetch().unwrap();
    let fling_keys = links
        .iter()
        .map(|entry| game_key(&entry.game))
        .collect::<BTreeSet<_>>();
    assert!(links.iter().all(|entry| entry.kind == TRAINER
        && entry.page.is_some()
        && entry.path.is_none()
        && entry.digest.is_none()));
    println!(
        "FLiNG: {} public links, {} normalized title keys",
        links.len(),
        fling_keys.len()
    );
    let snapshots = seed();
    let table_keys: BTreeSet<_> = snapshots
        .iter()
        .filter(|entry| entry.kind == TABLE)
        .map(|entry| game_key(&entry.game))
        .collect();
    let guide_keys: BTreeSet<_> = snapshots
        .iter()
        .filter(|entry| entry.kind == SAVE_EDITOR)
        .map(|entry| game_key(&entry.game))
        .collect();
    let trainer_or_table: BTreeSet<_> = table_keys.union(&fling_keys).cloned().collect();
    println!(
        "Normalized title keys: {} overall, {} trainer links or CT, {} in both FLiNG and CT, {} save-editor-only",
        trainer_or_table.union(&guide_keys).count(),
        trainer_or_table.len(),
        table_keys.intersection(&fling_keys).count(),
        guide_keys.difference(&trainer_or_table).count()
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
