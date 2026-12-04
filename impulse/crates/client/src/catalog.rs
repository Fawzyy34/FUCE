//! Adapter from FUCE's offline database to the upstream game library.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, RwLock,
        atomic::{AtomicU64, Ordering},
    },
};

use anyhow::{Context, Result, ensure};
use blocking::unblock;
use futures::{
    StreamExt,
    stream::{self, BoxStream},
};
use model::{Game, Games, Ref, Snapshot, Source, SourceId, StoreId, Text};

pub use fuce::TableSummary;
pub use fuce::discovery;
use fuce::{Catalog, SteamGame, game_key};
pub use fuce::{Entry, Provider, SAVE_EDITOR, TABLE, TRAINER, engine_inventory, is_source_page, mz_save, ranking};

pub const SOURCE: &str = "fuce";
pub fn browsable(game: &Game) -> bool {
    game.trainer.is_some() || game.id.source().as_str() == SOURCE
}

type Rows = BTreeMap<String, Vec<Entry>>;

pub struct CatalogSource {
    directory: PathBuf,
    id: SourceId,
    loaded: Arc<RwLock<(u64, Rows)>>,
    next: AtomicU64,
}

impl CatalogSource {
    pub fn new(directory: PathBuf) -> Self {
        Self { directory, id: SourceId::new(SOURCE).expect("static source ID"), loaded: Arc::default(), next: AtomicU64::new(1) }
    }

    fn database(directory: &Path) -> Result<Catalog> {
        fs::create_dir_all(directory)?;
        Catalog::open(&directory.join("catalog.sqlite"))
    }

    pub fn entries(&self, game: &Ref) -> Vec<Entry> {
        if game.source() != &self.id {
            return Vec::new();
        }
        self.loaded.read().unwrap_or_else(std::sync::PoisonError::into_inner).1.get(game.id()).cloned().unwrap_or_default()
    }

    pub fn synchronize(&self, provider: Provider, manual: bool) -> Result<Option<usize>> {
        if !manual && Self::database(&self.directory)?.recently_attempted(provider.name())? {
            return Ok(None);
        }
        let result = provider.fetch().and_then(|entries| {
            let count = entries.len();
            Self::database(&self.directory)?.replace(provider.name(), &entries)?;
            Ok(count)
        });
        let message = match &result {
            Ok(count) => count.to_string(),
            Err(error) => format!("{error:#}"),
        };
        if let Err(error) = Self::database(&self.directory).and_then(|db| db.log_sync(provider.name(), &message)) {
            log::warn!("{}: {error:#}", provider.name());
        }
        result.map(Some)
    }

    pub fn import(&self, path: &Path, game: Option<&str>) -> Result<()> {
        Self::database(&self.directory)?.import(path, &self.directory.join("files"), game)
    }

    pub fn discover(&self, manual: bool) -> Result<discovery::Discovery> {
        discovery::discover(&Self::database(&self.directory)?, manual)
    }

    pub fn review_discovered(&self, slug: &str) -> Result<discovery::Review> {
        discovery::review_cached(&Self::database(&self.directory)?, slug)
    }

    pub fn approved_sources(&self) -> Result<Vec<discovery::ApprovedRepo>> {
        let mut db = Self::database(&self.directory)?;
        discovery::seed(&mut db)?;
        db.approved_repos()
    }

    pub fn sync_discovered(&self, manual: bool) -> Result<Vec<discovery::SyncOutcome>> {
        let mut db = Self::database(&self.directory)?;
        discovery::seed(&mut db)?;
        discovery::synchronize(&mut db, manual)
    }

    pub fn approve(&self, review: &discovery::Review, files: &[discovery::ReviewedFile]) -> Result<usize> {
        review.activate(files, &mut Self::database(&self.directory)?)
    }

    pub fn exclude(&self, slug: &str) -> Result<()> {
        Self::database(&self.directory)?.remove_discovered(slug)
    }

    pub fn download(&self, entry: &Entry) -> Result<()> {
        let db = Self::database(&self.directory)?;
        let files = self.directory.join("files");
        let copy =
            if discovery::page(entry).is_some() { discovery::download(&db, entry, &files)? } else { fuce::download_table(entry, &files)? };
        db.record_file(&copy, &entry.game, &entry.title, TABLE, Some(entry))
    }

    pub fn export(&self, entry: &Entry, destination: &Path) -> Result<()> {
        fuce::export_table(&self.directory.join("files"), entry, destination)
    }

    pub fn inspect(&self, entry: &Entry) -> Result<TableSummary> {
        fuce::inspect_table(&self.directory.join("files"), entry)
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn write_diagnostics(&self, destination: &Path) -> Result<()> {
        let sources = Self::database(&self.directory)?.diagnostics()?;
        let sources: Vec<_> = sources.into_iter().map(|(provider, attempted_utc, result)| {
            serde_json::json!({ "provider": provider, "attempted_utc": attempted_utc, "result": result })
        }).collect();
        let report = serde_json::json!({
            "version": env!("CARGO_PKG_VERSION"),
            "sources": sources,
            "wand": engine_inventory::scan_wand(),
        });
        disk::replace(destination, &serde_json::to_vec_pretty(&report)?)
    }
}

impl Source for CatalogSource {
    fn id(&self) -> SourceId {
        self.id.clone()
    }
    fn name(&self) -> Text {
        Text::Plain("FUCE".into())
    }
}

impl Games for CatalogSource {
    fn games(&self) -> BoxStream<'static, Snapshot<Vec<Game>>> {
        let (directory, id, loaded) = (self.directory.clone(), self.id(), self.loaded.clone());
        let revision = self.next.fetch_add(1, Ordering::Relaxed);
        stream::once(unblock(move || {
            Self::database(&directory).and_then(|mut db| {
                discovery::seed(&mut db)?;
                let seed: Vec<Entry> = serde_json::from_str(include_str!("catalog_seed.json")).context("Embedded catalog metadata")?;
                let mut providers: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
                for entry in seed {
                    ensure!(
                        Provider::by_name(&entry.provider).and_then(Provider::license).is_some(),
                        "Unexpected seed source: {}",
                        entry.provider
                    );
                    providers.entry(entry.provider.clone()).or_default().push(entry);
                }
                providers.insert(Provider::PcMods.name().into(), Provider::PcMods.fetch()?);
                db.seed_missing(providers.iter().map(|(name, rows)| (name.as_str(), rows.as_slice())))?;
                let mut grouped = BTreeMap::<_, Vec<_>>::new();
                for entry in db.entries()?.into_iter().filter(fuce::is_native_pc) {
                    let key = game_key(&entry.game);
                    if !key.is_empty() {
                        grouped.entry(key).or_default().push(entry);
                    }
                }
                for rows in grouped.values_mut() {
                    discovery::hide_mirrors(rows);
                }
                let games = project(&id, &grouped, &fuce::scan_steam().games);
                Ok((games, grouped))
            })
        }))
        .map(move |result| match result {
            Ok((games, grouped)) => {
                let mut visible = loaded.write().unwrap_or_else(std::sync::PoisonError::into_inner);
                if revision > visible.0 {
                    *visible = (revision, grouped);
                }
                Snapshot::Cached(Some(games))
            }
            Err(error) => Snapshot::Fresh(Err(error.into())),
        })
        .boxed()
    }
}

fn project(id: &SourceId, grouped: &BTreeMap<String, Vec<Entry>>, steam: &[SteamGame]) -> Vec<Game> {
    let mut by_name = BTreeMap::<String, Vec<&SteamGame>>::new();
    for installed in steam {
        by_name.entry(game_key(&installed.name)).or_default().push(installed);
    }
    grouped
        .iter()
        .map(|(key, rows)| {
            let store_ids = match by_name.get(key).map(Vec::as_slice) {
                Some([installed]) => StoreId::parse(&format!("steam:{}", installed.app_id)).into_iter().collect(),
                _ => Vec::new(),
            };
            Game {
                id: Ref::new(id, key),
                title_id: key.clone(),
                name: rows[0].game.clone(),
                terms: rows.iter().map(|row| row.game.clone()).chain(std::iter::once(key.clone())).collect(),
                store_ids,
                purchase: Vec::new(),
                exe: None,
                standalone: Vec::new(),
                package_apps: Vec::new(),
                cover: None,
                thumbnail: None,
                maps: Vec::new(),
                // External files and publisher links do not support Impulse's in-game controls.
                trainer: None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_variants_without_advertising_an_in_process_trainer() {
        let row = |provider: &str| Entry {
            provider: provider.into(),
            id: "1".into(),
            game: "Nine Sols".into(),
            title: "Nine Sols".into(),
            kind: TABLE.into(),
            page: None,
            revision: None,
            digest: None,
            path: None,
        };
        let groups = BTreeMap::from([("nine sols".into(), vec![row("A"), row("B")])]);
        let installed = |app_id| SteamGame { app_id, name: "Nine Sols".into(), build: None, directory: PathBuf::new() };
        let id = SourceId::new("fuce").unwrap();
        let games = project(&id, &groups, &[installed(1)]);
        assert_eq!(games.len(), 1);
        assert_eq!(games[0].store_ids[0].steam_app(), Some(1));
        assert!(games[0].trainer.is_none());
        assert!(project(&id, &groups, &[installed(1), installed(2)])[0].store_ids.is_empty());
    }
}
