use std::collections::BTreeMap;

use anyhow::{Result, ensure};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use url::Url;

use super::{Provider, get};
use crate::{Entry, TRAINER, game_key};

const INDEX: &str = "https://archive.flingtrainer.com/";

pub(super) fn fetch(client: &Client) -> Result<Vec<Entry>> {
    let rows = parse(&String::from_utf8(get(client, INDEX)?)?)?;
    ensure!(rows.len() >= 100, "FLiNG archive index appears incomplete");
    Ok(rows)
}

pub(super) fn is_index(url: &Url) -> bool {
    url.path() == "/"
        && url.query().is_none()
        && url
            .fragment()
            .is_none_or(|value| value.starts_with(":~:text=") && value.len() <= 1100)
}

fn parse(html: &str) -> Result<Vec<Entry>> {
    let base = Url::parse(INDEX)?;
    let document = Html::parse_document(html);
    let links = Selector::parse("a[href]").expect("static selector");
    let mut rows = BTreeMap::new();
    for anchor in document.select(&links) {
        let Some(file) = anchor.attr("href").and_then(|href| base.join(href).ok()) else {
            continue;
        };
        let Some(name) = file.path().strip_prefix("/files/") else {
            continue;
        };
        if file.origin() != base.origin()
            || !file.username().is_empty()
            || file.password().is_some()
            || file.query().is_some()
            || file.fragment().is_some()
            || name.contains('/')
            || !name.to_ascii_lowercase().ends_with(".rar")
            || name.len() > 350
        {
            continue;
        }
        let title = anchor.text().collect::<String>().trim().to_owned();
        let Some(game) = game_name(&title) else {
            continue;
        };
        let mut page = base.clone();
        let text = title
            .replace('%', "%25")
            .replace(',', "%2C")
            .replace('-', "%2D");
        page.set_fragment(Some(&format!(":~:text={text}")));

        rows.entry(name.to_owned()).or_insert_with(|| Entry {
            provider: Provider::FlingArchive.name().into(),
            id: name.to_owned(),
            game,
            title,
            kind: TRAINER.into(),
            page: Some(page.into()),
            revision: None,
            digest: None,
            path: None,
        });
    }
    ensure!(!rows.is_empty(), "No FLiNG archive listings found");
    Ok(rows.into_values().collect())
}

fn game_name(title: &str) -> Option<String> {
    if title.len() > 300 || title.chars().any(char::is_control) {
        return None;
    }
    let (label, trainer) = title.rsplit_once(" Plus ")?;
    let (options, suffix) = trainer.split_once(' ')?;
    if options.parse::<u16>().is_err() || !suffix.starts_with("Trainer") {
        return None;
    }
    let split = label.match_indices(' ').find_map(|(offset, _)| {
        let tail = &label[offset + 1..];
        let version = tail.strip_prefix('v').is_some_and(|version| {
            version
                .trim_start_matches('.')
                .as_bytes()
                .first()
                .is_some_and(u8::is_ascii_digit)
        });
        (version || tail.starts_with("Update ") || tail.starts_with("Early Access"))
            .then_some(offset)
    });
    let game = label[..split.unwrap_or(label.len())].replace('_', ": ");
    let game = game.strip_suffix(" Steam").unwrap_or(&game).trim();
    let key = game_key(game);
    if key.is_empty()
        || key
            .split_whitespace()
            .any(|part| matches!(part, "multiplayer" | "bypass"))
    {
        return None;
    }
    Some(game.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_variants_and_only_links_to_the_official_index() {
        let rows = parse(r#"
            <a href="files/Tomb Raider 2 v1.0 Plus 2 Trainer.rar">Tomb Raider 2 v1.0 Plus 2 Trainer</a>
            <a href="files/Tomb Raider 2 v1.1 Plus 3 Trainer.rar">Tomb Raider 2 v1.1 Plus 3 Trainer</a>
            <a href="files/Unknown Multiplayer Plus 1 Trainer.rar">Unknown Multiplayer Plus 1 Trainer</a>
            <a href="https://elsewhere.invalid/files/Other Plus 1 Trainer.rar">Other Plus 1 Trainer</a>
        "#).unwrap();
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|row| {
            row.game == "Tomb Raider 2"
                && row.path.is_none()
                && row
                    .page
                    .as_deref()
                    .is_some_and(super::super::is_source_page)
        }));
        assert!(!super::super::is_source_page(
            "https://archive.flingtrainer.com/files/file.rar"
        ));
    }
}
