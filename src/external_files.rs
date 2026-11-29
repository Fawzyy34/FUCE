use std::{
    fs::{self, File},
    io::{self, Read, Seek},
    path::Path,
};

use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};

use crate::{Entry, TABLE};

const TABLE_LIMIT: u64 = 128 * 1024 * 1024;

/// Exports a managed table after checking its digest. The destination must be new.
pub fn export_table(files_dir: &Path, entry: &Entry, destination: &Path) -> Result<()> {
    ensure!(
        entry.provider == "Local" && entry.kind == TABLE,
        "A saved table is required"
    );
    let name = entry.path.as_deref().context("Missing saved table name")?;
    let digest = name
        .strip_suffix(".ct")
        .context("Invalid saved table name")?;
    ensure!(
        digest.len() == 64 && digest.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "Invalid saved table digest"
    );
    let mut entry_id = entry.id.splitn(3, ':');
    ensure!(
        entry_id.next() == Some(TABLE)
            && entry_id.next() == Some(digest)
            && entry_id.next().is_some(),
        "Saved table digest does not match the catalog"
    );

    ensure!(
        destination.is_absolute(),
        "Select an absolute export destination"
    );
    ensure!(
        destination
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("ct")),
        "The export destination must use the .ct extension"
    );
    #[cfg(windows)]
    ensure!(
        destination
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| !name.contains(':')),
        "Select a regular file as the export destination"
    );

    let source = files_dir.join(name);
    ensure!(
        fs::symlink_metadata(&source)
            .context("Saved table is unavailable")?
            .is_file(),
        "The saved table must be a regular file"
    );
    let input = File::open(&source).context("Could not read the saved table")?;
    let parent = destination
        .parent()
        .context("Missing destination directory")?;
    let mut staged = tempfile::NamedTempFile::new_in(parent)
        .context("Could not stage the table in the destination directory")?;
    let total = io::copy(&mut input.take(TABLE_LIMIT + 1), &mut staged)?;
    ensure!(
        total > 0 && total <= TABLE_LIMIT,
        "Saved table size is outside the supported range"
    );
    staged.as_file_mut().rewind()?;
    let mut hasher = Sha256::new();
    io::copy(staged.as_file_mut(), &mut hasher)?;
    ensure!(
        format!("{:x}", hasher.finalize()) == digest,
        "Saved table failed SHA-256 verification"
    );

    #[cfg(windows)]
    write_zone_marker(&source, staged.path())?;

    staged.as_file().sync_all()?;
    staged
        .persist_noclobber(destination)
        .context("Could not save the table to a new file")?;
    Ok(())
}

#[cfg(windows)]
fn zone_stream(path: &Path) -> std::path::PathBuf {
    let mut stream = path.as_os_str().to_os_string();
    stream.push(":Zone.Identifier");
    stream.into()
}

#[cfg(windows)]
fn write_zone_marker(source: &Path, staged: &Path) -> Result<()> {
    use std::io::Write;

    const ZONE_LIMIT: u64 = 64 * 1024;
    let mut output = File::create(zone_stream(staged))
        .context("Could not set the Windows security zone in the destination directory")?;
    match File::open(zone_stream(source)) {
        Ok(input) => {
            let size = io::copy(&mut input.take(ZONE_LIMIT + 1), &mut output)?;
            ensure!(
                size <= ZONE_LIMIT,
                "Windows security zone metadata is too large"
            );
        }
        // Legacy imports may have lost their original Windows zone marker.
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            output.write_all(b"[ZoneTransfer]\r\nZoneId=3\r\n")?;
        }
        Err(error) => {
            return Err(error).context("Could not read the saved table's Windows security zone");
        }
    }
    output.sync_all()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::{Catalog, TRAINER};

    const TABLE_BYTES: &[u8] = b"<?xml version=\"1.0\"?><CheatTable/>";

    fn imported_file(root: &Path, name: &str) -> (PathBuf, Entry) {
        let original = root.join(name);
        fs::write(&original, TABLE_BYTES).unwrap();
        let files = root.join("files");
        let catalog = Catalog::open(Path::new(":memory:")).unwrap();
        catalog.import(&original, &files, Some("A game")).unwrap();
        (files, catalog.entries().unwrap().pop().unwrap())
    }

    #[test]
    fn exports_a_managed_table_without_overwriting() {
        let dir = tempfile::tempdir().unwrap();
        let (files, entry) = imported_file(dir.path(), "input.ct");
        let destination = dir.path().join("Export été.CT");

        export_table(&files, &entry, &destination).unwrap();
        assert_eq!(fs::read(&destination).unwrap(), TABLE_BYTES);
        #[cfg(windows)]
        assert_eq!(
            fs::read(zone_stream(&destination)).unwrap(),
            b"[ZoneTransfer]\r\nZoneId=3\r\n"
        );

        fs::write(&destination, b"existing file").unwrap();
        assert!(export_table(&files, &entry, &destination).is_err());
        assert_eq!(fs::read(&destination).unwrap(), b"existing file");
    }

    #[cfg(windows)]
    #[test]
    fn preserves_the_saved_tables_windows_zone() {
        let dir = tempfile::tempdir().unwrap();
        let (files, entry) = imported_file(dir.path(), "input.ct");
        let source = files.join(entry.path.as_ref().unwrap());
        let marker = b"[ZoneTransfer]\r\nZoneId=4\r\n";
        fs::write(zone_stream(&source), marker).unwrap();
        let destination = dir.path().join("export.ct");

        export_table(&files, &entry, &destination).unwrap();
        assert_eq!(fs::read(zone_stream(&destination)).unwrap(), marker);
    }

    #[test]
    fn rejects_corruption_without_leaving_an_export() {
        let dir = tempfile::tempdir().unwrap();
        let (files, entry) = imported_file(dir.path(), "input.ct");
        let source = files.join(entry.path.as_ref().unwrap());
        let mut tampered = TABLE_BYTES.to_vec();
        tampered[0] = b'x';
        fs::write(source, tampered).unwrap();
        let export_dir = dir.path().join("exports");
        fs::create_dir(&export_dir).unwrap();

        let error = export_table(&files, &entry, &export_dir.join("table.ct")).unwrap_err();
        assert!(error.to_string().contains("SHA-256"));
        assert_eq!(fs::read_dir(export_dir).unwrap().count(), 0);
    }

    #[test]
    fn refuses_catalog_links_trainers_and_unmanaged_paths() {
        let dir = tempfile::tempdir().unwrap();
        let (files, mut table) = imported_file(dir.path(), "input.ct");
        let (_, trainer) = imported_file(dir.path(), "input.exe");
        let destination = dir.path().join("table.ct");
        assert_eq!(trainer.kind, TRAINER);
        assert_eq!(table.kind, TABLE);
        assert!(export_table(&files, &trainer, &destination).is_err());
        assert!(export_table(&files, &table, &dir.path().join("table.exe")).is_err());
        #[cfg(windows)]
        assert!(export_table(&files, &table, &dir.path().join("input.ct:alternate.ct")).is_err());

        table.provider = "remote".into();
        assert!(export_table(&files, &table, &destination).is_err());
        table.provider = "Local".into();
        table.path = Some(format!("../{}", table.path.unwrap()));
        assert!(export_table(&files, &table, &destination).is_err());
        assert!(!destination.exists());
    }
}
