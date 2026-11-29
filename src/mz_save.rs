//! Stock RPG Maker MZ desktop saves use UTF-8 text containing the bytes of a zlib stream.

use std::{
    fs::{self, File},
    io::{Read, Write},
    ops::Range,
    path::Path,
};

use anyhow::{Context, Result, ensure};
use flate2::{Compression, Decompress, FlushDecompress, Status, write::ZlibEncoder};
use serde::Deserialize;
use serde_json::value::RawValue;

const FILE_LIMIT: usize = 8 * 1024 * 1024;
const JSON_LIMIT: usize = 16 * 1024 * 1024;
pub const MAX_GOLD: u32 = 99_999_999;

pub struct Save {
    json: String,
    gold_at: Range<usize>,
    gold: u32,
}

#[derive(Deserialize)]
struct Contents<'a> {
    #[serde(borrow)]
    party: Party<'a>,
}

#[derive(Deserialize)]
struct Party<'a> {
    #[serde(rename = "@")]
    class: &'a str,
    #[serde(rename = "_gold", borrow)]
    gold: &'a RawValue,
}

impl Save {
    pub fn open(path: &Path) -> Result<Self> {
        check_path(path)?;
        ensure!(
            fs::symlink_metadata(path)?.is_file(),
            "Select a regular save file"
        );
        let mut packed = String::new();
        File::open(path)?
            .take((FILE_LIMIT + 1) as u64)
            .read_to_string(&mut packed)
            .context("The save is not MZ desktop UTF-8 data")?;
        ensure!(
            packed.len() <= FILE_LIMIT,
            "The save exceeds the file size limit"
        );

        let compressed = packed
            .chars()
            .map(|ch| u8::try_from(u32::from(ch)))
            .collect::<Result<Vec<_>, _>>()
            .context("The MZ zlib data contains a non-byte character")?;
        let mut bytes = Vec::with_capacity(JSON_LIMIT + 1);
        let mut decoder = Decompress::new(true);
        let status = decoder.decompress_vec(&compressed, &mut bytes, FlushDecompress::Finish)?;
        ensure!(
            bytes.len() <= JSON_LIMIT,
            "The expanded save exceeds the size limit"
        );
        ensure!(
            status == Status::StreamEnd && decoder.total_in() == compressed.len() as u64,
            "The save contains an incomplete or extra zlib stream"
        );
        let mut json = String::from_utf8(bytes)?;
        let contents: Contents<'_> =
            serde_json::from_str(&json).context("The save has no supported MZ party data")?;
        ensure!(
            contents.party.class == "Game_Party",
            "The save has a nonstandard MZ party"
        );
        let value = contents.party.gold.get();
        let gold: u32 =
            serde_json::from_str(value).context("The party gold is not a nonnegative integer")?;
        check_gold(gold)?;
        // RawValue borrows the exact text of _gold, so other data stays byte-for-byte intact.
        let first = value.as_ptr() as usize - json.as_ptr() as usize;
        let gold_at = first..first + value.len();
        json.shrink_to_fit();
        Ok(Self {
            json,
            gold_at,
            gold,
        })
    }

    pub fn gold(&self) -> u32 {
        self.gold
    }

    pub fn write_copy(&self, gold: u32, destination: &Path) -> Result<()> {
        check_path(destination)?;
        check_gold(gold)?;
        let gold = gold.to_string();
        ensure!(
            self.json.len() - self.gold_at.len() + gold.len() <= JSON_LIMIT,
            "The expanded copy exceeds the size limit"
        );

        let json = self.json.as_bytes();
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::fast());
        encoder.write_all(&json[..self.gold_at.start])?;
        encoder.write_all(gold.as_bytes())?;
        encoder.write_all(&json[self.gold_at.end..])?;
        let packed: String = encoder.finish()?.into_iter().map(char::from).collect();
        ensure!(
            packed.len() <= FILE_LIMIT,
            "The new save exceeds the file size limit"
        );
        let parent = destination.parent().context("Select a save directory")?;
        let mut staged = tempfile::NamedTempFile::new_in(parent)?;
        staged.write_all(packed.as_bytes())?;
        staged.as_file().sync_all()?;
        staged
            .persist_noclobber(destination)
            .context("Select a new filename. Existing files are kept")?;
        Ok(())
    }
}

fn check_gold(gold: u32) -> Result<()> {
    ensure!(
        gold <= MAX_GOLD,
        "Gold exceeds the stock RPG Maker MZ limit"
    );
    Ok(())
}

fn check_path(path: &Path) -> Result<()> {
    ensure!(path.is_absolute(), "Select an absolute save path");
    ensure!(
        path.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| !name.contains(':'))
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("rmmzsave")),
        "Select a regular .rmmzsave path"
    );
    Ok(())
}
