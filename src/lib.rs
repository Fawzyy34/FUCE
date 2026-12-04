pub mod engine_inventory;
mod external_files;
pub mod mz_save;
mod providers;
pub mod ranking;
mod steam;
mod store;

pub use providers::{Provider, discovery, download_table, is_source_page, parse_fling};
pub use steam::{SteamGame, SteamScan, scan_steam};
pub use store::{Catalog, FileCopy, copy_file};

use serde::{Deserialize, Serialize};
use unicode_normalization::{UnicodeNormalization, char::is_combining_mark};

pub const TABLE: &str = "CT";
pub const TRAINER: &str = "EXE";

/// Scope of the native Windows catalog. These upstream collections identify their target per file.
pub fn is_native_pc(entry: &Entry) -> bool {
    match entry.provider.as_str() {
        "ike9000e" => false,
        "GitHub/sora3100/tales_of_cheat_tables" => matches!(
            entry.id.as_str(),
            "Arise.CT"
                | "Berseria.CT"
                | "Eternia_Remastered.CT"
                | "Graces_F_PC.CT"
                | "Symphonia.CT"
                | "Vesperia.CT"
                | "Xillia_1_PC.CT"
                | "Zestiria.CT"
        ),
        _ => true,
    }
}
pub const SAVE_EDITOR: &str = "SAVE";

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Entry {
    pub provider: String,
    pub id: String,
    pub game: String,
    pub title: String,
    pub kind: String,
    pub page: Option<String>,
    pub revision: Option<String>,
    pub digest: Option<String>,
    pub path: Option<String>,
}

pub fn game_key(name: &str) -> String {
    let mut key = String::new();
    for ch in name
        .nfkd()
        .filter(|ch| !is_combining_mark(*ch))
        .flat_map(char::to_lowercase)
    {
        match ch {
            '\'' | '’' => {}
            ch if ch.is_alphanumeric() => key.push(ch),
            _ if !key.is_empty() && !key.ends_with(' ') => key.push(' '),
            _ => {}
        }
    }
    key.truncate(key.trim_end().len());
    key
}
pub use external_files::{TableSummary, export_table, inspect_table};
