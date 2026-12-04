use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, ensure};
use reqwest::{StatusCode, blocking::Client, header};
use serde::{Deserialize, Serialize};

use super::{
    Blob, INDEX_LIMIT, RepoMetadata, client, download_git_table, git_url, is_sha, load_revision,
    load_tree_at, read_response,
};
use crate::{Catalog, Entry, FileCopy, TABLE, game_key};

const SEARCH_LOG: &str = "GitHub discovery";
const SEARCH_PAGES: u32 = 2;
const RESULTS_PER_PAGE: usize = 100;
const TREE_PROBES: usize = 6;
const QUERIES: &[(&str, &str)] = &[
    (
        "cheat-engine-tables",
        "topic:cheat-engine-tables fork:false",
    ),
    (
        "cheat-tables",
        r#""cheat engine tables" in:name,description,readme fork:false"#,
    ),
    (
        "ct-collections",
        r#""cheat tables" in:name,description fork:false"#,
    ),
    (
        "ct-authors",
        r#""cheat engine" in:description topic:cheat-engine fork:false"#,
    ),
];
pub const MAX_REVIEW: usize = 10_000;

#[derive(Debug)]
pub(super) struct GitHubLimit {
    search: bool,
    resume: u64,
}

impl std::fmt::Display for GitHubLimit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "GitHub rate limit reached. Retry in {} seconds",
            self.resume.saturating_sub(now())
        )
    }
}

impl std::error::Error for GitHubLimit {}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

pub(super) fn github_limit(response: &reqwest::blocking::Response) -> Option<GitHubLimit> {
    if response.url().host_str() != Some("api.github.com") {
        return None;
    }
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
    };
    let retry = header("retry-after").and_then(|value| value.parse::<u64>().ok());
    let exhausted = header("x-ratelimit-remaining") == Some("0");
    let limited = response.status() == StatusCode::TOO_MANY_REQUESTS
        || response.status() == StatusCode::FORBIDDEN && (exhausted || retry.is_some());
    if !limited {
        return None;
    }
    let time = now();
    let resume = retry
        .map(|seconds| time.saturating_add(seconds))
        .or_else(|| header("x-ratelimit-reset").and_then(|value| value.parse::<u64>().ok()))
        .unwrap_or(time + 60)
        .clamp(time + 1, time + 86_400);
    Some(GitHubLimit {
        search: response.url().path().starts_with("/search/"),
        resume,
    })
}

fn quota_key(search: bool) -> &'static str {
    if search {
        "github-quota/search"
    } else {
        "github-quota/core"
    }
}

fn pending_quota(db: &Catalog, search: bool) -> Result<Option<GitHubLimit>> {
    Ok(db
        .setting(quota_key(search))?
        .and_then(|stored| stored.parse::<u64>().ok())
        .filter(|resume| *resume > now())
        .map(|resume| GitHubLimit { search, resume }))
}

fn save_quota(db: &Catalog, error: &anyhow::Error) -> Result<bool> {
    let Some(limit) = error.downcast_ref::<GitHubLimit>() else {
        return Ok(false);
    };
    db.set_setting(quota_key(limit.search), &limit.resume.to_string())?;
    Ok(true)
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Candidate {
    #[serde(rename = "full_name")]
    pub slug: String,
    pub description: Option<String>,
    license: Option<License>,
    #[serde(default)]
    pub fork: bool,
    #[serde(default)]
    private: bool,
    #[serde(default)]
    disabled: bool,
    #[serde(default)]
    pub stargazers_count: u32,
    #[serde(default)]
    default_branch: Option<String>,
    #[serde(default)]
    pushed_at: Option<String>,
    #[serde(default)]
    pub table_count: Option<usize>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
struct License {
    spdx_id: String,
}

impl Candidate {
    pub fn license(&self) -> Option<&str> {
        self.license
            .as_ref()
            .map(|data| data.spdx_id.as_str())
            .filter(|value| allowed_license(value))
    }

    pub fn page(&self) -> Option<String> {
        let slug = normalize_slug(&self.slug)?;
        Some(format!("https://github.com/{slug}"))
    }
}

#[derive(Default, Deserialize, Serialize)]
struct CachedSearch {
    etag: Option<String>,
    candidates: Vec<Candidate>,
    #[serde(default)]
    has_next: bool,
}

#[derive(Deserialize)]
struct SearchResult {
    incomplete_results: bool,
    items: Vec<Candidate>,
}

fn registry_candidates() -> Result<Vec<Candidate>> {
    #[derive(Deserialize)]
    struct Source {
        url: String,
    }
    #[derive(Deserialize)]
    struct Attribution {
        text: String,
    }
    #[derive(Deserialize)]
    struct RegistryItem {
        source: Source,
        attribution: Attribution,
    }
    let items: Vec<RegistryItem> = serde_json::from_str(include_str!("soloforge.json"))?;
    Ok(items
        .into_iter()
        .filter_map(|item| {
            Some(Candidate {
                slug: normalize_slug(item.source.url.strip_prefix("https://github.com/")?)?,
                description: Some(item.attribution.text),
                license: None,
                fork: false,
                private: false,
                disabled: false,
                stargazers_count: 0,
                default_branch: None,
                pushed_at: None,
                table_count: None,
            })
        })
        .collect())
}

pub struct Discovery {
    pub candidates: Vec<Candidate>,
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ReviewedFile {
    pub path: String,
    pub game: String,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ApprovedRepo {
    pub slug: String,
    pub license: String,
    pub files: Vec<ReviewedFile>,
}

pub struct Review {
    pub candidate: Candidate,
    pub revision: String,
    pub tables: Vec<Entry>,
    pub skipped: usize,
}

#[derive(Deserialize)]
pub(crate) struct BundledRepo {
    pub approval: ApprovedRepo,
    pub entries: Vec<Entry>,
}

pub fn seed(db: &mut Catalog) -> Result<()> {
    const VERSION: &str = "reviewed-github-seed-v1";
    if db.setting(VERSION)?.is_none() {
        let sources: Vec<BundledRepo> = serde_json::from_str(include_str!("approved_seed.json"))?;
        db.seed_discovered(VERSION, &sources)?;
    }
    Ok(())
}

pub fn normalize_slug(input: &str) -> Option<String> {
    let (owner, repo) = input.trim().split_once('/')?;
    let word = |part: &str, max| {
        !part.is_empty()
            && part.len() <= max
            && part
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
            && part != "."
            && part != ".."
    };
    (word(owner, 39) && !owner.contains(['.', '_']) && word(repo, 100) && !repo.ends_with(".git"))
        .then(|| {
            format!(
                "{}/{}",
                owner.to_ascii_lowercase(),
                repo.to_ascii_lowercase()
            )
        })
}

fn allowed_license(license: &str) -> bool {
    matches!(
        license,
        "0BSD"
            | "AGPL-3.0"
            | "AGPL-3.0-only"
            | "AGPL-3.0-or-later"
            | "Apache-2.0"
            | "BSD-2-Clause"
            | "BSD-3-Clause"
            | "CC0-1.0"
            | "GPL-2.0"
            | "GPL-2.0-only"
            | "GPL-2.0-or-later"
            | "GPL-3.0"
            | "GPL-3.0-only"
            | "GPL-3.0-or-later"
            | "MIT"
            | "MPL-2.0"
            | "Unlicense"
            | "WTFPL"
    )
}

pub fn provider_id(slug: &str) -> Option<String> {
    Some(format!("GitHub/{}", normalize_slug(slug)?))
}

pub(super) fn github_get(http: &Client, url: &str) -> reqwest::blocking::RequestBuilder {
    let request = http
        .get(url)
        .header(header::ACCEPT, "application/vnd.github+json");
    if url.starts_with("https://api.github.com/")
        && let Ok(token) = std::env::var("FUCE_GITHUB_TOKEN")
        && !token.trim().is_empty()
    {
        return request.bearer_auth(token);
    }
    request
}

fn cached(db: &Catalog, key: &str) -> Result<CachedSearch> {
    match db.setting(key)? {
        Some(value) => Ok(serde_json::from_str(&value)?),
        None => Ok(CachedSearch::default()),
    }
}

fn search_page(
    http: &Client,
    query: &str,
    page: u32,
    previous: &CachedSearch,
) -> Result<Option<CachedSearch>> {
    let query = format!("{query} is:public");
    let mut request = github_get(http, "https://api.github.com/search/repositories").query(&[
        ("q", query),
        ("per_page", RESULTS_PER_PAGE.to_string()),
        ("page", page.to_string()),
    ]);
    if let Some(etag) = &previous.etag {
        request = request.header(header::IF_NONE_MATCH, etag);
    }
    let response = request.send()?;
    if response.status() == StatusCode::NOT_MODIFIED {
        return Ok(None);
    }
    let etag = response
        .headers()
        .get(header::ETAG)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let found: SearchResult = serde_json::from_slice(&read_response(response, INDEX_LIMIT)?)?;
    ensure!(
        !found.incomplete_results,
        "GitHub returned incomplete search results"
    );
    let has_next = found.items.len() >= RESULTS_PER_PAGE;
    Ok(Some(CachedSearch {
        etag,
        candidates: found
            .items
            .into_iter()
            .filter(|candidate| {
                !candidate.private && !candidate.disabled && candidate.page().is_some()
            })
            .collect(),
        has_next,
    }))
}

fn merge_candidates(candidates: impl IntoIterator<Item = Candidate>) -> Vec<Candidate> {
    let mut by_slug = BTreeMap::new();
    for candidate in candidates {
        if !candidate.private
            && let Some(slug) = normalize_slug(&candidate.slug)
        {
            by_slug.insert(slug, candidate);
        }
    }
    let mut candidates: Vec<_> = by_slug.into_values().collect();
    candidates.sort_by(|a, b| {
        b.license()
            .is_some()
            .cmp(&a.license().is_some())
            .then_with(|| b.stargazers_count.cmp(&a.stargazers_count))
            .then_with(|| a.slug.cmp(&b.slug))
    });
    candidates
}

#[derive(Deserialize, Serialize)]
struct TreeProbe {
    pushed_at: String,
    tables: usize,
}

fn probe_tree(http: &Client, slug: &str, branch: &str) -> Result<usize> {
    let mut url = url::Url::parse(&format!("https://api.github.com/repos/{slug}/git/trees/"))?;
    url.path_segments_mut()
        .expect("HTTPS URL")
        .pop_if_empty()
        .push(branch);
    url.query_pairs_mut().append_pair("recursive", "1");
    let tree: super::Tree = serde_json::from_slice(&read_response(
        github_get(http, url.as_str()).send()?,
        INDEX_LIMIT,
    )?)?;
    ensure!(!tree.truncated, "GitHub returned an incomplete tree");
    Ok(tree
        .tree
        .into_iter()
        .filter(|blob| regular_table(blob) && is_sha(&blob.sha))
        .map(|blob| blob.sha)
        .collect::<BTreeSet<_>>()
        .len())
}

fn enrich_candidates(
    db: &Catalog,
    http: Option<&Client>,
    candidates: &mut [Candidate],
    problems: &mut Vec<String>,
) -> Result<()> {
    const KEY: &str = "github-tree-probes-v1";
    let mut checked: BTreeMap<String, TreeProbe> =
        serde_json::from_str(db.setting(KEY)?.as_deref().unwrap_or("{}"))?;
    let mut remaining = if pending_quota(db, false)?.is_none() {
        TREE_PROBES
    } else {
        0
    };
    let mut changed = false;
    for candidate in candidates {
        let Some(slug) = normalize_slug(&candidate.slug) else {
            continue;
        };
        let Some(pushed_at) = candidate.pushed_at.as_deref() else {
            continue;
        };
        if let Some(previous) = checked
            .get(&slug)
            .filter(|previous| previous.pushed_at == pushed_at)
        {
            candidate.table_count = Some(previous.tables);
            continue;
        }
        if candidate.license().is_none() || candidate.fork || remaining == 0 {
            continue;
        }
        let (Some(http), Some(branch)) = (http, candidate.default_branch.as_deref()) else {
            continue;
        };
        remaining -= 1;
        match probe_tree(http, &slug, branch) {
            Ok(count) => {
                checked.insert(
                    slug,
                    TreeProbe {
                        pushed_at: pushed_at.into(),
                        tables: count,
                    },
                );
                candidate.table_count = Some(count);
                changed = true;
            }
            Err(error) => {
                if save_quota(db, &error)? {
                    remaining = 0;
                }
                problems.push(format!("{slug}: {error:#}"));
            }
        }
    }
    if changed {
        db.set_setting(KEY, &serde_json::to_string(&checked)?)?;
    }
    Ok(())
}

pub fn discover(db: &Catalog, manual: bool) -> Result<Discovery> {
    let search = if manual {
        !db.attempted_within(SEARCH_LOG, 60)?
    } else {
        !db.recently_attempted(SEARCH_LOG)?
    };
    let quota = pending_quota(db, true)?;
    let mut http = (search && quota.is_none()).then(client).transpose()?;
    let attempted = http.is_some();
    let mut candidates = registry_candidates()?;
    let mut problems = Vec::new();
    if let Some(limit) = quota {
        problems.push(limit.to_string());
    }
    for &(name, query) in QUERIES {
        for number in 1..=SEARCH_PAGES {
            let key = format!("github-search-v2/{name}/{number}");
            let mut page = cached(db, &key)?;
            if let Some(connection) = &http {
                match search_page(connection, query, number, &page) {
                    Ok(Some(updated)) => {
                        db.set_setting(&key, &serde_json::to_string(&updated)?)?;
                        page = updated;
                    }
                    Ok(None) => {}
                    Err(error) => {
                        if save_quota(db, &error)? {
                            http = None;
                        }
                        problems.push(format!("{name}/{number}: {error:#}"));
                    }
                }
            }
            candidates.extend(page.candidates);
            if !page.has_next {
                break;
            }
        }
    }
    let mut candidates = merge_candidates(candidates);
    enrich_candidates(db, http.as_ref(), &mut candidates, &mut problems)?;
    candidates.sort_by_key(|candidate| std::cmp::Reverse(candidate.table_count.unwrap_or(0)));
    if attempted {
        db.log_sync(
            SEARCH_LOG,
            &format!(
                "{} candidates, {} failed searches",
                candidates.len(),
                problems.len()
            ),
        )?;
    }
    Ok(Discovery {
        candidates,
        problems,
    })
}

pub fn review(slug: &str) -> Result<Review> {
    let slug = normalize_slug(slug).context("Expected a GitHub owner/repository")?;
    let http = client()?;
    review_at(&http, &slug, None)
}

pub fn review_cached(db: &Catalog, slug: &str) -> Result<Review> {
    if let Some(limit) = pending_quota(db, false)? {
        return Err(limit.into());
    }
    let result = review(slug);
    if let Err(error) = &result {
        save_quota(db, error)?;
    }
    result
}

fn review_at(http: &Client, slug: &str, revision: Option<String>) -> Result<Review> {
    let api = format!("https://api.github.com/repos/{slug}");
    let metadata = read_response(github_get(http, &api).send()?, INDEX_LIMIT)?;
    let mut candidate: Candidate = serde_json::from_slice(&metadata)?;
    ensure!(
        normalize_slug(&candidate.slug).as_deref() == Some(slug),
        "GitHub repository identity changed"
    );
    ensure!(
        !candidate.disabled && !candidate.private,
        "Repository is unavailable or not public"
    );
    let repository: RepoMetadata = serde_json::from_slice(&metadata)?;
    let revision = match revision {
        Some(revision) => revision,
        None => load_revision(http, &api, &repository.default_branch)?,
    };
    if candidate.license().is_some() {
        #[derive(Deserialize)]
        struct LicenseDocument {
            license: Option<License>,
        }
        let response = github_get(http, &format!("{api}/license"))
            .query(&[("ref", &revision)])
            .send()?;
        candidate.license = if response.status() == StatusCode::NOT_FOUND {
            None
        } else {
            serde_json::from_slice::<LicenseDocument>(&read_response(response, INDEX_LIMIT)?)?
                .license
        };
    }
    let tree = load_tree_at(http, &api, &revision)?;
    let mut tables = Vec::new();
    let mut skipped = 0;
    let mut seen = BTreeSet::new();
    for blob in tree.tree {
        if blob.kind != "blob" || !super::is_table(&blob.path) {
            continue;
        }
        if let Some(entry) = candidate_entry(slug, &revision, blob) {
            if seen.insert(entry.digest.clone().expect("Git blob hash")) {
                tables.push(entry);
            } else {
                skipped += 1;
            }
        } else {
            skipped += 1;
        }
        ensure!(
            tables.len() <= MAX_REVIEW,
            "Too many tables to review in one repository"
        );
    }
    tables.sort_unstable_by(|a, b| a.game.cmp(&b.game).then_with(|| a.id.cmp(&b.id)));
    Ok(Review {
        candidate,
        revision,
        tables,
        skipped,
    })
}

fn candidate_entry(slug: &str, revision: &str, blob: Blob) -> Option<Entry> {
    if !regular_table(&blob) || !is_sha(&blob.sha) {
        return None;
    }
    let title = blob.path.rsplit('/').next()?;
    let stem = title.rsplit_once('.')?.0;
    if game_key(stem).is_empty() || title.chars().any(char::is_control) {
        return None;
    }
    let page = git_url(slug, revision, &blob.path, false).ok()?;
    let game = stem.replace('_', " ");
    Some(Entry {
        provider: provider_id(slug)?,
        id: blob.path.clone(),
        game,
        title: title.to_owned(),
        kind: TABLE.into(),
        page: Some(page.into()),
        revision: Some(revision.into()),
        digest: Some(blob.sha),
        path: None,
    })
}

fn regular_table(blob: &Blob) -> bool {
    blob.kind == "blob"
        && super::is_table(&blob.path)
        && matches!(blob.mode.as_deref(), Some("100644" | "100755"))
        && blob
            .size
            .is_some_and(|size| (1..=crate::external_files::INSPECT_LIMIT).contains(&size))
}

impl Review {
    pub fn activate(&self, selected: &[ReviewedFile], db: &mut Catalog) -> Result<usize> {
        ensure!(
            !self.candidate.fork,
            "Forks require review of the original repository"
        );
        self.activate_repo(
            &ApprovedRepo {
                slug: normalize_slug(&self.candidate.slug).context("Invalid repository")?,
                license: self
                    .candidate
                    .license()
                    .context("No eligible repository license")?
                    .into(),
                files: selected.to_vec(),
            },
            db,
            false,
        )
    }

    fn activate_repo(
        &self,
        approval: &ApprovedRepo,
        db: &mut Catalog,
        refreshing: bool,
    ) -> Result<usize> {
        ensure!(
            !self.candidate.fork
                && !self.candidate.private
                && self.candidate.license() == Some(approval.license.as_str())
                && normalize_slug(&self.candidate.slug).as_deref() == Some(&approval.slug),
            "Repository identity or license changed"
        );
        ensure!(!approval.files.is_empty(), "Select reviewed tables");
        let available: BTreeMap<&str, &Entry> = self
            .tables
            .iter()
            .map(|row| (row.id.as_str(), row))
            .collect();
        let mut entries = Vec::with_capacity(approval.files.len());
        let mut digests = BTreeSet::new();
        for file in &approval.files {
            let mut entry = (*available
                .get(file.path.as_str())
                .context("A reviewed table disappeared or became a mirror")?)
            .clone();
            ensure!(
                !game_key(&file.game).is_empty(),
                "Missing title for a reviewed table"
            );
            entry.game.clone_from(&file.game);
            ensure!(
                digests.insert(entry.digest.clone()),
                "Duplicate reviewed file"
            );
            entries.push(entry);
        }
        db.replace_discovered(approval, &entries, refreshing)?;
        Ok(entries.len())
    }
}

pub struct SyncOutcome {
    pub name: String,
    pub result: Result<Option<usize>>,
}

pub fn synchronize(db: &mut Catalog, manual: bool) -> Result<Vec<SyncOutcome>> {
    let mut outcomes = Vec::new();
    let http = client()?;
    if let Some(limit) = pending_quota(db, false)? {
        return Err(limit.into());
    }
    for approval in db.approved_repos()? {
        let name = provider_id(&approval.slug).context("Invalid repository in registry")?;
        if !manual && db.recently_attempted(&name)? {
            outcomes.push(SyncOutcome {
                name,
                result: Ok(None),
            });
            continue;
        }
        let result = (|| {
            ensure!(
                normalize_slug(&approval.slug).as_deref() == Some(approval.slug.as_str()),
                "Invalid approved repository"
            );
            let api = format!("https://api.github.com/repos/{}", approval.slug);
            let revision = load_revision(&http, &api, "HEAD")?;
            if db.discovered_revision(&name)?.as_deref() == Some(revision.as_str()) {
                return Ok(None);
            }
            review_at(&http, &approval.slug, Some(revision))?
                .activate_repo(&approval, db, true)
                .map(Some)
        })();
        let detail = match &result {
            Ok(Some(count)) => count.to_string(),
            Ok(None) => "no revision change".into(),
            Err(error) => format!("{error:#}"),
        };
        db.log_sync(&name, &detail)?;
        let limited = match &result {
            Err(error) => save_quota(db, error)?,
            Ok(_) => false,
        };
        outcomes.push(SyncOutcome { name, result });
        if limited {
            break;
        }
    }
    Ok(outcomes)
}

pub fn page(entry: &Entry) -> Option<String> {
    let slug = entry.provider.strip_prefix("GitHub/")?;
    if normalize_slug(slug).as_deref() != Some(slug) || entry.kind != TABLE {
        return None;
    }
    let page: String = git_url(slug, entry.revision.as_deref()?, &entry.id, false)
        .ok()?
        .into();
    Some(page)
}

pub fn download(db: &Catalog, entry: &Entry, directory: &Path) -> Result<FileCopy> {
    ensure!(
        page(entry).is_some() && db.contains_entry(entry)?,
        "Table not in the approved catalog snapshot"
    );
    let slug = entry
        .provider
        .strip_prefix("GitHub/")
        .context("Missing registered repository")?;
    download_git_table(entry, directory, slug, true)
}

/// Store provenance for every approved source, while showing each identical table once per title.
pub fn hide_mirrors(rows: &mut Vec<Entry>) {
    let mut shown: BTreeSet<String> = rows
        .iter()
        .filter(|row| row.kind == TABLE && !row.provider.starts_with("GitHub/"))
        .filter_map(|row| row.digest.clone())
        .collect();
    rows.retain(|row| {
        row.kind != TABLE
            || !row.provider.starts_with("GitHub/")
            || row
                .digest
                .as_ref()
                .is_none_or(|digest| shown.insert(digest.clone()))
    });
}
