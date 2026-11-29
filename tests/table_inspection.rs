use std::{fs, io::Cursor};

use fuce::{Entry, TABLE, copy_file, inspect_table};

fn store(dir: &std::path::Path, xml: &str) -> Entry {
    let saved = copy_file(Cursor::new(xml), dir, TABLE).unwrap();
    Entry {
        provider: "Local".into(),
        id: format!("{TABLE}:{}:single player", saved.sha256),
        game: "Single player".into(),
        title: "Fixture".into(),
        kind: TABLE.into(),
        page: None,
        revision: None,
        digest: None,
        path: Some(format!("{}.ct", saved.sha256)),
    }
}

#[test]
fn inspects_nested_entries_and_declared_scripts_without_running_them() {
    let dir = tempfile::tempdir().unwrap();
    let table = store(
        dir.path(),
        r#"
        <CheatTable CheatEngineTableVersion="46">
          <CheatEntries>
            <CheatEntry><CheatEntries>
              <CheatEntry><VariableType>Auto Assembler Script</VariableType><AssemblerScript>[ENABLE]</AssemblerScript></CheatEntry>
            </CheatEntries></CheatEntry>
          </CheatEntries>
          <LuaScript>error("inspection must not execute this")</LuaScript>
          <Files><Example Encoding="Ascii85">fixture</Example></Files>
        </CheatTable>"#,
    );
    let info = inspect_table(dir.path(), &table).unwrap();
    assert_eq!(info.entries, 2);
    assert_eq!(info.lua_scripts, 1);
    assert_eq!(info.assembler_scripts, 1);
    assert_eq!(info.embedded_files, 1);
}

#[test]
fn rejects_malformed_xml_dtd_and_tampered_managed_files() {
    let dir = tempfile::tempdir().unwrap();
    for invalid in [
        "<CheatTable><CheatEntry></CheatTable>",
        "<NotACheatTable/>",
        "<!DOCTYPE CheatTable [<!ENTITY a 'test'>]><CheatTable>&a;</CheatTable>",
    ] {
        let table = store(dir.path(), invalid);
        assert!(inspect_table(dir.path(), &table).is_err());
    }
    let table = store(dir.path(), "<CheatTable/>");
    assert!(inspect_table(dir.path(), &table).is_ok());
    fs::write(
        dir.path().join(table.path.as_ref().unwrap()),
        "<CheatTable><!--tampered--></CheatTable>",
    )
    .unwrap();
    assert!(inspect_table(dir.path(), &table).is_err());
}
