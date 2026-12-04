//! External offers use the existing page, typography, and buttons.

mod discovery_panel;
mod mz;

use std::{collections::BTreeMap, sync::Arc};

use blocking::unblock;
use client::catalog::{CatalogSource, Entry, Provider, SAVE_EDITOR, TABLE, TableSummary, discovery, engine_inventory, is_source_page};
use futures::{StreamExt, stream};
use gpui_kit::{
    App, Context, Div, Entity, Global, IntoElement, PathPromptOptions, Render, Role, SharedString, Window,
    component::{h_flex, v_flex},
    div,
    prelude::*,
    px, rgb,
};
use i18n::{Arg, Key};

use crate::{
    library::Library,
    ui::{
        text::{t, tf},
        theme::*,
        widgets::{button, mono},
    },
};

pub(crate) const SEARCH: Key = Key("fuce-search");
const SOURCES: Key = Key("fuce-sources");
const UPDATE: Key = Key("fuce-update");
const SOURCE_PROGRESS: Key = Key("fuce-source-progress");
const SOURCE_DONE: Key = Key("fuce-source-done");
const SOURCE_FAILED: Key = Key("fuce-source-failed");
const SOURCE_RECENT: Key = Key("fuce-source-recent");
const IMPORT: Key = Key("fuce-import");
const IMPORTED: Key = Key("fuce-imported");
const DESC: Key = Key("fuce-catalog-description");
const UNKNOWN: Key = Key("fuce-compatibility-unknown");
const OPEN: Key = Key("fuce-publisher");
const DIRECTORIES: Key = Key("fuce-external-directories");
const EXTERNAL: &[(Key, &str)] = &[
    (Key("fuce-directory-gcm"), "https://gamezonelabs.com/products/gcm/trainers"),
    (Key("fuce-directory-cheat-happens"), "https://www.cheathappens.com/trainers.asp"),
    (Key("fuce-directory-trainers-city"), "https://www.trainerscity.com/index.php?lang=en"),
    (Key("fuce-directory-wand"), "https://wand.com/games"),
    (Key("fuce-directory-plitch"), "https://www.plitch.com/en/games"),
    (Key("fuce-directory-fearless"), "https://fearlessrevolution.com/"),
    (Key("fuce-directory-oct"), "https://opencheattables.com/"),
];
const SAVE_KIND: Key = Key("fuce-save-editor-kind");
const SAVE_GUIDE: Key = Key("fuce-save-editor-guide");
const DOWNLOAD: Key = Key("fuce-download-table");
const EXPORT: Key = Key("fuce-export-table");
const EXPORTED: Key = Key("fuce-exported");
const INSPECT: Key = Key("fuce-inspect-table");
const INSPECTED: Key = Key("fuce-inspection-summary");
const BUSY: Key = Key("fuce-file-working");
const TABLE_NOTE: Key = Key("fuce-table-note");
const ENGINES: Key = Key("fuce-engines");
const DIAGNOSTICS: Key = Key("fuce-export-diagnostics");
const DIAGNOSTICS_DONE: Key = Key("fuce-diagnostics-exported");
const ENGINE_EMPTY: Key = Key("fuce-engines-empty");
const ENGINE_FOUND: Key = Key("fuce-engine-found");

struct CatalogGlobal(Arc<CatalogSource>);
impl Global for CatalogGlobal {}

pub(crate) fn register(catalog: Arc<CatalogSource>, cx: &mut App) {
    cx.set_global(CatalogGlobal(catalog));
}

pub(super) struct CatalogPanel {
    library: Entity<Library>,
    source: Arc<CatalogSource>,
    providers: BTreeMap<&'static str, Result<Option<usize>, ()>>,
    updating: bool,
    working: bool,
    message: Option<Result<Key, String>>,
    engines: Option<engine_inventory::WandInventory>,
    saves: Entity<mz::SavePanel>,
    discovery: Entity<discovery_panel::DiscoveryPanel>,
    inspection: Option<(String, TableSummary)>,
}

impl CatalogPanel {
    pub fn new(library: Entity<Library>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(&library, |_, _, cx| cx.notify()).detach();
        let source = cx.global::<CatalogGlobal>().0.clone();
        let discovery = cx.new(|cx| discovery_panel::DiscoveryPanel::new(source.clone(), library.clone(), window, cx));
        let mut panel = Self {
            library,
            source,
            providers: BTreeMap::new(),
            updating: false,
            working: false,
            message: None,
            engines: None,
            saves: cx.new(|cx| mz::SavePanel::new(window, cx)),
            discovery,
            inspection: None,
        };
        panel.refresh(false, cx);
        cx.spawn(async move |view, cx| {
            let found = unblock(engine_inventory::scan_wand).await;
            let _ = view.update(cx, |panel, cx| {
                panel.engines = Some(found);
                cx.notify();
            });
        })
        .detach();
        panel
    }

    fn refresh(&mut self, manual: bool, cx: &mut Context<Self>) {
        if self.updating {
            return;
        }
        self.updating = true;
        self.providers.clear();
        let source = self.source.clone();
        cx.spawn(async move |view, cx| {
            let mut jobs = stream::iter(Provider::ALL.iter().copied().map(|provider| {
                let source = source.clone();
                async move {
                    let result = unblock(move || source.synchronize(provider, manual)).await;
                    (provider.name(), result.map_err(|_| ()))
                }
            }))
            .buffer_unordered(5);
            while let Some((provider, result)) = jobs.next().await {
                if view
                    .update(cx, |panel, cx| {
                        panel.providers.insert(provider, result);
                        cx.notify();
                    })
                    .is_err()
                {
                    return;
                }
            }
            let _ = view.update(cx, |panel, cx| {
                panel.updating = false;
                panel.library.update(cx, |library, cx| library.refresh_catalog(cx));
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    fn import(&mut self, cx: &mut Context<Self>) {
        if self.working {
            return;
        }
        let pick = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some(t(cx, IMPORT)) });
        let source = self.source.clone();
        let game = self.library.read(cx).opened().map(|game| game.source.name.clone());
        self.job(IMPORTED, cx, async move {
            let Some(path) = pick.await??.and_then(|paths| paths.into_iter().next()) else { return Ok(false) };
            unblock(move || source.import(&path, game.as_deref())).await?;
            Ok(true)
        });
    }

    fn export_diagnostics(&mut self, cx: &mut Context<Self>) {
        if self.working {
            return;
        }
        let source = self.source.clone();
        let pick = cx.prompt_for_new_path(source.directory(), Some("FUCE-diagnostics.json"));
        self.job(DIAGNOSTICS_DONE, cx, async move {
            let Some(destination) = pick.await?? else { return Ok(false) };
            unblock(move || source.write_diagnostics(&destination)).await?;
            Ok(true)
        });
    }

    fn job(&mut self, success: Key, cx: &mut Context<Self>, task: impl Future<Output = anyhow::Result<bool>> + 'static) {
        self.working = true;
        self.message = None;
        cx.notify();
        cx.spawn(async move |view, cx| {
            let result = task.await;
            let _ = view.update(cx, |panel, cx| {
                panel.working = false;
                panel.message = match result {
                    Ok(true) => {
                        if success == IMPORTED {
                            panel.library.update(cx, |library, cx| library.refresh_catalog(cx));
                        }
                        Some(Ok(success))
                    }
                    Ok(false) => None,
                    Err(error) => Some(Err(format!("{error:#}"))),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn inspect(&mut self, table: Entry, cx: &mut Context<Self>) {
        if self.working {
            return;
        }
        self.working = true;
        self.message = None;
        self.inspection = None;
        cx.notify();
        let source = self.source.clone();
        cx.spawn(async move |view, cx| {
            let result = unblock(move || source.inspect(&table).map(|summary| (table.id, summary))).await;
            let _ = view.update(cx, |panel, cx| {
                panel.working = false;
                match result {
                    Ok(inspection) => panel.inspection = Some(inspection),
                    Err(error) => panel.message = Some(Err(format!("{error:#}"))),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn entry(&self, entry: Entry, index: usize, cx: &mut Context<Self>) -> Div {
        let save = entry.kind == SAVE_EDITOR;
        let kind = if save { t(cx, SAVE_KIND) } else { entry.kind.clone().into() };
        let label = format!("{} / {}", entry.provider, kind);
        let title = entry.title.clone();
        let inspected = self.inspection.as_ref().filter(|(id, _)| id == &entry.id).map(|(_, info)| inspection_text(info, cx));
        let mut actions = h_flex().gap(px(8.)).flex_wrap();
        let discovered = discovery::page(&entry);
        if let Some(page) = discovered.clone().or_else(|| entry.page.clone().filter(|value| is_source_page(value))) {
            let caption = if save { SAVE_GUIDE } else { OPEN };
            actions = actions.child(control(t(cx, caption), ("source-page", index)).on_click(move |_, _, cx| cx.open_url(&page)));
        }
        if entry.kind == TABLE && !self.working {
            if entry.provider == "Local" && entry.path.is_some() {
                let table = entry.clone();
                actions = actions.child(control(t(cx, INSPECT), ("inspect-table", index)).on_click(cx.listener(move |panel, _, _, cx| {
                    panel.inspect(table.clone(), cx);
                })));
                actions = actions.child(control(t(cx, EXPORT), ("export-table", index)).on_click(cx.listener(move |panel, _, _, cx| {
                    if panel.working {
                        return;
                    }
                    let source = panel.source.clone();
                    let pick = cx.prompt_for_new_path(source.directory(), Some("table.CT"));
                    let row = entry.clone();
                    panel.job(EXPORTED, cx, async move {
                        let Some(destination) = pick.await?? else { return Ok(false) };
                        unblock(move || source.export(&row, &destination)).await?;
                        Ok(true)
                    });
                })));
            } else if discovered.is_some() || Provider::by_name(&entry.provider).and_then(Provider::license).is_some() {
                actions =
                    actions.child(control(t(cx, DOWNLOAD), ("download-table", index)).on_click(cx.listener(move |panel, _, _, cx| {
                        if panel.working {
                            return;
                        }
                        let (source, row) = (panel.source.clone(), entry.clone());
                        panel.job(IMPORTED, cx, async move {
                            unblock(move || source.download(&row)).await?;
                            Ok(true)
                        });
                    })));
            }
        }
        v_flex()
            .gap(px(6.))
            .p(px(12.))
            .border_1()
            .border_color(line(0.09))
            .bg(rgb(RAISED))
            .child(mono(label, TYPE_CAPTION).text_color(rgb(DIM)))
            .child(div().text_color(rgb(TEXT)).child(title))
            .child(actions)
            .children(inspected.map(|text| mono(text, TYPE_CAPTION).text_color(rgb(DIM))))
    }
}

fn inspection_text(info: &TableSummary, cx: &App) -> SharedString {
    tf(
        cx,
        INSPECTED,
        &[
            ("entries", Arg::Str(&info.entries.to_string())),
            ("lua", Arg::Str(&info.lua_scripts.to_string())),
            ("aa", Arg::Str(&info.assembler_scripts.to_string())),
            ("files", Arg::Str(&info.embedded_files.to_string())),
        ],
    )
}

fn control(label: SharedString, id: impl Into<gpui_kit::ElementId>) -> gpui_kit::Stateful<Div> {
    button(&label).id(id).role(Role::Button).aria_label(label).tab_index(0)
}

impl Render for CatalogPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let variants = self.library.read(cx).opened().map(|game| self.source.entries(&game.source.id)).unwrap_or_default();
        let message = self.message.as_ref().map(|result| match result {
            Ok(key) => t(cx, *key),
            Err(text) => text.clone().into(),
        });
        let mut body = v_flex()
            .gap(px(8.))
            .child(mono(t(cx, SOURCES), TYPE_LABEL).text_color(rgb(TEXT)))
            .child(mono(t(cx, DESC), TYPE_CAPTION).text_color(rgb(DIM)))
            .child(
                h_flex()
                    .gap(px(8.))
                    .flex_wrap()
                    .when(!self.updating, |buttons| {
                        buttons
                            .child(control(t(cx, UPDATE), "refresh-fuce").on_click(cx.listener(|panel, _, _, cx| panel.refresh(true, cx))))
                    })
                    .when(!self.working, |buttons| {
                        buttons
                            .child(control(t(cx, IMPORT), "import-fuce").on_click(cx.listener(|panel, _, _, cx| panel.import(cx))))
                            .child(
                                control(t(cx, DIAGNOSTICS), "diagnostics-fuce")
                                    .on_click(cx.listener(|panel, _, _, cx| panel.export_diagnostics(cx))),
                            )
                    }),
            )
            .children(message.map(|value| mono(value, TYPE_BODY).text_color(rgb(TEXT_2))))
            .when(self.working, |body| body.child(mono(t(cx, BUSY), TYPE_CAPTION).text_color(rgb(DIM))));
        if !variants.is_empty() {
            body = body.child(mono(t(cx, UNKNOWN), TYPE_CAPTION).text_color(rgb(DIM)));
            if variants.iter().any(|entry| entry.kind == TABLE) {
                body = body.child(mono(t(cx, TABLE_NOTE), TYPE_CAPTION).text_color(rgb(DIM)));
            }
            for (index, entry) in variants.into_iter().enumerate() {
                body = body.child(self.entry(entry, index, cx));
            }
        }
        let mut progress = v_flex().gap(px(3.)).pt(px(6.));
        if self.updating {
            let done = self.providers.len().to_string();
            let total = Provider::ALL.len().to_string();
            progress = progress.child(
                mono(tf(cx, SOURCE_PROGRESS, &[("done", Arg::Str(&done)), ("total", Arg::Str(&total))]), TYPE_CAPTION)
                    .text_color(rgb(accent(cx))),
            );
        }
        for (source, result) in &self.providers {
            let message = match result {
                Ok(Some(count)) => tf(cx, SOURCE_DONE, &[("name", Arg::Str(source)), ("count", Arg::Str(&count.to_string()))]),
                Ok(None) => tf(cx, SOURCE_RECENT, &[("name", Arg::Str(source))]),
                Err(()) => tf(cx, SOURCE_FAILED, &[("name", Arg::Str(source))]),
            };
            progress = progress.child(mono(message, TYPE_CAPTION).text_color(rgb(DIM)));
        }
        if let Some(engines) = &self.engines {
            progress = progress.child(mono(t(cx, ENGINES), TYPE_LABEL).pt(px(8.)).text_color(rgb(TEXT)));
            if engines.versions.is_empty() {
                progress = progress.child(mono(t(cx, ENGINE_EMPTY), TYPE_CAPTION).text_color(rgb(DIM)));
            }
            for engine in &engines.versions {
                progress = progress.child(
                    mono(
                        tf(cx, ENGINE_FOUND, &[("name", Arg::Str(engine.product.label())), ("version", Arg::Str(&engine.version))]),
                        TYPE_CAPTION,
                    )
                    .text_color(rgb(DIM)),
                );
            }
        }
        let directories = h_flex().gap(px(8.)).flex_wrap().children(
            EXTERNAL
                .iter()
                .enumerate()
                .map(|(index, &(label, url))| control(t(cx, label), ("fuce-directory", index)).on_click(move |_, _, cx| cx.open_url(url))),
        );
        body.child(mono(t(cx, DIRECTORIES), TYPE_CAPTION).text_color(rgb(DIM)))
            .child(directories)
            .child(self.discovery.clone())
            .child(self.saves.clone())
            .child(progress)
    }
}
