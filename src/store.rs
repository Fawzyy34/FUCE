use std::{
    collections::BTreeSet,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use anyhow::{Context, Result, ensure};
use rusqlite::{Connection, TransactionBehavior, params};
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::{
    Entry, TABLE, TRAINER,
    discovery::{ApprovedRepo, BundledRepo, page, provider_id},
    game_key,
};

const FILE_LIMIT: u64 = 128 * 1024 * 1024;

pub struct Catalog(Connection);

impl Catalog {
    pub fn open(path: &Path) -> Result<Self> {
        let db = Connection::open(path)?;
        db.busy_timeout(Duration::from_secs(4))?;
        db.execute_batch(
            "CREATE TABLE IF NOT EXISTS entries (
                provider TEXT NOT NULL, id TEXT NOT NULL, game TEXT NOT NULL, title TEXT NOT NULL,
                kind TEXT NOT NULL, page TEXT, revision TEXT, digest TEXT, path TEXT,
                PRIMARY KEY (provider, id)
            );
            CREATE TABLE IF NOT EXISTS favorites (game TEXT PRIMARY KEY);
            CREATE TABLE IF NOT EXISTS settings (key TEXT PRIMARY KEY, value TEXT NOT NULL);
            CREATE TABLE IF NOT EXISTS sync_log (
                provider TEXT PRIMARY KEY, attempted TEXT NOT NULL, detail TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS approved_repos (
                provider TEXT PRIMARY KEY, approval TEXT NOT NULL
            );",
        )?;
        Ok(Self(db))
    }

    pub fn entries(&self) -> Result<Vec<Entry>> {
        let mut stmt = self.0.prepare(
            "SELECT provider,id,game,title,kind,page,revision,digest,path FROM entries ORDER BY game,provider,title",
        )?;
        Ok(stmt
            .query_map([], |row| {
                Ok(Entry {
                    provider: row.get(0)?,
                    id: row.get(1)?,
                    game: row.get(2)?,
                    title: row.get(3)?,
                    kind: row.get(4)?,
                    page: row.get(5)?,
                    revision: row.get(6)?,
                    digest: row.get(7)?,
                    path: row.get(8)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn replace(&mut self, provider: &str, entries: &[Entry]) -> Result<()> {
        let tx = self.0.transaction()?;
        tx.execute("DELETE FROM entries WHERE provider=?1", [provider])?;
        Self::insert_rows(&tx, provider, entries)?;
        tx.commit()?;
        Ok(())
    }

    pub fn approved_repos(&self) -> Result<Vec<ApprovedRepo>> {
        let mut stmt = self
            .0
            .prepare("SELECT approval FROM approved_repos ORDER BY provider")?;
        stmt.query_map([], |row| row.get::<_, String>(0))?
            .map(|raw| Ok(serde_json::from_str(&raw?)?))
            .collect()
    }

    pub(crate) fn replace_discovered(
        &mut self,
        approval: &ApprovedRepo,
        entries: &[Entry],
        refreshing: bool,
    ) -> Result<()> {
        let provider = provider_id(&approval.slug).context("Invalid repository in registry")?;
        let tx = self.0.transaction()?;
        let config = serde_json::to_string(approval)?;
        if refreshing {
            let active = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM approved_repos WHERE provider=?1 AND approval=?2)",
                (&provider, &config),
                |row| row.get::<_, bool>(0),
            )?;
            ensure!(
                active,
                "Repository selection changed during synchronization"
            );
        }
        tx.execute("DELETE FROM entries WHERE provider=?1", [&provider])?;
        Self::insert_rows(&tx, &provider, entries)?;
        tx.execute(
            "INSERT OR REPLACE INTO approved_repos VALUES (?1,?2)",
            (&provider, config),
        )?;
        tx.execute(
            "DELETE FROM settings WHERE key=?1",
            [format!("excluded/{provider}")],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn seed_discovered(&mut self, version: &str, sources: &[BundledRepo]) -> Result<()> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for source in sources {
            let approval = &source.approval;
            let provider = provider_id(&approval.slug).context("Invalid seeded repository")?;
            let excluded = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM settings WHERE key=?1)",
                [format!("excluded/{provider}")],
                |row| row.get::<_, bool>(0),
            )?;
            if excluded {
                continue;
            }
            let inserted = tx.execute(
                "INSERT OR IGNORE INTO approved_repos VALUES (?1,?2)",
                (&provider, serde_json::to_string(approval)?),
            )?;
            if inserted == 0 {
                continue;
            }
            ensure!(
                approval.files.len() == source.entries.len()
                    && approval
                        .files
                        .iter()
                        .zip(&source.entries)
                        .all(|(file, row)| {
                            file.path == row.id
                                && file.game == row.game
                                && row.path.is_none()
                                && page(row).is_some()
                        }),
                "Invalid seeded table approval"
            );
            Self::insert_rows(&tx, &provider, &source.entries)?;
        }
        tx.execute("INSERT OR REPLACE INTO settings VALUES (?1,'1')", [version])?;
        tx.commit()?;
        Ok(())
    }

    pub fn remove_discovered(&mut self, slug: &str) -> Result<()> {
        let provider = provider_id(slug).context("Invalid repository in registry")?;
        let tx = self.0.transaction()?;
        tx.execute("DELETE FROM approved_repos WHERE provider=?1", [&provider])?;
        tx.execute("DELETE FROM entries WHERE provider=?1", [&provider])?;
        tx.execute("DELETE FROM sync_log WHERE provider=?1", [&provider])?;
        tx.execute(
            "INSERT OR REPLACE INTO settings VALUES (?1,'1')",
            [format!("excluded/{provider}")],
        )?;
        tx.commit()?;
        Ok(())
    }

    pub(crate) fn contains_entry(&self, entry: &Entry) -> Result<bool> {
        Ok(self.0.query_row(
            "SELECT EXISTS(SELECT 1 FROM entries e JOIN approved_repos a ON a.provider=e.provider
                WHERE e.provider=?1 AND e.id=?2 AND e.revision=?3 AND e.digest=?4 AND e.kind=?5)",
            params![
                entry.provider,
                entry.id,
                entry.revision,
                entry.digest,
                TABLE
            ],
            |row| row.get(0),
        )?)
    }

    pub(crate) fn discovered_revision(&self, provider: &str) -> Result<Option<String>> {
        Ok(self
            .0
            .query_row(
                "SELECT revision FROM entries WHERE provider=?1 LIMIT 1",
                [provider],
                |row| row.get(0),
            )
            .optional()?)
    }

    pub fn seed_missing<'a>(
        &mut self,
        snapshots: impl IntoIterator<Item = (&'a str, &'a [Entry])>,
    ) -> Result<()> {
        let tx = self
            .0
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        for (provider, entries) in snapshots {
            let exists: bool = tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM entries WHERE provider=?1)",
                [provider],
                |row| row.get(0),
            )?;
            if !exists {
                Self::insert_rows(&tx, provider, entries)?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn insert_rows(db: &Connection, provider: &str, entries: &[Entry]) -> Result<()> {
        ensure!(!entries.is_empty(), "Empty source snapshot");
        let mut insert = db.prepare("INSERT INTO entries VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9)")?;
        for row in entries {
            ensure!(
                row.provider == provider && !game_key(&row.game).is_empty(),
                "Invalid source entry"
            );
            insert.execute(params![
                row.provider,
                row.id,
                row.game,
                row.title,
                row.kind,
                row.page,
                row.revision,
                row.digest,
                row.path
            ])?;
        }
        Ok(())
    }

    pub fn import(&self, path: &Path, files: &Path, game: Option<&str>) -> Result<()> {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .context("Invalid file name")?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .context("Invalid file name")?;
        let kind = path
            .extension()
            .and_then(|s| s.to_str())
            .context("Missing extension")?
            .to_ascii_uppercase();
        let game = game.filter(|s| !s.trim().is_empty()).unwrap_or(stem);
        ensure!(
            !game_key(game).is_empty() && game.len() <= 240,
            "Invalid game title"
        );
        let file = copy_file(File::open(path)?, files, &kind)?;
        self.record_file(&file, game, name, &kind, None)?;
        Ok(())
    }

    pub fn record_file(
        &self,
        file: &FileCopy,
        game: &str,
        title: &str,
        kind: &str,
        source: Option<&Entry>,
    ) -> Result<()> {
        let local_path = file
            .path
            .file_name()
            .and_then(|name| name.to_str())
            .context("Unsupported local path")?;
        self.0.execute(
            "INSERT INTO entries VALUES ('Local',?1,?2,?3,?4,?5,?6,?7,?8)
             ON CONFLICT(provider,id) DO UPDATE SET
                 page = COALESCE(entries.page, excluded.page),
                 revision = COALESCE(entries.revision, excluded.revision),
                 digest = COALESCE(entries.digest, excluded.digest),
                 path = excluded.path",
            params![
                format!("{kind}:{}:{}", file.sha256, game_key(game)),
                game,
                title,
                kind,
                source.and_then(|row| row.page.as_deref()),
                source.and_then(|row| row.revision.as_deref()),
                source.and_then(|row| row.digest.as_deref()),
                local_path
            ],
        )?;
        Ok(())
    }

    pub fn favorites(&self) -> Result<BTreeSet<String>> {
        let mut stmt = self.0.prepare("SELECT game FROM favorites")?;
        Ok(stmt
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn favorite(&self, game: &str, enabled: bool) -> Result<()> {
        let key = game_key(game);
        if enabled {
            self.0
                .execute("INSERT OR IGNORE INTO favorites VALUES (?1)", [&key])?;
        } else {
            self.0
                .execute("DELETE FROM favorites WHERE game=?1", [&key])?;
        }
        Ok(())
    }

    pub fn setting(&self, key: &str) -> Result<Option<String>> {
        Ok(self
            .0
            .query_row("SELECT value FROM settings WHERE key=?1", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> Result<()> {
        self.0.execute(
            "INSERT OR REPLACE INTO settings VALUES (?1,?2)",
            (key, value),
        )?;
        Ok(())
    }

    pub fn log_sync(&self, provider: &str, detail: &str) -> Result<()> {
        self.0.execute(
            "INSERT OR REPLACE INTO sync_log VALUES (?1,datetime('now'),?2)",
            (provider, detail),
        )?;
        Ok(())
    }

    pub fn recently_attempted(&self, provider: &str) -> Result<bool> {
        self.attempted_within(provider, 3600)
    }

    pub(crate) fn attempted_within(&self, provider: &str, seconds: u32) -> Result<bool> {
        Ok(self.0.query_row(
            "SELECT EXISTS(SELECT 1 FROM sync_log WHERE provider=?1 AND attempted >= datetime('now',?2))",
            (provider, format!("-{seconds} seconds")),
            |row| row.get(0),
        )?)
    }

    pub fn diagnostics(&self) -> Result<Vec<(String, String, String)>> {
        let mut stmt = self
            .0
            .prepare("SELECT provider,attempted,detail FROM sync_log ORDER BY provider")?;
        Ok(stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?)
    }
}

use rusqlite::OptionalExtension;

#[derive(Debug, Serialize)]
pub struct FileCopy {
    pub sha256: String,
    pub path: PathBuf,
}

pub fn copy_file(mut input: impl Read, directory: &Path, kind: &str) -> Result<FileCopy> {
    ensure!(
        matches!(kind, TABLE | TRAINER),
        "Only .CT and .EXE files are supported"
    );
    fs::create_dir_all(directory)?;
    let mut staged = tempfile::NamedTempFile::new_in(directory)?;
    let mut hasher = Sha256::new();
    let mut total = 0;
    let mut buffer = [0; 64 * 1024];
    loop {
        let n = input.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        total += n as u64;
        ensure!(total <= FILE_LIMIT, "File exceeds 128 MiB");
        hasher.update(&buffer[..n]);
        staged.write_all(&buffer[..n])?;
    }
    ensure!(total > 0, "Empty file");
    let sha256 = format!("{:x}", hasher.finalize());
    // A byte copy does not carry Windows zone metadata. Archive EXEs under an inert extension.
    let extension = if kind == TRAINER { "exe.fuce" } else { "ct" };
    let path = directory.join(format!("{sha256}.{extension}"));
    staged.as_file().sync_all()?;
    match staged.persist_noclobber(&path) {
        Ok(_) => {}
        Err(err) if err.error.kind() == std::io::ErrorKind::AlreadyExists => {
            let staged = err.file;
            let existing = File::open(&path)?;
            ensure!(
                existing.metadata()?.len() == total,
                "Existing file differs from the downloaded file"
            );
            let mut existing_hash = Sha256::new();
            std::io::copy(&mut existing.take(total + 1), &mut existing_hash)?;
            ensure!(
                format!("{:x}", existing_hash.finalize()) == sha256,
                "Existing file failed integrity verification"
            );
            drop(staged);
        }
        Err(err) => return Err(err.into()),
    }
    Ok(FileCopy { sha256, path })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_throttle_is_per_provider_even_on_failure() {
        let store = Catalog::open(Path::new(":memory:")).unwrap();
        assert!(!store.recently_attempted("A").unwrap());
        store.log_sync("A", "temporary GitHub error").unwrap();
        assert!(store.recently_attempted("A").unwrap());
        assert!(!store.recently_attempted("B").unwrap());
    }

    #[test]
    fn invalid_snapshot_rolls_back_and_keeps_other_providers() {
        let mut store = Catalog::open(Path::new(":memory:")).unwrap();
        let entry = |provider: &str| Entry {
            provider: provider.into(),
            id: "nine".into(),
            game: "Nine Sols".into(),
            title: "Nine Sols".into(),
            kind: TABLE.into(),
            page: None,
            revision: None,
            digest: None,
            path: None,
        };
        store.replace("A", &[entry("A")]).unwrap();
        store.replace("B", &[entry("B")]).unwrap();
        assert!(store.replace("A", &[entry("A"), entry("B")]).is_err());
        assert_eq!(store.entries().unwrap(), [entry("A"), entry("B")]);

        let outdated = [Entry {
            title: "old version".into(),
            ..entry("A")
        }];
        let offline = [entry("C")];
        store
            .seed_missing([("A", outdated.as_slice()), ("C", offline.as_slice())])
            .unwrap();
        assert_eq!(
            store.entries().unwrap(),
            [entry("A"), entry("B"), entry("C")]
        );
    }

    #[test]
    fn imports_deduplicate_and_detect_corrupted_existing_files() {
        let dir = tempfile::tempdir().unwrap();
        assert!(copy_file(&b""[..], dir.path(), TABLE).is_err());
        let initial = copy_file(&b"contents"[..], dir.path(), TABLE).unwrap();
        assert_eq!(
            copy_file(&b"contents"[..], dir.path(), TABLE).unwrap().path,
            initial.path
        );
        fs::write(&initial.path, b"tampered").unwrap();
        assert!(copy_file(&b"contents"[..], dir.path(), TABLE).is_err());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn trainer_copies_have_no_executable_extension() {
        let dir = tempfile::tempdir().unwrap();
        let file = copy_file(&b"test"[..], dir.path(), TRAINER).unwrap();
        assert_eq!(file.path.extension().unwrap(), "fuce");
    }
}
