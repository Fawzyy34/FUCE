use std::{collections::BTreeMap, io::Read, path::Path, time::Duration};

use anyhow::{Context, Result, ensure};
use reqwest::blocking::Client;
use scraper::{Html, Selector};
use serde::Deserialize;
use url::Url;

use crate::{Entry, FileCopy, TABLE, TRAINER, copy_file, game_key};

pub mod discovery;
mod fling_archive;
mod save_editor;

const FLING: &str = "https://flingtrainer.com/all-trainers/";
const FAST_CESTO: &str = "https://github.com/liyan1775/fast-cesto/releases/tag/v0.2.0-alpha.1";
const INDEX_LIMIT: u64 = 8 * 1024 * 1024;
const TABLE_LIMIT: u64 = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Provider {
    Fling,
    FlingArchive,
    Mydev,
    Minnowo,
    Pillars,
    Sekiro,
    Jisopo,
    Mrowrpurr,
    SuiMachine,
    SeryogaSk,
    InsideFreeCam,
    Heysyn,
    ItsAllAboutTheCode,
    Zoomdbz,
    Med0x,
    Ike9000e,
    Xv,
    PedroVril,
    SaveEditor,
    PcMods,
}

struct Repo {
    slug: &'static str,
    license: &'static str,
}

impl Provider {
    pub const ALL: [Self; 20] = [
        Self::Fling,
        Self::FlingArchive,
        Self::Mydev,
        Self::Minnowo,
        Self::Pillars,
        Self::Sekiro,
        Self::Jisopo,
        Self::Mrowrpurr,
        Self::SuiMachine,
        Self::SeryogaSk,
        Self::InsideFreeCam,
        Self::Heysyn,
        Self::ItsAllAboutTheCode,
        Self::Zoomdbz,
        Self::Med0x,
        Self::Ike9000e,
        Self::Xv,
        Self::PedroVril,
        Self::SaveEditor,
        Self::PcMods,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Fling => "FLiNG",
            Self::FlingArchive => "FLiNG Archive",
            Self::Mydev => "Mydev",
            Self::Minnowo => "Minnowo",
            Self::Pillars => "DavidKendig",
            Self::Sekiro => "Ninsec",
            Self::Jisopo => "Jisopo",
            Self::Mrowrpurr => "mrowrpurr",
            Self::SuiMachine => "SuiMachine",
            Self::SeryogaSk => "SeryogaSK",
            Self::InsideFreeCam => "INSIDE FreeCam",
            Self::Heysyn => "Heysyn",
            Self::ItsAllAboutTheCode => "ItsAllAboutTheCode",
            Self::Zoomdbz => "zoomdbz",
            Self::Med0x => "Med0x",
            Self::Ike9000e => "ike9000e",
            Self::Xv => "xv",
            Self::PedroVril => "pedroVril",
            Self::SaveEditor => "Universal Save Editor",
            Self::PcMods => "PC Mods",
        }
    }

    pub fn by_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|provider| provider.name() == name)
    }

    pub fn license(self) -> Option<&'static str> {
        match self {
            Self::SaveEditor => Some("GPL-3.0"),
            _ => self.repo().map(|repo| repo.license),
        }
    }

    fn repo(self) -> Option<Repo> {
        let (slug, license) = match self {
            Self::Fling | Self::FlingArchive | Self::SaveEditor | Self::PcMods => return None,
            Self::Mydev => ("bbfox0703/Mydev-Cheat-Engine-Tables", "GPL-3.0"),
            Self::Minnowo => ("Minnowo/cheat-engine-tables", "GPL-3.0"),
            Self::Pillars => ("DavidKendig/Cheat-Engine-Tables", "MIT"),
            Self::Sekiro => ("Ninsec/sekiro-shadows-die-modify", "MIT"),
            Self::Jisopo => ("jisopo/CheatEngineTables", "GPL-2.0"),
            Self::Mrowrpurr => ("mrowrpurr/MyCheatEngineTables", "0BSD"),
            Self::SuiMachine => ("SuiMachine/CheatEngine-Scripts", "WTFPL"),
            Self::SeryogaSk => ("SeryogaSSK/Cheat-Enable-Table-by-SeryogaSK", "GPL-3.0"),
            Self::InsideFreeCam => ("sashaok123/playdead-INSIDE-FreeCam", "Unlicense"),
            Self::Heysyn => ("sheysyn/NFS_UGs_and_MW_clutch_trainer", "MIT"),
            Self::ItsAllAboutTheCode => ("ItsAllAboutTheCode/cheat-engine-tables", "GPL-3.0"),
            Self::Zoomdbz => (
                "zoomdbz/Cyberpunk-2077-Cheat-Engine-Cheat-tables",
                "GPL-3.0",
            ),
            Self::Med0x => ("Med0x/CheatEngineProjects", "GPL-3.0"),
            Self::Ike9000e => ("ike9000e/Ninja-Gaiden-2-Cheat-List-Collection", "GPL-3.0"),
            Self::Xv => ("xv/my-cheat-engine-tables", "Unlicense"),
            Self::PedroVril => ("pedroVril/Cheat-Engine-tables-and-scripts", "MIT"),
        };
        Some(Repo { slug, license })
    }

    fn game_for_path(self, path: &str) -> Option<&str> {
        let game = match self {
            Self::Fling => return None,
            Self::FlingArchive => return None,
            Self::Mydev => match path.split_once('/')?.0 {
                folder if folder.starts_with('.') || folder.starts_with("ZZ_") => return None,
                "Atelier Ayesha DX"
                | "Atelier Escha and Logy DX"
                | "Atelier Meruru DX"
                | "Atelier Rorona DX (non-English)"
                | "Atelier Ryza 2"
                | "Atelier Ryza 3"
                | "Atelier Ryza Ever Darkness & the Secret Hideout DX"
                | "Atelier Ryza"
                | "Atelier Shallie DX"
                | "Atelier Sophie 2"
                | "Atelier Sophie DX"
                | "Atelier Totori DX"
                | "Sword Art Online Alicization Lycoris" => return None,
                "CoreKeeper" => "Core Keeper",
                "DRAGONQUEST QUEST XI S" => "Dragon Quest XI S",
                "Dragon Dogma 2" => "Dragon's Dogma 2",
                "Europa Universals IV" => "Europa Universalis IV",
                "tar Trek Voyager - Across the Unknown" => {
                    "Star Trek: Voyager - Across the Unknown"
                }
                "空之軌跡 the 1st" => "Trails in the Sky 1st Chapter",
                folder => folder,
            },
            Self::Minnowo => match path {
                "tables/AppleWorm2.CT" => "Apple Worm 2",
                "tables/Fate/Fate.CT" => "Fate",
                "tables/PlantsvsZombies.CT" => "Plants vs. Zombies",
                _ => return None,
            },
            Self::Pillars if path == "PillarsOfEternity.ct" => "Pillars of Eternity",
            Self::Sekiro if path == "sekiro.CT" => "Sekiro: Shadows Die Twice",
            Self::Jisopo => match path.split_once('/')?.0 {
                "AgonyUnrated" => "Agony UNRATED",
                "Anno2070" => "Anno 2070",
                "ArcSavior" => "Arc Savior",
                "CliffEmpire" => "Cliff Empire",
                "DeliverUsTheMoon" if path.ends_with("-GOG.CT") => "Deliver Us The Moon",
                "EuroCops" => "Euro Cops",
                "Fear2" => "F.E.A.R. 2: Project Origin",
                "FeudalAlloy" => "Feudal Alloy",
                "FromDust" => "From Dust",
                "GenesisAlphaOne" => "Genesis Alpha One",
                "Hellsign" => "HellSign",
                "IAmAlive" => "I Am Alive",
                "KingsofLornTheFallofEbris" => "Kings of Lorn: The Fall of Ebris",
                "MadballsInBaboInvasion" => "Madballs in Babo: Invasion",
                "MutantFootballLeague" => "Mutant Football League",
                "MutantYearZeroRoadtoEden" => "Mutant Year Zero: Road to Eden",
                "ProjectRIP" => "Project RIP",
                "Sheltered" => "Sheltered",
                "SolSurvivor" => "Sol Survivor",
                "StrandedDeep" => "Stranded Deep",
                "StrengthoftheSwordULTIMATE" => "Strength of the Sword ULTIMATE",
                "SupremeCommanderForgedAlliance" => "Supreme Commander: Forged Alliance",
                "TheDarkOccul" => "The Dark Occult",
                "TheWalkingDeadSeason1" => "The Walking Dead",
                "TheWalkingDeadSeason2" => "The Walking Dead: Season Two",
                "TheWalkingDeadSeason3_TheNewFrontier" => "The Walking Dead: A New Frontier",
                "Visage" => "Visage",
                "fiveNigthsAtFreddys" => "Five Nights at Freddy's",
                "kingKong" => "Peter Jackson's King Kong",
                "knockknock" => "Knock-Knock",
                "timeshift" => "TimeShift",
                _ => return None,
            },
            Self::Mrowrpurr => match path {
                "Cheat Tables/Beyond Divinity.CT" => "Beyond Divinity",
                "Cheat Tables/DIABLO.CT" => "Diablo",
                "Cheat Tables/Divinity.CT" => "Divine Divinity",
                "Cheat Tables/Morrowind.CT" => "The Elder Scrolls III: Morrowind",
                "Cheat Tables/Oblivion.CT" => "The Elder Scrolls IV: Oblivion",
                "Cheat Tables/QFG1.CT" => "Quest for Glory I",
                "Cheat Tables/SkyrimSE.CT" => "The Elder Scrolls V: Skyrim Special Edition",
                "Cheat Tables/Vampire.CT" => "Vampire: The Masquerade - Bloodlines",
                "Cheat Tables/bg3_dx11.CT" => "Baldur's Gate 3",
                "Cheat Tables/fallout2HR.CT" => "Fallout 2",
                "Cheat Tables/falloutwHR.CT" => "Fallout",
                "Cheat Tables/nwmain.CT" => "Neverwinter Nights",
                _ => return None,
            },
            Self::SuiMachine => match path {
                "007 Legends Renderer Resolution/Bond2012PC.CT" => "007 Legends",
                "Aquanox2_FOV/AN2.CT" => "AquaNox 2: Revelation",
                "Aquanox_widescreen/Aqua.ct" => "AquaNox",
                "Cabela's Dangerous Hunt - FOV/dh_2013.CT" => "Cabela's Dangerous Hunts 2013",
                "Condemned_Criminal_Origins/Condemned.CT" => "Condemned: Criminal Origins",
                "DXHR_Position/dxhr.CT" => "Deus Ex: Human Revolution",
                _ => return None,
            },
            Self::SeryogaSk => match path {
                "Death Delivery CT/DeathDelivery.CT" => "Death Delivery",
                "Moon Sweepers CT/MoonSweepers.CT" => "Moon Sweepers",
                "Neon Abyss 2 CT/NeonAbyss2.CT" => "Neon Abyss 2",
                "Tidy Up The Royal Armory CT/TidyUpTheRoyalArmory.CT" => "Tidy Up the Royal Armory",
                "Toys Co. CT/ToysCo.CT" => "Toys Co.",
                _ => return None,
            },
            Self::InsideFreeCam if path == "INSIDE_Gamepad_FreeCam.CT" => "INSIDE",
            Self::Heysyn => match path {
                "NFSMWClutchByHeysyn.CT" => "Need for Speed: Most Wanted (2005)",
                "NFSUG2ClutchByHeysyn.CT" => "Need for Speed: Underground 2",
                "NFSUGClutchByHeysyn.CT" => "Need for Speed: Underground",
                _ => return None,
            },
            Self::ItsAllAboutTheCode => match path.strip_prefix("cheat_tables/utawarerumono/")? {
                "mask_of_truth/cheat_tables_autorun/Utawarerumono Mask of Truth - Drop Rate.CT" => {
                    "Utawarerumono: Mask of Truth"
                }
                "monochrome_mobius/cheat_tables_autorun/MonochromeMobius Item Drop [build_22673482] (Default Active).CT"
                | "monochrome_mobius/cheat_tables_autorun/MonochromeMobius Item Drop [build_24644334] (Default Active).CT" => {
                    "Monochrome Mobius: Rights and Wrongs Forgotten"
                }
                "past_and_present_rediscovered/cheat_tables_autorun/Utawarerumono Past and Present Rediscovered Item Drop build_23801083.CT" => {
                    "Utawarerumono: Past and Present Rediscovered"
                }
                _ => return None,
            },
            Self::Zoomdbz if path == "Cyberpunk 2077.CT" => "Cyberpunk 2077",
            Self::Med0x => match path {
                "Plants vs. Zombies (4 Features).CT" => "Plants vs. Zombies",
                "Splash Carnival (3 Features).CT" => "Splash Carnival",
                _ => return None,
            },
            Self::Ike9000e
                if matches!(
                    path,
                    "cheat_tables_1/Free_Cam_On_UT_and_OT_02.ct"
                        | "cheat_tables_1/Health_and_Translation_NG2_08.ct"
                ) =>
            {
                "Ninja Gaiden II (Xbox 360 / Xenia)"
            }
            Self::Xv => match path {
                "tables/Aegis Defenders.CT" => "Aegis Defenders",
                "tables/Escape From Tethys.CT" => "Escape From Tethys",
                "tables/Retrowave.CT" => "Retrowave",
                _ => return None,
            },
            Self::PedroVril if path == "Star-Wars-Jedi-Knight-Jedi-Academy/singler-player.CT" => {
                "Star Wars Jedi Knight: Jedi Academy"
            }
            _ => return None,
        };
        Some(game)
    }

    pub fn fetch(self) -> Result<Vec<Entry>> {
        if self == Self::PcMods {
            return Ok(vec![Entry {
                provider: self.name().into(),
                id: "fast-cesto".into(),
                game: "Sol Cesto".into(),
                title: "Fast Cesto · Epic Windows 1.01.4b · Alpha".into(),
                kind: "MOD".into(),
                page: Some(FAST_CESTO.into()),
                revision: Some("v0.2.0-alpha.1".into()),
                digest: None,
                path: None,
            }]);
        }
        let client = client()?;
        match self {
            Self::FlingArchive => fling_archive::fetch(&client),
            Self::SaveEditor => save_editor::fetch(&client),
            Self::Fling => {
                let entries = parse_fling(&String::from_utf8(get(&client, FLING)?)?)?;
                ensure!(entries.len() >= 100, "FLiNG listing appears incomplete");
                Ok(entries)
            }
            _ => {
                let repo = self.repo().context("Missing table repository")?;
                fetch_repo(&client, self, &repo)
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
    let response = if url.starts_with("https://api.github.com/") {
        discovery::github_get(client, url).send()?
    } else {
        client.get(url).send()?
    };
    read_response(response, limit)
}

fn read_response(response: reqwest::blocking::Response, limit: u64) -> Result<Vec<u8>> {
    if let Some(limit) = discovery::github_limit(&response) {
        return Err(limit.into());
    }
    let response = response.error_for_status()?;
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
    mode: Option<String>,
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
    let (revision, tree) = load_tree(client, &api, &current.default_branch)?;
    let mut entries = Vec::new();
    for blob in tree.tree {
        if blob.kind != "blob"
            || !is_table(&blob.path)
            || !blob
                .size
                .is_some_and(|size| (1..=TABLE_LIMIT).contains(&size))
        {
            continue;
        }
        let Some(game) = provider.game_for_path(&blob.path) else {
            continue;
        };
        ensure!(is_sha(&blob.sha), "Invalid Git blob hash");
        let title = blob.path.rsplit('/').next().expect("nonempty table path");
        entries.push(Entry {
            provider: provider.name().into(),
            id: blob.path.clone(),
            game: game.to_owned(),
            title: title.to_owned(),
            kind: TABLE.into(),
            page: Some(git_url(repo.slug, &revision, &blob.path, false)?.into()),
            revision: Some(revision.clone()),
            digest: Some(blob.sha),
            path: None,
        });
    }
    ensure!(!entries.is_empty(), "No supported tables found");
    Ok(entries)
}

fn load_tree(client: &Client, api: &str, branch: &str) -> Result<(String, Tree)> {
    let revision = load_revision(client, api, branch)?;
    let tree = load_tree_at(client, api, &revision)?;
    Ok((revision, tree))
}

fn load_revision(client: &Client, api: &str, branch: &str) -> Result<String> {
    let mut branch_url = Url::parse(&format!("{api}/commits/"))?;
    branch_url
        .path_segments_mut()
        .expect("HTTPS base")
        .pop_if_empty()
        .push(branch);
    let commit: Commit = serde_json::from_slice(&get(client, branch_url.as_str())?)?;
    ensure!(is_sha(&commit.sha), "Invalid Git revision");
    Ok(commit.sha)
}

fn load_tree_at(client: &Client, api: &str, revision: &str) -> Result<Tree> {
    let tree: Tree = serde_json::from_slice(&get(
        client,
        &format!("{api}/git/trees/{revision}?recursive=1"),
    )?)?;
    ensure!(!tree.truncated, "GitHub returned an incomplete tree");
    Ok(tree)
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
    let provider = Provider::by_name(&entry.provider).context("Unsupported source")?;
    let repo = provider.repo().context("Unsupported source")?;
    ensure!(
        provider.game_for_path(&entry.id).is_some(),
        "Table is outside the source scope"
    );
    download_git_table(entry, directory, repo.slug, false)
}

fn download_git_table(
    entry: &Entry,
    directory: &Path,
    slug: &str,
    verify_xml: bool,
) -> Result<FileCopy> {
    let sha = entry.revision.as_deref().context("Missing Git revision")?;
    let raw = git_url(slug, sha, &entry.id, true)?;
    let limit = if verify_xml {
        crate::external_files::INSPECT_LIMIT
    } else {
        TABLE_LIMIT
    };
    let data = get_bounded(&client()?, raw.as_str(), limit)?;
    let mut git = sha1_smol::Sha1::new();
    git.update(format!("blob {}\0", data.len()).as_bytes());
    git.update(&data);
    ensure!(
        entry.digest.as_deref() == Some(git.digest().to_string().as_str()),
        "Git blob integrity check failed"
    );
    if verify_xml {
        crate::external_files::summarize_table(&data)?;
    }
    copy_file(data.as_slice(), directory, TABLE)
}

pub fn is_source_page(page: &str) -> bool {
    if page == FAST_CESTO {
        return true;
    }
    Url::parse(page).is_ok_and(|url| {
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && match url.host_str() {
                Some("flingtrainer.com") => url.path().starts_with("/trainer/"),
                Some("archive.flingtrainer.com") => fling_archive::is_index(&url),
                Some("universalsaveeditor.com") => save_editor::is_guide(&url),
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
    fn independent_table_sources_keep_their_license_and_pinned_page() {
        let sha = "e8710dbe97a22059ff737e59b06fccab154ccece";
        let wanted = [
            ("Jisopo", "GPL-2.0", "jisopo/CheatEngineTables"),
            ("mrowrpurr", "0BSD", "mrowrpurr/MyCheatEngineTables"),
            ("SuiMachine", "WTFPL", "SuiMachine/CheatEngine-Scripts"),
            (
                "SeryogaSK",
                "GPL-3.0",
                "SeryogaSSK/Cheat-Enable-Table-by-SeryogaSK",
            ),
            (
                "INSIDE FreeCam",
                "Unlicense",
                "sashaok123/playdead-INSIDE-FreeCam",
            ),
            ("xv", "Unlicense", "xv/my-cheat-engine-tables"),
            (
                "pedroVril",
                "MIT",
                "pedroVril/Cheat-Engine-tables-and-scripts",
            ),
        ];
        for (name, license, slug) in wanted {
            let provider = Provider::by_name(name).expect(name);
            assert_eq!(provider.license(), Some(license));
            let page = git_url(slug, sha, "Table.CT", false).unwrap();
            assert!(is_source_page(page.as_str()));
        }
    }

    #[test]
    fn source_paths_use_reviewed_games_and_exclude_other_artifacts() {
        assert_eq!(
            Provider::Jisopo.game_for_path("GenesisAlphaOne/Genesis-Win64-Shipping.CT"),
            Some("Genesis Alpha One")
        );
        assert_eq!(
            Provider::Mydev.game_for_path("Trails in the Sky 1st Chapter/sora_1st.CT"),
            Provider::Mydev.game_for_path("空之軌跡 the 1st/sora_1st.CT")
        );
        for (provider, path) in [
            (Provider::Mydev, "ZZ_Tools/TestData/example.CT"),
            (Provider::Mydev, "Atelier Ayesha DX/Atelier_Ayesha.CT"),
            (Provider::Jisopo, "KillingFloor2/KFGame1075.CT"),
            (Provider::Mrowrpurr, "Cheat Tables/Experimenting.CT"),
            (
                Provider::ItsAllAboutTheCode,
                "cheat_tables/tales_of/vesperia/validation.CT",
            ),
        ] {
            assert_eq!(provider.game_for_path(path), None);
        }
    }

    #[test]
    fn authored_sources_use_only_reviewed_table_paths() {
        let xv = Provider::by_name("xv").unwrap();
        for game in ["Aegis Defenders", "Escape From Tethys", "Retrowave"] {
            assert_eq!(xv.game_for_path(&format!("tables/{game}.CT")), Some(game));
        }
        assert_eq!(xv.game_for_path("tables/Another Game.CT"), None);

        let pedro = Provider::by_name("pedroVril").unwrap();
        assert_eq!(
            pedro.game_for_path("Star-Wars-Jedi-Knight-Jedi-Academy/singler-player.CT"),
            Some("Star Wars Jedi Knight: Jedi Academy")
        );
        assert_eq!(
            pedro.game_for_path("Cheat-engine-tutorial-game/cheat-engine-tutorial-game.CT"),
            None
        );
        assert_eq!(
            pedro.game_for_path("Star-Wars-Jedi-Knight-Jedi-Academy/multiplayer.CT"),
            None
        );
    }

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
