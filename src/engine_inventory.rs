use serde::Serialize;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub enum WandProduct {
    Wand,
    WeMod,
}

impl WandProduct {
    pub fn label(self) -> &'static str {
        match self {
            Self::Wand => "Wand",
            Self::WeMod => "WeMod",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum WandChannel {
    Stable,
    Beta,
    Prerelease,
}

impl WandChannel {
    pub fn label(self) -> &'static str {
        match self {
            Self::Stable => "Stable",
            Self::Beta => "Bêta",
            Self::Prerelease => "Préversion",
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct WandInstallation {
    pub product: WandProduct,
    pub version: String,
    pub channel: WandChannel,
    pub locations: Vec<String>,
}

#[derive(Default, Serialize)]
pub struct WandInventory {
    pub versions: Vec<WandInstallation>,
    pub issues: Vec<String>,
}

#[cfg(any(windows, test))]
impl WandInventory {
    fn record(&mut self, product: WandProduct, value: &str, location: String) {
        let Some((version, channel)) = parse_version(value) else {
            self.issues.push(format!("Version illisible ({location})."));
            return;
        };
        if let Some(installed) = self
            .versions
            .iter_mut()
            .find(|item| item.product == product && item.version == version)
        {
            if !installed.locations.contains(&location) {
                installed.locations.push(location);
            }
        } else {
            self.versions.push(WandInstallation {
                product,
                version: version.into(),
                channel,
                locations: vec![location],
            });
        }
    }
}

#[cfg(any(windows, test))]
fn parse_version(value: &str) -> Option<(&str, WandChannel)> {
    let value = value.strip_prefix('v').unwrap_or(value);
    if value.len() > 64 {
        return None;
    }
    let (version, suffix) = match value.split_once('-') {
        Some((version, suffix)) => (version, Some(suffix)),
        None => (value, None),
    };
    let mut components = version.split('.');
    for _ in 0..3 {
        let component = components.next()?;
        if !component.bytes().all(|byte| byte.is_ascii_digit()) || component.parse::<u32>().is_err()
        {
            return None;
        }
    }
    if components.next().is_some() {
        return None;
    }
    let channel = if let Some(suffix) = suffix {
        if !suffix.split('.').all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        }) {
            return None;
        }
        if suffix.to_ascii_lowercase().starts_with("beta") {
            WandChannel::Beta
        } else {
            WandChannel::Prerelease
        }
    } else {
        WandChannel::Stable
    };
    Some((value, channel))
}

#[cfg(windows)]
pub fn scan_wand() -> WandInventory {
    use std::{
        env,
        path::{Component, PathBuf, Prefix},
    };
    let mut inventory = WandInventory::default();
    for product in [WandProduct::Wand, WandProduct::WeMod] {
        scan_registration(&mut inventory, product);
        for (variable, programs) in [
            ("LOCALAPPDATA", false),
            ("LOCALAPPDATA", true),
            ("ProgramFiles", false),
            ("ProgramFiles(x86)", false),
        ] {
            let Some(mut root) = env::var_os(variable).map(PathBuf::from) else {
                continue;
            };
            if !root.is_absolute()
                || !matches!(root.components().next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_) | Prefix::VerbatimDisk(_)))
            {
                continue;
            }
            let mut location = format!("%{variable}%");
            if programs {
                root.push("Programs");
                location.push_str(r"\Programs");
                if !directory_for_scan(&mut inventory, &root, &location) {
                    continue;
                }
            }
            root.push(product.label());
            location.push('\\');
            location.push_str(product.label());
            scan_version_folders(&mut inventory, product, &root, &location);
        }
    }
    inventory
        .versions
        .sort_by(|a, b| (a.product, &a.version).cmp(&(b.product, &b.version)));
    inventory
}

#[cfg(not(windows))]
pub fn scan_wand() -> WandInventory {
    WandInventory::default()
}

#[cfg(windows)]
fn scan_registration(inventory: &mut WandInventory, product: WandProduct) {
    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};
    const REGISTRY_PRODUCT_NOT_FOUND: i32 = 0x80070002_u32 as i32;
    let product_name = product.label();
    for (key, path, origin) in [
        (
            CURRENT_USER,
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            "Registre Windows utilisateur",
        ),
        (
            LOCAL_MACHINE,
            r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
            "Registre Windows machine",
        ),
        (
            LOCAL_MACHINE,
            r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
            "Registre Windows machine (32 bits)",
        ),
    ] {
        let location = format!("{origin} · {product_name}");
        let registration = match key.open(format!(r"{path}\{product_name}")) {
            Ok(registration) => registration,
            Err(err) if err.code().0 == REGISTRY_PRODUCT_NOT_FOUND => continue,
            Err(err) => {
                inventory.issues.push(format!("{location} · {err}"));
                continue;
            }
        };
        match registration.get_string("DisplayName") {
            Ok(name)
                if name.eq_ignore_ascii_case(product_name)
                    || name.eq_ignore_ascii_case(&format!("{product_name} (Beta)")) => {}
            Ok(_) => continue,
            Err(err) => {
                inventory
                    .issues
                    .push(format!("{location} · nom indisponible ({err})."));
                continue;
            }
        }
        match registration.get_string("DisplayVersion") {
            Ok(version) => inventory.record(product, &version, location),
            Err(err) => inventory
                .issues
                .push(format!("{location} · version indisponible ({err}).")),
        }
    }
}

#[cfg(windows)]
fn directory_for_scan(
    inventory: &mut WandInventory,
    root: &std::path::Path,
    location: &str,
) -> bool {
    use std::{fs, io::ErrorKind, os::windows::fs::MetadataExt};
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    match fs::symlink_metadata(root) {
        Ok(info) if info.is_dir() && info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 => {
            true
        }
        Ok(_) => {
            inventory
                .issues
                .push(format!("Dossier ignoré ({location})."));
            false
        }
        Err(err) if err.kind() == ErrorKind::NotFound => false,
        Err(err) => {
            inventory.issues.push(format!("{location} · {err}"));
            false
        }
    }
}

#[cfg(windows)]
fn scan_version_folders(
    inventory: &mut WandInventory,
    product: WandProduct,
    root: &std::path::Path,
    location: &str,
) {
    use std::{fs, os::windows::fs::MetadataExt};
    const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
    if !directory_for_scan(inventory, root, location) {
        return;
    }
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(err) => {
            inventory.issues.push(format!("{location} · {err}"));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(err) => {
                inventory.issues.push(format!("{location} · {err}"));
                continue;
            }
        };
        let name = entry.file_name();
        let Some((name, version)) = name
            .to_str()
            .and_then(|name| Some((name, name.strip_prefix("app-")?)))
        else {
            continue;
        };
        if parse_version(version).is_none() {
            continue;
        }
        let location = format!(r"{location}\{name}");
        let path = entry.path();
        if !directory_for_scan(inventory, &path, &location) {
            continue;
        }
        for executable in ["Wand.exe", "WeMod.exe"] {
            match fs::symlink_metadata(path.join(executable)) {
                Ok(info)
                    if info.is_file()
                        && info.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT == 0 =>
                {
                    inventory.record(product, version, location);
                    break;
                }
                Ok(_) => inventory
                    .issues
                    .push(format!("Fichier ignoré ({location}\\{executable}).")),
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
                Err(err) => inventory
                    .issues
                    .push(format!("{location}\\{executable} · {err}")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_stable_beta_and_other_pre_release_versions() {
        assert_eq!(
            parse_version("12.75.0"),
            Some(("12.75.0", WandChannel::Stable))
        );
        assert_eq!(
            parse_version("12.76.0-beta00"),
            Some(("12.76.0-beta00", WandChannel::Beta))
        );
        assert_eq!(
            parse_version("v12.63.0-beta.0"),
            Some(("12.63.0-beta.0", WandChannel::Beta))
        );
        assert_eq!(
            parse_version("12.76.0-rc.1"),
            Some(("12.76.0-rc.1", WandChannel::Prerelease))
        );
        for value in [
            "12.75",
            "12.75.0/other",
            "12.75.0-",
            "12.75.0-beta.",
            "12.75.0-beta\nextra",
        ] {
            assert_eq!(parse_version(value), None);
        }
    }

    #[test]
    fn multiple_observations_of_one_version_keep_all_sources() {
        let mut inventory = WandInventory::default();
        inventory.record(WandProduct::Wand, "12.75.0", "programs registry".into());
        inventory.record(WandProduct::Wand, "12.75.0", "install folder".into());
        inventory.record(WandProduct::Wand, "12.75.0", "install folder".into());
        inventory.record(
            WandProduct::Wand,
            "12.76.0-beta00",
            "programs registry".into(),
        );
        assert_eq!(inventory.versions.len(), 2);
        assert_eq!(inventory.versions[0].locations.len(), 2);
        assert_eq!(inventory.versions[1].channel, WandChannel::Beta);
    }

    #[cfg(windows)]
    #[test]
    fn finds_versions_in_install_folders_without_opening_executables() {
        let root = tempfile::tempdir().unwrap();
        for version in ["12.50.0", "12.75.0", "12.76.0-beta00"] {
            std::fs::create_dir(root.path().join(format!("app-{version}"))).unwrap();
        }
        std::fs::write(root.path().join(r"app-12.50.0\WeMod.exe"), b"fixture").unwrap();
        std::fs::write(root.path().join(r"app-12.76.0-beta00\Wand.exe"), b"fixture").unwrap();
        let mut inventory = WandInventory::default();
        scan_version_folders(
            &mut inventory,
            WandProduct::Wand,
            root.path(),
            "test installation",
        );
        let mut versions: Vec<_> = inventory
            .versions
            .iter()
            .map(|item| item.version.as_str())
            .collect();
        versions.sort_unstable();
        assert_eq!(versions, ["12.50.0", "12.76.0-beta00"]);
        assert!(inventory.issues.is_empty());
    }
}
