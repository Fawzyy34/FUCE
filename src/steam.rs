use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::Read,
    path::{Component, Path, PathBuf},
};

use anyhow::{Context, Result, ensure};
use keyvalues_parser::{Obj, Value, Vdf};

#[derive(Clone, Debug)]
pub struct SteamGame {
    pub app_id: u32,
    pub name: String,
    pub build: Option<u64>,
    pub directory: PathBuf,
}

#[derive(Default)]
pub struct SteamScan {
    pub games: Vec<SteamGame>,
    pub issues: Vec<String>,
}

#[cfg(windows)]
pub fn scan_steam() -> SteamScan {
    let valid_root = |root: &PathBuf| root.is_absolute() && root.join("steamapps").is_dir();
    let root = windows_registry::CURRENT_USER
        .open(r"Software\Valve\Steam")
        .and_then(|key| key.get_string("SteamPath"))
        .ok()
        .map(PathBuf::from)
        .filter(valid_root)
        .or_else(|| {
            std::env::var_os("ProgramFiles(x86)").map(|base| PathBuf::from(base).join("Steam"))
        });
    match root.filter(valid_root) {
        Some(root) => scan_root(&root),
        None => SteamScan {
            issues: vec!["Steam installation could not be located".into()],
            ..SteamScan::default()
        },
    }
}

#[cfg(not(windows))]
pub fn scan_steam() -> SteamScan {
    SteamScan::default()
}

fn read_vdf(path: &Path) -> Result<String> {
    let mut data = String::new();
    File::open(path)?
        .take(2 * 1024 * 1024 + 1)
        .read_to_string(&mut data)?;
    ensure!(
        data.len() <= 2 * 1024 * 1024,
        "Steam manifest exceeds the size limit"
    );
    Ok(data)
}

fn lookup<'a>(object: &'a Obj, name: &str) -> Option<&'a Value<'a>> {
    object
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))?
        .1
        .first()
}

fn scan_root(root: &Path) -> SteamScan {
    let mut scan = SteamScan::default();
    let mut roots = BTreeSet::from([root.to_owned()]);
    let index = root.join("steamapps").join("libraryfolders.vdf");
    if index.is_file() {
        let result = read_vdf(&index).and_then(|data| {
            let vdf =
                keyvalues_parser::parse(data.trim_start_matches('\u{FEFF}')).map(Vdf::from)?;
            let libraries = vdf.value.get_obj().context("Invalid Steam library list")?;
            for (key, values) in libraries.iter() {
                if key.parse::<u32>().is_err() {
                    continue;
                }
                for value in values {
                    let path = value
                        .get_str()
                        .or_else(|| value.get_obj().and_then(|v| lookup(v, "path")?.get_str()));
                    if let Some(path) = path.map(PathBuf::from).filter(|path| path.is_absolute()) {
                        roots.insert(path);
                    }
                }
            }
            Ok(())
        });
        if let Err(err) = result {
            scan.issues.push(format!("Steam library index: {err}"));
        }
    }
    let mut games = BTreeMap::new();
    for root in roots {
        let steamapps = root.join("steamapps");
        let entries = match fs::read_dir(&steamapps) {
            Ok(entries) => entries,
            Err(err) => {
                scan.issues
                    .push(format!("Steam library unavailable: {err}"));
                continue;
            }
        };
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(err) => {
                    scan.issues.push(format!("Steam library entry: {err}"));
                    continue;
                }
            };
            let name = entry.file_name();
            let Some(id) = name
                .to_str()
                .and_then(|s| s.strip_prefix("appmanifest_"))
                .and_then(|s| s.strip_suffix(".acf"))
                .and_then(|s| s.parse::<u32>().ok())
            else {
                continue;
            };
            if id == 228980 {
                continue;
            } // Steamworks Common Redistributables
            match read_vdf(&entry.path()).and_then(|data| parse_game(&data, id, &steamapps)) {
                Ok(Some(game)) => {
                    games.entry(id).or_insert(game);
                }
                Ok(None) => {}
                Err(err) => scan.issues.push(format!("Steam AppID {id}: {err}")),
            }
        }
    }
    scan.games = games.into_values().collect();
    scan.games
        .sort_by_cached_key(|game| crate::game_key(&game.name));
    scan
}

fn parse_game(data: &str, id: u32, steamapps: &Path) -> Result<Option<SteamGame>> {
    let vdf = keyvalues_parser::parse(data.trim_start_matches('\u{FEFF}')).map(Vdf::from)?;
    let object = vdf
        .value
        .get_obj()
        .context("Missing Steam application record")?;
    let field = |name| lookup(object, name).and_then(Value::get_str);
    ensure!(
        field("appid").and_then(|s| s.parse().ok()) == Some(id),
        "AppID mismatch"
    );
    let flags = field("StateFlags")
        .and_then(|s| s.parse::<u32>().ok())
        .context("Invalid Steam state flags")?;
    if flags & 4 == 0 {
        return Ok(None);
    }
    let install_dir = field("installdir").context("Missing install directory")?;
    let mut segments = Path::new(install_dir).components();
    ensure!(
        matches!(segments.next(), Some(Component::Normal(_)))
            && segments.next().is_none()
            && !install_dir.contains(['\\', '/', ':']),
        "Invalid Steam install directory"
    );
    let directory = steamapps.join("common").join(install_dir);
    if !directory.is_dir() {
        return Ok(None);
    }
    let name = field("name")
        .filter(|name| !name.trim().is_empty())
        .context("Missing Steam game name")?
        .to_owned();
    let build = field("buildid")
        .and_then(|s| s.parse::<u64>().ok())
        .filter(|id| *id != 0);
    Ok(Some(SteamGame {
        app_id: id,
        name,
        build,
        directory,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_reads_installed_build_and_reports_bad_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let steamapps = dir.path().join("steamapps");
        fs::create_dir_all(steamapps.join("common").join("Nine Sols")).unwrap();
        fs::write(steamapps.join("appmanifest_1.acf"),
            r#"AppState { appid 1 name "Nine Sols" StateFlags 4 installdir "Nine Sols" buildid 99 }"#).unwrap();
        fs::write(
            steamapps.join("appmanifest_2.acf"),
            r#"AppState { appid 2 name "Invalid" StateFlags 4 installdir "../elsewhere" }"#,
        )
        .unwrap();
        fs::write(
            steamapps.join("appmanifest_3.acf"),
            r#"AppState { appid 3 name "Uninstalled" StateFlags 2 installdir "Nine Sols" }"#,
        )
        .unwrap();
        let scan = scan_root(dir.path());
        assert_eq!(scan.games.len(), 1);
        assert_eq!(scan.games[0].build, Some(99));
        assert_eq!(scan.issues.len(), 1);
    }
}
