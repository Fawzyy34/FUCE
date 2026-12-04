use std::collections::BTreeSet;

use anyhow::{Result, ensure};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use url::Url;

use super::{Provider, get};
use crate::{Entry, SAVE_EDITOR};

const PUBLISHER: &str = "https://universalsaveeditor.com";
const REVISION: &str = "e02ce7e27ea137d41f10276028259aac3574a46b";

// Reviewed Windows PC games with offline, local-save use and an individual publisher guide.
// For known aliases, keep the existing catalog name so favorites and variants share a game key.
const GAMES: &[(&str, &str)] = &[
    ("amnesia-the-dark-descent", "Amnesia: The Dark Descent"),
    ("batman-arkham-city", "Batman: Arkham City"),
    ("bioshock-infinite", "BioShock Infinite"),
    (
        "bug-fables-the-everlasting-sapling",
        "Bug Fables: The Everlasting Sapling",
    ),
    ("celeste", "Celeste"),
    ("control", "Control Ultimate Edition"),
    ("darkest-dungeon", "Darkest Dungeon"),
    ("darkest-dungeon-ii", "Darkest Dungeon II"),
    ("darkwood", "Darkwood"),
    ("dave-the-diver", "Dave the Diver"),
    ("deus-ex", "Deus Ex (2000)"),
    ("disco-elysium", "Disco Elysium"),
    ("dredge", "DREDGE"),
    ("epic-battle-fantasy-5", "Epic Battle Fantasy 5"),
    ("fallout", "Fallout"),
    ("fallout-2", "Fallout 2"),
    ("fallout-3", "Fallout 3"),
    ("fallout-4", "Fallout 4"),
    ("fallout-new-vegas", "Fallout: New Vegas"),
    ("ftl-faster-than-light", "FTL: Faster Than Light"),
    ("game-dev-tycoon", "Game Dev Tycoon"),
    ("hades", "Hades"),
    ("hades-ii", "Hades II"),
    ("hollow-knight", "Hollow Knight"),
    ("hollow-knight-silksong", "Hollow Knight: Silksong"),
    ("inscryption", "Inscryption"),
    ("into-the-breach", "Into the Breach"),
    ("invisible-inc", "Invisible, Inc."),
    ("kingdom-come-deliverance", "Kingdom Come: Deliverance"),
    ("moonlighter", "Moonlighter"),
    ("outer-wilds", "Outer Wilds"),
    ("prey", "Prey"),
    ("rimworld", "RimWorld"),
    ("road-96", "Road 96"),
    ("rogue-legacy", "Rogue Legacy"),
    ("subnautica", "Subnautica"),
    ("subnautica-below-zero", "Subnautica: Below Zero"),
    (
        "the-witcher-2-assassins-of-kings",
        "The Witcher 2: Assassins of Kings",
    ),
    ("the-witcher-3", "The Witcher 3: Wild Hunt"),
    ("undertale", "Undertale"),
    ("undertale-yellow", "Undertale Yellow"),
    (
        "vampire-the-masquerade-bloodlines",
        "Vampire: The Masquerade - Bloodlines",
    ),
    ("wasteland-2", "Wasteland 2"),
    ("xcom-chimera-squad", "XCOM: Chimera Squad"),
];

pub(super) fn fetch(client: &Client) -> Result<Vec<Entry>> {
    let upstream = format!(
        "https://raw.githubusercontent.com/Lucasifium/universal-save-editor/{REVISION}/docs/index.html"
    );
    parse(&String::from_utf8(get(client, &upstream)?)?)
}

fn parse(html: &str) -> Result<Vec<Entry>> {
    let page = Html::parse_document(html);
    let selector = Selector::parse("li[data-k] > a[href]").expect("static selector");
    let paths: BTreeSet<_> = page
        .select(&selector)
        .filter_map(|anchor| anchor.attr("href"))
        .collect();
    let provider = Provider::SaveEditor.name();
    GAMES
        .iter()
        .map(|&(slug, game)| {
            let path = format!("{slug}-save-editor/");
            ensure!(
                paths.contains(path.as_str()),
                "Missing reviewed save guide: {slug}"
            );
            Ok(Entry {
                provider: provider.into(),
                id: slug.into(),
                game: game.into(),
                title: provider.into(),
                kind: SAVE_EDITOR.into(),
                page: Some(format!("{PUBLISHER}/{path}")),
                revision: Some(REVISION.into()),
                digest: None,
                path: None,
            })
        })
        .collect()
}

pub(super) fn is_guide(url: &Url) -> bool {
    url.query().is_none()
        && url.fragment().is_none()
        && url
            .path()
            .strip_prefix('/')
            .and_then(|path| path.strip_suffix("-save-editor/"))
            .is_some_and(|slug| GAMES.iter().any(|&(game, _)| game == slug))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_upstream_indexes_cannot_replace_the_seed() {
        let rows = GAMES
            .iter()
            .map(|&(slug, _)| {
                format!(
                    r#"<li data-k="d"><a href="{slug}-save-editor/"><span>Game</span></a></li>"#
                )
            })
            .collect::<Vec<_>>();
        let html = rows.join("\n")
            + r#"<li data-k="x"><a href="unknown-game-save-editor/">Other</a></li>"#;
        assert_eq!(parse(&html).unwrap().len(), GAMES.len());
        assert!(parse(&rows[1..].join("\n")).is_err());
    }
}
