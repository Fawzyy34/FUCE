use std::collections::BTreeSet;

use fuce::{Catalog, Entry, Provider, SAVE_EDITOR, TABLE, TRAINER, discovery, game_key};

#[test]
fn reviewed_corpus_is_available_offline_and_exclusions_persist() {
    let directory = tempfile::tempdir().unwrap();
    let db_path = directory.path().join("catalog.sqlite");
    let mut db = Catalog::open(&db_path).unwrap();
    discovery::seed(&mut db).unwrap();
    let entries = db.entries().unwrap();
    let repos = db.approved_repos().unwrap();
    assert_eq!(repos.len(), 2);
    assert_eq!(entries.len(), 179);
    assert_eq!(
        entries
            .iter()
            .map(|entry| &entry.digest)
            .collect::<BTreeSet<_>>()
            .len(),
        179
    );
    assert!(
        entries
            .iter()
            .all(|entry| entry.kind == TABLE && discovery::page(entry).is_some())
    );

    let mut variants = vec![entries[0].clone(); 2];
    discovery::hide_mirrors(&mut variants);
    assert_eq!(variants.len(), 1);

    let excluded = &repos[0];
    let remaining = entries.len() - excluded.files.len();
    db.remove_discovered(&excluded.slug).unwrap();
    drop(db);
    let mut offline = Catalog::open(&db_path).unwrap();
    discovery::seed(&mut offline).unwrap();
    assert_eq!(offline.approved_repos().unwrap().len(), 1);
    assert_eq!(offline.entries().unwrap().len(), remaining);
}

#[test]
#[ignore = "queries public GitHub metadata and downloads one reviewed CT"]
fn github_discovery_review_and_verified_download() {
    let directory = tempfile::tempdir().unwrap();
    let mut db = Catalog::open(&directory.path().join("catalog.sqlite")).unwrap();
    let found = discovery::discover(&db, true).unwrap();
    let known: BTreeSet<_> = found
        .candidates
        .iter()
        .map(|candidate| candidate.slug.to_ascii_lowercase())
        .collect();
    assert_eq!(known.len(), found.candidates.len());
    assert!(known.len() >= 100, "{:?}", found.problems);
    let licenses = found
        .candidates
        .iter()
        .filter(|candidate| candidate.license().is_some())
        .count();
    println!(
        "{} unique repository candidates, {licenses} eligible license declarations, {} search errors",
        known.len(),
        found.problems.len()
    );
    let scanned: Vec<_> = found
        .candidates
        .iter()
        .filter_map(|candidate| candidate.table_count)
        .collect();
    assert!(!scanned.is_empty(), "{:?}", found.problems);
    println!(
        "{} automatic tree checks, {} distinct CT blobs by repository before review",
        scanned.len(),
        scanned.iter().sum::<usize>()
    );
    let cached = discovery::discover(&db, false).unwrap();
    assert_eq!(cached.candidates, found.candidates);
    assert!(cached.problems.is_empty());

    let review = discovery::review("xv/my-cheat-engine-tables").unwrap();
    assert_eq!(review.candidate.license(), Some("Unlicense"));
    assert!(!review.candidate.fork);
    let table = review
        .tables
        .iter()
        .find(|entry| game_key(&entry.game) == "aegis defenders")
        .unwrap();
    assert!(discovery::download(&db, table, directory.path()).is_err());
    let files = vec![discovery::ReviewedFile {
        path: table.id.clone(),
        game: "Aegis Defenders".into(),
    }];
    assert_eq!(review.activate(&files, &mut db).unwrap(), 1);
    let batch = discovery::synchronize(&mut db, true).unwrap();
    assert_eq!(batch.len(), 1);
    assert_eq!(*batch[0].result.as_ref().unwrap(), None);
    let current = db.entries().unwrap().pop().unwrap();
    let mut stale = current.clone();
    stale.revision = Some("0".repeat(40));
    db.replace(&stale.provider, std::slice::from_ref(&stale))
        .unwrap();
    let batch = discovery::synchronize(&mut db, true).unwrap();
    assert_eq!(*batch[0].result.as_ref().unwrap(), Some(1));
    let table = db.entries().unwrap().pop().unwrap();
    assert_eq!(table, current);
    let saved = discovery::download(&db, &table, directory.path()).unwrap();
    assert!(saved.path.is_file());
    db.remove_discovered("xv/my-cheat-engine-tables").unwrap();
    assert!(discovery::download(&db, &table, directory.path()).is_err());
}

#[test]
#[ignore = "downloads the reviewed public GitHub corpus to a temporary folder"]
fn approved_corpus_downloads_and_validates_every_table() {
    let directory = tempfile::tempdir().unwrap();
    let mut db = Catalog::open(&directory.path().join("catalog.sqlite")).unwrap();
    discovery::seed(&mut db).unwrap();
    let rows = db.entries().unwrap();
    let files = directory.path().join("files");
    let mut failures = Vec::new();
    for batch in rows.chunks(8) {
        let checked = std::thread::scope(|scope| {
            let jobs: Vec<_> = batch
                .iter()
                .map(|row| {
                    let path = &files;
                    let database = directory.path().join("catalog.sqlite");
                    scope.spawn(move || {
                        let db = Catalog::open(&database)?;
                        discovery::download(&db, row, path)
                    })
                })
                .collect();
            jobs.into_iter()
                .map(|job| job.join().unwrap())
                .collect::<Vec<_>>()
        });
        for (row, result) in batch.iter().zip(checked) {
            if let Err(error) = result {
                failures.push(format!("{} {}: {error:#}", row.provider, row.id));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    println!(
        "{} pinned GitHub tables downloaded and passed Git hash and XML checks",
        rows.len()
    );
    let mut combined: Vec<Entry> = serde_json::from_str(include_str!(
        "../impulse/crates/client/src/catalog_seed.json"
    ))
    .unwrap();
    combined.extend(rows);
    combined.extend(Provider::Fling.fetch().unwrap());
    let titles = |kind| {
        combined
            .iter()
            .filter(|row| row.kind == kind)
            .map(|row| game_key(&row.game))
            .collect::<BTreeSet<_>>()
    };
    let ct = titles(TABLE);
    let fling = titles(TRAINER);
    let guides = titles(SAVE_EDITOR);
    let cheats: BTreeSet<_> = ct.union(&fling).cloned().collect();
    let total = cheats.union(&guides).count();
    let ct_digests = combined
        .iter()
        .filter(|row| row.kind == TABLE)
        .map(|row| &row.digest)
        .collect::<BTreeSet<_>>();
    assert_eq!(ct_digests.len(), 406);
    println!(
        "{} sources, {} listings, {} CT digests, {} CT titles, {} CT or FLiNG titles, {total} total title keys",
        combined
            .iter()
            .map(|row| &row.provider)
            .collect::<BTreeSet<_>>()
            .len(),
        combined.len(),
        ct_digests.len(),
        ct.len(),
        cheats.len()
    );
}

#[test]
fn blocked_core_does_not_clear_catalog_or_fetch_forbidden_paths() {
    let directory = tempfile::tempdir().unwrap();
    let mut db = Catalog::open(&directory.path().join("catalog.sqlite")).unwrap();
    discovery::seed(&mut db).unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    db.set_setting("github-quota/core", &(now + 300).to_string())
        .unwrap();
    assert!(discovery::review_cached(&db, "xv/my-cheat-engine-tables").is_err());
    assert!(discovery::synchronize(&mut db, true).is_err());
    assert_eq!(db.entries().unwrap().len(), 179);
    for invalid in [
        "..",
        "owner/../repo",
        "https://github.com/owner/repo",
        "owner/repo%2f",
        "owner/repo?x",
    ] {
        assert!(discovery::normalize_slug(invalid).is_none());
    }
}
