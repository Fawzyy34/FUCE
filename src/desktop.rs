use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::PathBuf,
};

use anyhow::Result;
use fuce::{
    Catalog, Entry, Provider, SteamScan, TABLE, TRAINER, download_table, game_key, is_source_page,
    scan_steam,
};
use gpui_kit::{
    base::input::{Input, InputAccessibility, InputEvent, InputState},
    prelude::*,
    *,
};

const BACKGROUND: u32 = 0x0f0d17;
const SIDEBAR: u32 = 0x151222;
const PANEL: u32 = 0x1c182c;
const STROKE: u32 = 0x36304a;
const TEXT: u32 = 0xf3efff;
const MUTED: u32 = 0xbcb2d0;
const PAGE_SIZE: usize = 36;

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Catalog,
    Installed,
    Favorites,
    Local,
    Sources,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Filter {
    All,
    Trainers,
    Tables,
}

pub struct Library {
    directory: PathBuf,
    db: Catalog,
    rows: Vec<Entry>,
    favorites: BTreeSet<String>,
    english: bool,
    accent: u32,
}

impl Library {
    pub fn open(directory: PathBuf) -> Result<Self> {
        let db = Catalog::open(&directory.join("catalog.sqlite"))?;
        let rows = db.entries()?;
        let favorites = db.favorites()?;
        let english = db.setting("language")?.as_deref() == Some("en");
        let accent = match db.setting("accent")?.as_deref() {
            Some("orchid") => 0xe397fb,
            Some("indigo") => 0x98a5ff,
            _ => 0xbb9bff,
        };
        Ok(Self {
            directory,
            db,
            rows,
            favorites,
            english,
            accent,
        })
    }
}

pub struct Desktop {
    library: Library,
    search: Entity<InputState>,
    import_name: Entity<InputState>,
    _search_change: Subscription,
    view: View,
    filter: Filter,
    selected: Option<String>,
    pages: usize,
    runs: Vec<&'static str>,
    busy_file: bool,
    status: String,
    diagnostics: Vec<(String, String, String)>,
    steam: SteamScan,
    scanning: bool,
}

impl Desktop {
    pub fn new(library: Library, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| InputState::new(window, cx));
        let import_name = cx.new(|cx| InputState::new(window, cx));
        let _search_change = cx.subscribe(&search, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.pages = 1;
                cx.notify();
            }
        });
        let (diagnostics, status) = match library.db.diagnostics() {
            Ok(log) => (log, String::new()),
            Err(err) => (Vec::new(), err.to_string()),
        };
        let mut this = Self {
            library,
            search,
            import_name,
            _search_change,
            view: View::Catalog,
            filter: Filter::All,
            selected: None,
            pages: 1,
            runs: Vec::new(),
            busy_file: false,
            status,
            diagnostics,
            steam: SteamScan::default(),
            scanning: false,
        };
        this.detect_steam(cx);
        this.label_inputs(cx);
        this
    }

    fn t(&self, fr: &'static str, en: &'static str) -> &'static str {
        if self.library.english { en } else { fr }
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        if !self.runs.is_empty() {
            return;
        }
        for provider in Provider::ALL {
            let name = provider.name();
            self.runs.push(name);
            let path = self.library.directory.join("catalog.sqlite");
            let task = cx.background_spawn(async move {
                let result = provider.fetch().and_then(|rows| {
                    let count = rows.len();
                    Catalog::open(&path)?.replace(name, &rows)?;
                    Ok(count)
                });
                let detail = match &result {
                    Ok(count) => format!("OK · {count}"),
                    Err(err) => format!("Error · {err:#}"),
                };
                Catalog::open(&path)?.log_sync(name, &detail)?;
                result
            });
            cx.spawn(async move |view, cx| {
                let result = task.await;
                let _ = view.update(cx, |this, cx| {
                    this.runs.retain(|running| *running != name);
                    this.status = match result {
                        Ok(count) => format!(
                            "{name} · {count} {}",
                            this.t("entrées synchronisées", "entries synced")
                        ),
                        Err(err) => format!(
                            "{name} · {} · {err:#}",
                            this.t("Synchronisation échouée", "Sync failed")
                        ),
                    };
                    this.reload(cx);
                });
            })
            .detach();
        }
        cx.notify();
    }

    fn label_inputs(&self, cx: &mut Context<Self>) {
        for (input, label) in [
            (
                &self.search,
                self.t("Rechercher par nom de jeu", "Search by game name"),
            ),
            (
                &self.import_name,
                self.t("Nom du jeu pour l’import", "Game title for import"),
            ),
        ] {
            input.update(cx, |state, cx| {
                state.set_accessibility(
                    InputAccessibility::new(Some(Role::TextInput)).with_label(Some(label.into())),
                );
                cx.notify();
            });
        }
    }

    fn detect_steam(&mut self, cx: &mut Context<Self>) {
        if self.scanning {
            return;
        }
        self.scanning = true;
        let task = cx.background_spawn(async move { scan_steam() });
        cx.spawn(async move |view, cx| {
            let scan = task.await;
            let _ = view.update(cx, |this, cx| {
                this.steam = scan;
                this.scanning = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        let refresh = self.library.db.entries().and_then(|rows| {
            self.library.rows = rows;
            self.library.db.diagnostics()
        });
        match refresh {
            Ok(log) => self.diagnostics = log,
            Err(err) => self.status = format!("{err:#}"),
        }
        cx.notify();
    }

    fn attach_file(&mut self, entry: Option<Entry>, window: &Window, cx: &mut Context<Self>) {
        if self.busy_file {
            return;
        }
        self.busy_file = true;
        self.status = self
            .t("Opération en cours…", "File operation in progress…")
            .into();
        let dir = self.library.directory.clone();
        let game = self.import_name.read(cx).value().to_string();
        let task = cx.background_spawn(async move {
            let files = dir.join("files");
            let result = match entry {
                Some(entry) => {
                    let file = download_table(&entry, &files)?;
                    Catalog::open(&dir.join("catalog.sqlite"))?.record_file(
                        &file,
                        &entry.game,
                        &entry.title,
                        &entry.kind,
                        Some(&entry),
                    )?;
                    true
                }
                None => {
                    let Some(path) = rfd::FileDialog::new()
                        .add_filter("Cheat Engine / Trainer", &["ct", "exe"])
                        .pick_file()
                    else {
                        return Ok::<_, anyhow::Error>(false);
                    };
                    Catalog::open(&dir.join("catalog.sqlite"))?.import(
                        &path,
                        &files,
                        Some(&game),
                    )?;
                    true
                }
            };
            Ok(result)
        });
        cx.spawn_in(window, async move |view, cx| {
            let result = task.await;
            let _ = view.update_in(cx, |this, window, cx| {
                this.busy_file = false;
                this.status = match result {
                    Ok(true) => {
                        this.view = View::Local;
                        this.filter = Filter::All;
                        this.selected = None;
                        this.pages = 1;
                        this.search
                            .update(cx, |input, cx| input.set_value("", window, cx));
                        this.t(
                            "Fichier enregistré dans la bibliothèque",
                            "File saved to the library",
                        )
                        .into()
                    }
                    Ok(false) => String::new(),
                    Err(err) => format!(
                        "{} · {err:#}",
                        this.t("Échec de l’opération", "File operation failed")
                    ),
                };
                this.reload(cx);
            });
        })
        .detach();
        cx.notify();
    }

    fn act(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        primary: bool,
    ) -> Stateful<Div> {
        let label = label.into();
        div()
            .id(id)
            .role(Role::Button)
            .aria_label(label.clone())
            .tab_index(0)
            .occlude()
            .cursor_pointer()
            .px_3()
            .py_2()
            .rounded_md()
            .border_1()
            .border_color(rgb(if primary { self.library.accent } else { STROKE }))
            .bg(rgb(if primary { self.library.accent } else { PANEL }))
            .text_color(rgb(if primary { BACKGROUND } else { TEXT }))
            .text_sm()
            .hover(|style| style.border_color(rgb(TEXT)))
            .focus(|style| style.border_color(rgb(TEXT)))
            .child(label)
    }

    fn search_box(&self, input: &Entity<InputState>) -> Div {
        div()
            .min_h(px(38.))
            .rounded_md()
            .border_1()
            .border_color(rgb(STROKE))
            .bg(rgb(PANEL))
            .px_3()
            .py_2()
            .child(Input::new(input))
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let mut sidebar = div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w(px(172.))
            .gap_2()
            .p_4()
            .border_r_1()
            .border_color(rgb(STROKE))
            .bg(rgb(SIDEBAR));
        sidebar = sidebar.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .mb_5()
                .child(
                    div()
                        .flex()
                        .justify_center()
                        .items_center()
                        .size(px(38.))
                        .rounded_lg()
                        .bg(rgb(self.library.accent))
                        .text_color(rgb(BACKGROUND))
                        .font_weight(FontWeight::BOLD)
                        .child("F"),
                )
                .child(div().text_xl().font_weight(FontWeight::BOLD).child("FUCE")),
        );
        for (index, (view, label)) in [
            (View::Catalog, self.t("Catalogue", "Catalog")),
            (View::Installed, self.t("Jeux installés", "Installed games")),
            (View::Favorites, self.t("Favoris", "Favorites")),
            (View::Local, self.t("Bibliothèque", "Library")),
            (
                View::Sources,
                self.t("Sources et réglages", "Sources & settings"),
            ),
        ]
        .into_iter()
        .enumerate()
        {
            sidebar = sidebar.child(self.act(("nav", index), label, self.view == view).on_click(
                cx.listener(move |this, _, _, cx| {
                    this.view = view;
                    this.filter = Filter::All;
                    this.selected = None;
                    this.pages = 1;
                    cx.notify();
                }),
            ));
        }
        sidebar.child(
            div()
                .mt_auto()
                .text_xs()
                .text_color(rgb(MUTED))
                .child(self.t("Jeux solo · Windows x64", "Single player · Windows x64")),
        )
    }

    fn sources(&self, cx: &mut Context<Self>) -> Div {
        let mut panel = div().flex().flex_col().gap_4()
            .child(div().text_3xl().font_weight(FontWeight::BOLD).child(self.t("Sources et réglages", "Sources & settings")))
            .child(div().text_color(rgb(MUTED)).child(self.t(
                "Synchronisation à la demande. Le dernier catalogue valide reste disponible hors ligne.",
                "On-demand sync. The last valid catalog remains available offline."
            )))
            .child(div().flex().flex_wrap().gap_2()
                .child(self.act("sync-sources", self.t("Synchroniser les sources", "Sync sources"), true)
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))))
                .child(self.act("open-directory", self.t("Dossier de données", "Data directory"), false)
                    .on_click(cx.listener(|this, _, _, cx| cx.reveal_path(&this.library.directory))))
                .child(self.act("diagnostics", self.t("Exporter les diagnostics", "Export diagnostics"), false)
                    .on_click(cx.listener(|this, _, _, cx| {
                        let path = this.library.directory.join("diagnostics.json");
                        let result = serde_json::to_vec_pretty(&this.diagnostics).map_err(anyhow::Error::from)
                            .and_then(|data| fs::write(&path, data).map_err(Into::into));
                        match result {
                            Ok(()) => cx.reveal_path(&path),
                            Err(err) => this.status = format!("{err:#}"),
                        }
                        cx.notify();
                    }))));
        let remote = Provider::ALL.map(|provider| {
            let caption = provider.license().map_or_else(
                || {
                    self.t(
                        "Index public · pages d’origine",
                        "Public index · publisher pages",
                    )
                    .to_owned()
                },
                |license| {
                    format!(
                        "{license} · {}",
                        self.t("tables téléchargeables", "downloadable tables")
                    )
                },
            );
            (provider.name(), caption)
        });
        for (name, caption) in remote.into_iter().chain([(
            "Local",
            self.t(
                "Tables et trainers importés",
                "Imported tables and trainers",
            )
            .to_owned(),
        )]) {
            let log = self
                .diagnostics
                .iter()
                .find(|(provider, _, _)| provider == name)
                .map(|(_, time, status)| format!("{time} UTC · {status}"));
            panel = panel.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_3()
                    .bg(rgb(PANEL))
                    .rounded_md()
                    .child(div().font_weight(FontWeight::BOLD).child(name))
                    .child(div().text_color(rgb(MUTED)).child(caption))
                    .children(log.map(|line| div().text_sm().text_color(rgb(MUTED)).child(line))),
            );
        }
        panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_2()
                .child(
                    self.act("language", self.t("English", "Français"), false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let english = !this.library.english;
                            match this
                                .library
                                .db
                                .set_setting("language", if english { "en" } else { "fr" })
                            {
                                Ok(()) => {
                                    this.library.english = english;
                                    this.label_inputs(cx);
                                }
                                Err(err) => this.status = format!("{err:#}"),
                            }
                            cx.notify();
                        })),
                )
                .child(
                    self.act("accent", self.t("Changer l’accent", "Change accent"), false)
                        .on_click(cx.listener(|this, _, _, cx| {
                            let (name, color) = match this.library.accent {
                                0xbb9bff => ("orchid", 0xe397fb),
                                0xe397fb => ("indigo", 0x98a5ff),
                                _ => ("violet", 0xbb9bff),
                            };
                            match this.library.db.set_setting("accent", name) {
                                Ok(()) => this.library.accent = color,
                                Err(err) => this.status = format!("{err:#}"),
                            }
                            cx.notify();
                        })),
                ),
        )
    }

    fn games(&self, cx: &App) -> BTreeMap<String, Vec<Entry>> {
        let query = game_key(&self.search.read(cx).value());
        let mut games: BTreeMap<String, Vec<Entry>> = BTreeMap::new();
        for row in &self.library.rows {
            let key = game_key(&row.game);
            if (self.view == View::Local && row.provider != "Local")
                || (self.view == View::Favorites && !self.library.favorites.contains(&key))
                || (self.filter == Filter::Tables && row.kind != TABLE)
                || (self.filter == Filter::Trainers && row.kind != TRAINER)
                || !query.split_whitespace().all(|term| key.contains(term))
            {
                continue;
            }
            games.entry(key).or_default().push(row.clone());
        }
        games
    }

    fn local_tools(&self, cx: &mut Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_sm().text_color(rgb(MUTED)).child(self.t(
                "Nom du jeu pour le prochain import (facultatif)",
                "Game title for the next import (optional)",
            )))
            .child(
                div()
                    .flex()
                    .gap_2()
                    .items_center()
                    .child(self.search_box(&self.import_name).w(px(300.)))
                    .child(
                        self.act(
                            "import",
                            self.t("Importer un fichier", "Import a file"),
                            true,
                        )
                        .on_click(
                            cx.listener(|this, _, window, cx| this.attach_file(None, window, cx)),
                        ),
                    ),
            )
    }

    fn detail(&self, key: String, rows: &[Entry], cx: &mut Context<Self>) -> Div {
        let name = &rows[0].game;
        let favorite = self.library.favorites.contains(&key);
        let favorite_name = name.clone();
        let button_label = if favorite {
            self.t("Retirer des favoris", "Remove favorite")
        } else {
            self.t("Ajouter aux favoris", "Add favorite")
        };
        let mut detail = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        self.act("back", self.t("Retour aux jeux", "Back to games"), false)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.selected = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        self.act("favorite", button_label, favorite)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                let wanted = !this.library.favorites.contains(&key);
                                match this
                                    .library
                                    .db
                                    .favorite(&favorite_name, wanted)
                                    .and_then(|_| this.library.db.favorites())
                                {
                                    Ok(value) => this.library.favorites = value,
                                    Err(err) => this.status = format!("{err:#}"),
                                }
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .child(name.clone()),
            )
            .child(div().text_color(rgb(MUTED)).child(self.t(
                "Compatibilité inconnue · aucune recommandation automatique",
                "Compatibility unknown · no automatic recommendation",
            )));
        for (i, entry) in rows.iter().enumerate() {
            let mut actions = div().flex().gap_2().flex_wrap();
            if let Some(page) = entry.page.clone().filter(|page| is_source_page(page)) {
                actions = actions.child(
                    self.act(
                        ("source-page", i),
                        self.t("Page source", "Source page"),
                        false,
                    )
                    .on_click(move |_, _, cx| cx.open_url(&page)),
                );
            }
            if Provider::by_name(&entry.provider)
                .and_then(Provider::license)
                .is_some()
            {
                let entry = entry.clone();
                actions = actions.child(
                    self.act(
                        ("download", i),
                        self.t("Télécharger la table", "Download table"),
                        true,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.attach_file(Some(entry.clone()), window, cx)
                    })),
                );
            }
            if let Some(path) = entry.path.as_ref().filter(|path| is_managed_filename(path)) {
                let path = self.library.directory.join("files").join(path);
                actions = actions.child(
                    self.act(
                        ("reveal", i),
                        self.t("Afficher le fichier", "Show file"),
                        false,
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if path.is_file() {
                            cx.reveal_path(&path);
                        } else {
                            this.status = this
                                .t("Fichier local introuvable", "Local file not found")
                                .into();
                            cx.notify();
                        }
                    })),
                );
            }
            let archive_note = (entry.provider == "Local").then(|| {
                if entry.kind == TRAINER {
                    self.t(
                        "Copie archivée au format .exe.fuce",
                        "Copy archived as .exe.fuce",
                    )
                } else {
                    self.t(
                        "Une table peut contenir des scripts.",
                        "A table can contain scripts.",
                    )
                }
            });
            detail = detail.child(
                div()
                    .flex()
                    .flex_col()
                    .p_4()
                    .gap_2()
                    .bg(rgb(PANEL))
                    .rounded_lg()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(self.library.accent))
                            .child(format!("{} · {}", entry.provider, entry.kind)),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::BOLD)
                            .child(entry.title.clone()),
                    )
                    .children(
                        archive_note.map(|note| div().text_sm().text_color(rgb(MUTED)).child(note)),
                    )
                    .child(actions),
            );
        }
        detail
    }

    fn installed(&self, cx: &mut Context<Self>) -> Div {
        let mut content = div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .text_3xl()
                    .font_weight(FontWeight::BOLD)
                    .child(self.t("Jeux installés", "Installed games")),
            )
            .child(
                self.act(
                    "scan-steam",
                    if self.scanning {
                        self.t("Analyse Steam…", "Scanning Steam…")
                    } else {
                        self.t("Actualiser Steam", "Refresh Steam")
                    },
                    true,
                )
                .on_click(cx.listener(|this, _, _, cx| this.detect_steam(cx))),
            );
        for game in &self.steam.games {
            let key = game_key(&game.name);
            let known = self
                .library
                .rows
                .iter()
                .any(|row| game_key(&row.game) == key);
            let build = game.build.map_or_else(
                || self.t("Version inconnue", "Unknown build").into(),
                |id| format!("Build {id}"),
            );
            let path = game.directory.clone();
            let path_label = self.t("Dossier du jeu", "Game directory");
            let details_label = self.t("Voir les références", "View listings");
            let mut actions = div().flex().gap_2().flex_wrap().child(
                self.act(("game-folder", game.app_id as usize), path_label, false)
                    .on_click(move |_, _, cx| cx.reveal_path(&path)),
            );
            if known {
                actions = actions.child(
                    self.act(
                        ("installed-references", game.app_id as usize),
                        details_label,
                        false,
                    )
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.search
                            .update(cx, |input, cx| input.set_value("", window, cx));
                        this.view = View::Catalog;
                        this.filter = Filter::All;
                        this.selected = Some(key.clone());
                        cx.notify();
                    })),
                );
            }
            content = content.child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .bg(rgb(PANEL))
                    .rounded_lg()
                    .child(div().font_weight(FontWeight::BOLD).child(game.name.clone()))
                    .child(
                        div()
                            .text_color(rgb(MUTED))
                            .child(format!("Steam · AppID {} · {build}", game.app_id)),
                    )
                    .child(actions),
            );
        }
        for issue in &self.steam.issues {
            content = content.child(div().text_sm().text_color(rgb(MUTED)).child(issue.clone()));
        }
        content.when(!self.scanning && self.steam.games.is_empty(), |content| {
            content.child(self.t("Aucun jeu Steam détecté.", "No Steam games detected."))
        })
    }

    fn catalog(&self, cx: &mut Context<Self>) -> Div {
        let games = self.games(cx);
        if let Some(key) = &self.selected
            && let Some(rows) = games.get(key)
        {
            return self.detail(key.clone(), rows, cx);
        }
        let heading = match self.view {
            View::Favorites => self.t("Favoris", "Favorites"),
            View::Local => self.t("Bibliothèque locale", "Local library"),
            _ => self.t("Catalogue de jeux", "Game catalog"),
        };
        let mut content = div()
            .flex()
            .flex_col()
            .gap_4()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .p_5()
                    .rounded_lg()
                    .bg(rgb(PANEL))
                    .border_1()
                    .border_color(rgb(STROKE))
                    .child(
                        div()
                            .text_3xl()
                            .font_weight(FontWeight::BOLD)
                            .child(heading),
                    )
                    .child(div().text_color(rgb(MUTED)).child(format!(
                        "{} {} · {} {}",
                        games.len(),
                        self.t("jeux", "games"),
                        games.values().map(Vec::len).sum::<usize>(),
                        self.t("références", "listings")
                    ))),
            )
            .when(self.view == View::Local, |content| {
                content.child(self.local_tools(cx))
            })
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .text_color(rgb(MUTED))
                            .child(self.t("Rechercher par nom de jeu", "Search by game name")),
                    )
                    .child(self.search_box(&self.search)),
            );
        let mut filters = div().flex().flex_wrap().gap_2();
        for (i, (filter, label)) in [
            (Filter::All, self.t("Tous", "All")),
            (Filter::Trainers, "Trainers"),
            (Filter::Tables, "Tables"),
        ]
        .into_iter()
        .enumerate()
        {
            filters = filters.child(
                self.act(("filter", i), label, filter == self.filter)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.filter = filter;
                        this.pages = 1;
                        cx.notify();
                    })),
            );
        }
        if self.view == View::Catalog {
            filters = filters.child(
                self.act("sync-catalog", self.t("Synchroniser", "Sync"), true)
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
            );
        }
        content = content.child(filters);
        let cards = div().flex().flex_wrap().gap_3().children(
            games
                .iter()
                .take(self.pages * PAGE_SIZE)
                .enumerate()
                .map(|(i, (key, rows))| {
                    let key = key.clone();
                    let providers = rows
                        .iter()
                        .map(|row| row.provider.as_str())
                        .collect::<BTreeSet<_>>()
                        .into_iter()
                        .collect::<Vec<_>>()
                        .join(" · ");
                    let name = rows[0].game.clone();
                    div()
                        .id(("game", i))
                        .role(Role::Button)
                        .aria_label(name.clone())
                        .tab_index(0)
                        .occlude()
                        .w(px(234.))
                        .min_h(px(104.))
                        .flex()
                        .flex_col()
                        .justify_between()
                        .gap_2()
                        .p_3()
                        .rounded_lg()
                        .cursor_pointer()
                        .bg(rgb(PANEL))
                        .border_1()
                        .border_color(rgb(STROKE))
                        .hover(|style| style.border_color(rgb(self.library.accent)))
                        .focus(|style| style.border_color(rgb(self.library.accent)))
                        .child(
                            div()
                                .text_color(rgb(self.library.accent))
                                .text_xs()
                                .child(providers),
                        )
                        .child(div().font_weight(FontWeight::BOLD).child(name))
                        .child(div().text_xs().text_color(rgb(MUTED)).child(format!(
                            "{} {}",
                            rows.len(),
                            self.t("réf.", "listings")
                        )))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.selected = Some(key.clone());
                            cx.notify();
                        }))
                }),
        );
        content
            .child(cards)
            .when(games.is_empty(), |content| {
                content.child(
                    div()
                        .text_color(rgb(MUTED))
                        .child(self.t("Aucun jeu à afficher.", "No games to show.")),
                )
            })
            .when(games.len() > self.pages * PAGE_SIZE, |content| {
                content.child(
                    self.act(
                        "more",
                        self.t("Afficher plus de jeux", "Show more games"),
                        false,
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.pages += 1;
                        cx.notify();
                    })),
                )
            })
    }
}

fn is_managed_filename(path: &str) -> bool {
    path.split_once('.').is_some_and(|(digest, extension)| {
        matches!(extension, "ct" | "exe.fuce")
            && digest.len() == 64
            && digest.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

impl Render for Desktop {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let content = match self.view {
            View::Sources => self.sources(cx),
            View::Installed => self.installed(cx),
            _ => self.catalog(cx),
        };
        let status = if self.runs.is_empty() {
            self.status.clone()
        } else {
            format!(
                "{} · {}",
                self.t("Synchronisation", "Syncing"),
                self.runs.join(", ")
            )
        };
        div()
            .size_full()
            .flex()
            .bg(rgb(BACKGROUND))
            .text_color(rgb(TEXT))
            .child(self.sidebar(cx))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .id((
                                "content",
                                self.view as usize * 2 + usize::from(self.selected.is_some()),
                            ))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .p_5()
                            .child(content),
                    )
                    .when(!status.is_empty(), |layout| {
                        layout.child(
                            div()
                                .px_5()
                                .py_2()
                                .border_t_1()
                                .border_color(rgb(STROKE))
                                .text_sm()
                                .text_color(rgb(MUTED))
                                .child(status),
                        )
                    }),
            )
    }
}
