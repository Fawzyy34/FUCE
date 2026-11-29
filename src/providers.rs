use std::{collections::BTreeMap, io::Read, path::Path, time::Duration};

use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use serde::Deserialize;
use url::Url;

use crate::{Entry, FileCopy, TABLE, TRAINER, copy_file, game_key};

const FLING: &str = "https://flingtrainer.com/all-trainers/";
const INDEX_LIMIT: u64 = 8 * 1024 * 1024;
const TABLE_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Fling,
    Mydev,
    Minnowo,
    Pillars,
    Sekiro,
}

struct Repo {
    slug: &'static str,
    license: &'static str,
    title: Option<&'static str>,
}

impl Provider {
    pub const ALL: [Self; 5] = [
        Self::Fling,
        Self::Mydev,
        Self::Minnowo,
        Self::Pillars,
        Self::Sekiro,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fling => "FLiNG",
            Self::Mydev => "Mydev",
            Self::Minnowo => "Minnowo",
            Self::Pillars => "DavidKendig",
            Self::Sekiro => "Ninsec",
        }
    }

    pub fn by_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|provider| provider.name() == name)
    }

    pub fn license(self) -> Option<&'static str> {
        self.repo().map(|repo| repo.license)
    }

    fn repo(self) -> Option<Repo> {
        let (slug, license, title) = match self {
            Self::Fling => return None,
            Self::Mydev => ("bbfox0703/Mydev-Cheat-Engine-Tables", "GPL-3.0", None),
            Self::Minnowo => ("Minnowo/cheat-engine-tables", "GPL-3.0", None),
            Self::Pillars => (
                "DavidKendig/Cheat-Engine-Tables",
                "MIT",
                Some("Pillars of Eternity"),
            ),
            Self::Sekiro => (
                "Ninsec/sekiro-shadows-die-modify",
                "MIT",
                Some("Sekiro: Shadows Die Twice"),
            ),
        };
        Some(Repo {
            slug,
            license,
            title,
        })
    }

    pub fn fetch(self) -> Result<Vec<Entry>> {
        let client = client()?;
        match self.repo() {
            Some(repo) => fetch_repo(&client, self, &repo),
            None => {
                let entries = parse_fling(&String::from_utf8(get(&client, FLING)?)?)?;
                ensure!(entries.len() >= 100, "FLiNG listing appears incomplete");
                Ok(entries)
            }
        }
    }
}

fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!("FUCE/", env!("CARGO_PKG_VERSION")))
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(30))
        .build()?)
}

fn get(client: &Client, url: &str) -> Result<Vec<u8>> {
    get_bounded(client, url, INDEX_LIMIT)
}

fn get_bounded(client: &Client, url: &str, limit: u64) -> Result<Vec<u8>> {
    let response = client.get(url).send()?.error_for_status()?;
    ensure!(response.status().is_success(), "HTTP {}", response.status());
    let mut data = Vec::new();
    response.take(limit + 1).read_to_end(&mut data)?;
    ensure!(
        data.len() as u64 <= limit,
        "Response exceeds the size limit"
    );
    Ok(data)
}

pub fn parse_fling(html: &str) -> Result<Vec<Entry>> {
    let base = Url::parse(FLING)?;
    let page = Html::parse_document(html);
    let mut entries = BTreeMap::new();
    for anchor in
        page.select(&Selector::parse(".az-listing .az-columns a[href]").expect("static selector"))
    {
        let Some(url) = anchor.attr("href").and_then(|href| base.join(href).ok()) else {
            continue;
        };
        let Some(slug) = url
            .path()
            .strip_prefix("/trainer/")
            .map(|s| s.trim_end_matches('/'))
        else {
            continue;
        };
        if url.origin() != base.origin()
            || !url.username().is_empty()
            || url.password().is_some()
            || slug.is_empty()
            || !slug.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        {
            continue;
        }
        let title = anchor
            .text()
            .collect::<String>()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let Some(game) = title
            .strip_suffix(" Trainer")
            .filter(|s| s.len() <= 180 && !game_key(s).is_empty())
        else {
            continue;
        };
        let game = game.to_owned();
        entries.entry(slug.to_owned()).or_insert_with(|| Entry {
            provider: Provider::Fling.name().into(),
            id: slug.to_owned(),
            game,
            title,
            kind: TRAINER.into(),
            page: Some(format!("https://flingtrainer.com/trainer/{slug}/")),
            revision: None,
            digest: None,
            path: None,
        });
    }
    ensure!(!entries.is_empty(), "No FLiNG trainer links found");
    Ok(entries.into_values().collect())
}

#[derive(Deserialize)]
struct Commit {
    sha: String,
}

#[derive(Deserialize)]
struct Tree {
    truncated: bool,
    tree: Vec<Blob>,
}

#[derive(Deserialize)]
struct Blob {
    path: String,
    sha: String,
    size: Option<u64>,
    #[serde(rename = "type")]
    kind: String,
}

#[derive(Deserialize)]
struct RepoMetadata {
    default_branch: String,
    license: Option<RepoLicense>,
}

#[derive(Deserialize)]
struct RepoLicense {
    spdx_id: String,
}

fn fetch_repo(client: &Client, provider: Provider, repo: &Repo) -> Result<Vec<Entry>> {
    let api = format!("https://api.github.com/repos/{}", repo.slug);
    let current: RepoMetadata = serde_json::from_slice(&get(client, &api)?)?;
    ensure!(
        current
            .license
            .is_some_and(|value| value.spdx_id == repo.license),
        "Source license changed or is unconfirmed"
    );
    let mut branch_url = Url::parse(&format!("{api}/commits/"))?;
    branch_url
        .path_segments_mut()
        .expect("HTTPS base")
        .pop_if_empty()
        .push(&current.default_branch);
    let commit: Commit = serde_json::from_slice(&get(client, branch_url.as_str())?)?;
    ensure!(is_sha(&commit.sha), "Invalid Git revision");
    let tree: Tree = serde_json::from_slice(&get(
        client,
        &format!("{api}/git/trees/{}?recursive=1", commit.sha),
    )?)?;
    ensure!(!tree.truncated, "GitHub returned an incomplete tree");
    let entries = tree
        .tree
        .into_iter()
        .filter(|blob| {
            blob.kind == "blob"
                && is_table(&blob.path)
                && blob
                    .size
                    .is_some_and(|size| (1..=TABLE_LIMIT).contains(&size))
        })
        .map(|blob| {
            ensure!(is_sha(&blob.sha), "Invalid Git blob hash");
            let title = blob.path.rsplit('/').next().expect("nonempty table path");
            let stem = title.rsplit_once('.').expect("table extension").0;
            let game = match provider {
                Provider::Minnowo => match stem {
                    "AppleWorm2" => "Apple Worm 2",
                    "PlantsvsZombies" => "Plants vs. Zombies",
                    _ => stem,
                },
                _ => repo
                    .title
                    .unwrap_or_else(|| blob.path.split_once('/').map_or(stem, |(game, _)| game)),
            };
            Ok(Entry {
                provider: provider.name().into(),
                id: blob.path.clone(),
                game: game.to_owned(),
                title: title.to_owned(),
                kind: TABLE.into(),
                page: Some(git_url(repo.slug, &commit.sha, &blob.path, false)?.into()),
                revision: Some(commit.sha.clone()),
                digest: Some(blob.sha),
                path: None,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    ensure!(!entries.is_empty(), "No supported tables found");
    Ok(entries)
}

fn is_sha(sha: &str) -> bool {
    sha.len() == 40 && sha.bytes().all(|byte| byte.is_ascii_hexdigit())
}

fn is_table(path: &str) -> bool {
    path.rsplit_once('.')
        .is_some_and(|(_, ext)| ext.eq_ignore_ascii_case("ct"))
}

fn git_url(repo: &str, sha: &str, path: &str, raw: bool) -> Result<Url> {
    ensure!(is_sha(sha) && is_table(path), "Invalid table reference");
    let prefix = if raw {
        format!("https://raw.githubusercontent.com/{repo}/{sha}/")
    } else {
        format!("https://github.com/{repo}/blob/{sha}/")
    };
    let mut url = Url::parse(&prefix)?;
    let mut segments = url.path_segments_mut().expect("HTTPS base");
    segments.pop_if_empty();
    for part in path.split('/') {
        ensure!(
            !matches!(part, "" | "." | "..")
                && !part.contains('\\')
                && !part.chars().any(char::is_control),
            "Invalid table path"
        );
        segments.push(part);
    }
    drop(segments);
    Ok(url)
}

pub fn download_table(entry: &Entry, directory: &Path) -> Result<FileCopy> {
    ensure!(entry.kind == TABLE, "Unsupported download");
    let repo = Provider::by_name(&entry.provider)
        .and_then(Provider::repo)
        .context("Unsupported source")?;
    let sha = entry.revision.as_deref().context("Missing Git revision")?;
    let raw = git_url(repo.slug, sha, &entry.id, true)?;
    let data = get_bounded(&client()?, raw.as_str(), TABLE_LIMIT)?;
    let mut git = sha1_smol::Sha1::new();
    git.update(format!("blob {}\0", data.len()).as_bytes());
    git.update(&data);
    ensure!(
        entry.digest.as_deref() == Some(git.digest().to_string().as_str()),
        "Git blob integrity check failed"
    );
    copy_file(data.as_slice(), directory, TABLE)
}

pub fn is_source_page(page: &str) -> bool {
    Url::parse(page).is_ok_and(|url| {
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && match url.host_str() {
                Some("flingtrainer.com") => url.path().starts_with("/trainer/"),
                Some("github.com") => Provider::ALL
                    .into_iter()
                    .filter_map(Provider::repo)
                    .any(|repo| url.path().starts_with(&format!("/{}/blob/", repo.slug))),
                _ => false,
            }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn git_url_keeps_filename_inside_pinned_repository() {
        let sha = "d6ad3af3aace64aab26f109a3920a420d76fad73";
        let repo = Provider::Mydev.repo().unwrap().slug;
        let url = git_url(repo, sha, "Atelier/& #?.CT", true).unwrap();
        assert_eq!(url.host_str(), Some("raw.githubusercontent.com"));
        assert!(url.path().ends_with("/Atelier/&%20%23%3F.CT"));
        assert!(git_url(repo, sha, "../elsewhere.ct", true).is_err());
        assert!(git_url(repo, sha, "folder\\other.CT", true).is_err());
    }
}
