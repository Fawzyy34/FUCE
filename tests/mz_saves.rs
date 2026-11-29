use std::{fs, io::Read};

use fuce::mz_save::Save;

// Generated with Node zlib then written as the MZ engine's UTF-8 binary string.
const FILE: &[u8] = include_bytes!("fixtures/mz-stock.rmmzsave");

#[test]
fn edits_gold_in_a_new_file_and_keeps_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let original = dir.path().join("file1.rmmzsave");
    let copy = dir.path().join("file2.rmmzsave");
    fs::write(&original, FILE).unwrap();

    let save = Save::open(&original).unwrap();
    assert_eq!(save.gold(), 123);
    assert!(save.write_copy(100_000_000, &copy).is_err());
    assert!(!copy.exists());
    assert!(save.write_copy(900, &original).is_err());
    assert!(
        save.write_copy(900, &dir.path().join("file2.json"))
            .is_err()
    );
    save.write_copy(900, &copy).unwrap();
    assert!(save.write_copy(901, &copy).is_err());
    assert_eq!(Save::open(&copy).unwrap().gold(), 900);
    assert_eq!(fs::read(original).unwrap(), FILE);
    let decode = |file: &[u8]| {
        let zlib: Vec<_> = std::str::from_utf8(file)
            .unwrap()
            .chars()
            .map(|ch| u8::try_from(u32::from(ch)).unwrap())
            .collect();
        let mut json = String::new();
        flate2::read::ZlibDecoder::new(zlib.as_slice())
            .read_to_string(&mut json)
            .unwrap();
        json
    };
    assert_eq!(
        decode(&fs::read(copy).unwrap()),
        decode(FILE).replace(r#""_gold":123"#, r#""_gold":900"#)
    );
}

#[test]
fn rejects_truncated_and_trailing_compressed_data() {
    let dir = tempfile::tempdir().unwrap();
    let input = dir.path().join("slot.rmmzsave");
    fs::write(&input, &FILE[..FILE.len() - 2]).unwrap();
    assert!(Save::open(&input).is_err());
    let mut trailing = FILE.to_vec();
    trailing.extend(b"x");
    fs::write(&input, trailing).unwrap();
    assert!(Save::open(&input).is_err());
    fs::write(&input, b"{}").unwrap();
    assert!(Save::open(&input).is_err());
}
