use std::{collections::BTreeMap, sync::Arc, time::Duration};

use blocking::unblock;
use client::catalog::{
    CatalogSource,
    discovery::{self, ApprovedRepo, Candidate, Review, ReviewedFile},
};
use gpui_kit::{
    Context, Div, Entity, IntoElement, Render, Subscription, Window,
    component::{
        h_flex,
        input::{InputEvent, InputState},
        v_flex,
    },
    prelude::*,
    px, rgb,
};
use i18n::{Arg, Key};

use super::control;
use crate::{
    library::Library,
    ui::{
        text::{t, tf},
        theme::*,
        widgets::{filter, input, mono},
    },
};

const PAGE_SIZE: usize = 15;
const TITLE: Key = Key("fuce-discovery");
const FIND: Key = Key("fuce-discovery-find");
const FILTER: Key = Key("fuce-discovery-filter");
const OPEN: Key = Key("fuce-discovery-open");
const CHECK: Key = Key("fuce-discovery-check");
const SUMMARY: Key = Key("fuce-discovery-summary");
const ACTIVE: Key = Key("fuce-discovery-active");
const REPOSITORY: Key = Key("fuce-discovery-repository");
const FOUND_TABLES: Key = Key("fuce-discovery-table-count");
const NO_LICENSE: Key = Key("fuce-discovery-no-license");
const REVIEW: Key = Key("fuce-discovery-review");
const REVIEW_HINT: Key = Key("fuce-discovery-review-hint");
const APPROVE: Key = Key("fuce-discovery-approve");
const SELECT_ALL: Key = Key("fuce-discovery-select-all");
const CLEAR: Key = Key("fuce-discovery-clear");
const QUARANTINE: Key = Key("fuce-discovery-quarantine");
const PREVIOUS: Key = Key("fuce-discovery-previous");
const NEXT: Key = Key("fuce-discovery-next");
const BACK: Key = Key("fuce-discovery-back");
const EXCLUDE: Key = Key("fuce-discovery-exclude");
const CONFIRM: Key = Key("fuce-discovery-confirm");
const BUSY: Key = Key("fuce-file-working");
const PARTIAL: Key = Key("fuce-discovery-partial");
const ADD: Key = Key("fuce-discovery-add");
const REMOVE: Key = Key("fuce-discovery-remove");

pub(super) struct DiscoveryPanel {
    source: Arc<CatalogSource>,
    library: Entity<Library>,
    query: Entity<InputState>,
    _query_events: Subscription,
    candidates: Vec<Candidate>,
    approved: Vec<ApprovedRepo>,
    review: Option<Review>,
    selected: BTreeMap<String, String>,
    confirm: Option<String>,
    page: usize,
    tables_page: usize,
    open: bool,
    busy: bool,
    problems: Vec<String>,
}

impl DiscoveryPanel {
    pub fn new(source: Arc<CatalogSource>, library: Entity<Library>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (query, labels) = input(FILTER, window, cx);
        let events = cx.subscribe(&query, |panel: &mut Self, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                panel.page = 0;
                cx.notify();
            }
        });
        let mut panel = Self {
            source,
            library,
            query,
            _query_events: Subscription::join(labels, events),
            candidates: Vec::new(),
            approved: Vec::new(),
            review: None,
            selected: BTreeMap::new(),
            confirm: None,
            page: 0,
            tables_page: 0,
            open: false,
            busy: false,
            problems: Vec::new(),
        };
        panel.refresh(false, cx);
        cx.spawn(async move |view, cx| {
            loop {
                cx.background_executor().timer(Duration::from_secs(3600)).await;
                if view.update(cx, |panel, cx| panel.refresh(false, cx)).is_err() {
                    break;
                }
            }
        })
        .detach();
        panel
    }

    fn job<T: Send + 'static>(
        &mut self,
        cx: &mut Context<Self>,
        task: impl FnOnce(Arc<CatalogSource>) -> anyhow::Result<T> + Send + 'static,
        finish: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
    ) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.problems.clear();
        let source = self.source.clone();
        cx.notify();
        cx.spawn(async move |view, cx| {
            let result = unblock(move || task(source)).await;
            let _ = view.update(cx, |panel, cx| {
                panel.busy = false;
                match result {
                    Ok(result) => finish(panel, result, cx),
                    Err(err) => panel.problems.push(format!("{err:#}")),
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn refresh(&mut self, manual: bool, cx: &mut Context<Self>) {
        self.confirm = None;
        self.job(
            cx,
            move |source| {
                let found = source.discover(manual);
                let synchronized = source.sync_discovered(manual);
                Ok((found, synchronized, source.approved_sources()?))
            },
            |panel, (found, synchronized, approved), cx| {
                panel.approved = approved;
                match found {
                    Ok(found) => {
                        panel.candidates = found.candidates;
                        panel.problems.extend(found.problems);
                        panel.page = 0;
                    }
                    Err(error) => panel.problems.push(format!("{error:#}")),
                }
                match synchronized {
                    Ok(rows) => {
                        let mut updated = false;
                        for row in rows {
                            match row.result {
                                Ok(Some(_)) => updated = true,
                                Ok(None) => {}
                                Err(error) => panel.problems.push(format!("{}: {error:#}", row.name)),
                            }
                        }
                        if updated {
                            panel.library.update(cx, |library, cx| library.refresh_catalog(cx));
                        }
                    }
                    Err(error) => panel.problems.push(format!("{error:#}")),
                }
            },
        );
    }

    fn review(&mut self, slug: String, cx: &mut Context<Self>) {
        self.confirm = None;
        self.job(
            cx,
            move |source| source.review_discovered(&slug),
            |panel, review, _| {
                panel.tables_page = 0;
                panel.selected.clear();
                if let Some(config) = panel.approved.iter().find(|config| config.slug.eq_ignore_ascii_case(&review.candidate.slug)) {
                    for file in &config.files {
                        if review.tables.iter().any(|row| row.id == file.path) {
                            panel.selected.insert(file.path.clone(), file.game.clone());
                        }
                    }
                }
                panel.review = Some(review);
            },
        );
    }

    fn approve(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        let Some(review) = self.review.take() else {
            return;
        };
        let files: Vec<_> = self.selected.iter().map(|(path, game)| ReviewedFile { path: path.clone(), game: game.clone() }).collect();
        self.job(
            cx,
            move |source| {
                let result = source.approve(&review, &files);
                Ok((review, result, source.approved_sources()?))
            },
            |panel, (review, result, approved), cx| {
                panel.approved = approved;
                match result {
                    Ok(_) => {
                        panel.selected.clear();
                        panel.library.update(cx, |library, cx| library.refresh_catalog(cx));
                    }
                    Err(error) => {
                        panel.review = Some(review);
                        panel.problems.push(format!("{error:#}"));
                    }
                }
            },
        );
    }

    fn exclude(&mut self, slug: String, cx: &mut Context<Self>) {
        if self.confirm.as_deref() != Some(&slug) {
            self.confirm = Some(slug);
            cx.notify();
            return;
        }
        self.confirm = None;
        self.job(
            cx,
            move |source| {
                source.exclude(&slug)?;
                source.approved_sources()
            },
            |panel, approved, cx| {
                panel.approved = approved;
                panel.library.update(cx, |library, cx| library.refresh_catalog(cx));
            },
        );
    }

    fn candidates(&self, cx: &mut Context<Self>) -> Div {
        let query = self.query.read(cx).value().trim().to_lowercase();
        let candidates: Vec<_> = self
            .candidates
            .iter()
            .filter(|item| {
                item.slug.to_lowercase().contains(&query)
                    || item.description.as_ref().is_some_and(|description| description.to_lowercase().contains(&query))
            })
            .collect();
        let mut group = v_flex().gap(px(5.)).child(filter(&self.query, cx));
        if let Some(slug) = discovery::normalize_slug(&query) {
            group = group.child(h_flex().child(control(t(cx, CHECK), "discover-explicit").on_click(cx.listener(move |view, _, _, cx| {
                view.review(slug.clone(), cx);
            }))));
        }
        for (index, item) in candidates.iter().enumerate().skip(self.page * PAGE_SIZE).take(PAGE_SIZE) {
            let slug = item.slug.clone();
            let info =
                tf(cx, REPOSITORY, &[("name", Arg::Str(&item.slug)), ("license", Arg::Str(item.license().unwrap_or(&t(cx, NO_LICENSE))))]);
            let mut actions = h_flex().gap(px(6.)).flex_wrap();
            if let Some(repo) = item.page() {
                actions = actions.child(control(t(cx, OPEN), ("repo-link", index)).on_click(move |_, _, cx| cx.open_url(&repo)));
            }
            group = group.child(
                v_flex()
                    .gap(px(3.))
                    .py(px(4.))
                    .child(mono(info, TYPE_BODY).text_color(rgb(TEXT)))
                    .children(item.table_count.map(|count| {
                        mono(tf(cx, FOUND_TABLES, &[("count", Arg::Str(&count.to_string()))]), TYPE_CAPTION).text_color(rgb(DIM))
                    }))
                    .children(item.description.as_ref().map(|summary| mono(summary.clone(), TYPE_CAPTION).text_color(rgb(DIM))))
                    .child(actions.child(control(t(cx, CHECK), ("repo-check", index)).on_click(cx.listener(move |view, _, _, cx| {
                        view.review(slug.clone(), cx);
                    })))),
            );
        }
        group.child(self.pagination(cx, self.page, candidates.len(), false))
    }

    fn pagination(&self, cx: &mut Context<Self>, page: usize, total: usize, review: bool) -> Div {
        h_flex()
            .gap(px(6.))
            .flex_wrap()
            .when(page > 0, |row| {
                row.child(control(t(cx, PREVIOUS), "discover-previous").on_click(cx.listener(move |view, _, _, cx| {
                    let current = if review { &mut view.tables_page } else { &mut view.page };
                    *current = current.saturating_sub(1);
                    cx.notify();
                })))
            })
            .when((page + 1) * PAGE_SIZE < total, |row| {
                row.child(control(t(cx, NEXT), "discover-next").on_click(cx.listener(move |view, _, _, cx| {
                    let current = if review { &mut view.tables_page } else { &mut view.page };
                    *current += 1;
                    cx.notify();
                })))
            })
    }

    fn inspected(&self, review: &Review, cx: &mut Context<Self>) -> Div {
        let eligible = review.candidate.license().is_some() && !review.candidate.fork;
        let summary = tf(
            cx,
            REVIEW,
            &[
                ("name", Arg::Str(&review.candidate.slug)),
                ("count", Arg::Str(&review.tables.len().to_string())),
                ("skipped", Arg::Str(&review.skipped.to_string())),
                ("selected", Arg::Str(&self.selected.len().to_string())),
            ],
        );
        let mut rows = v_flex()
            .gap(px(6.))
            .child(h_flex().child(control(t(cx, BACK), "discover-back").on_click(cx.listener(|view, _, _, cx| {
                view.review = None;
                cx.notify();
            }))))
            .child(mono(summary, TYPE_BODY))
            .child(mono(t(cx, if eligible { REVIEW_HINT } else { QUARANTINE }), TYPE_CAPTION).text_color(rgb(DIM)));

        for (index, table) in review.tables.iter().enumerate().skip(self.tables_page * PAGE_SIZE).take(PAGE_SIZE) {
            let id = table.id.clone();
            let game = table.game.clone();
            let selected = self.selected.contains_key(&id);
            let mut row = h_flex().gap(px(6.)).flex_wrap().child(mono(id.clone(), TYPE_CAPTION));
            if let Some(page) = discovery::page(table) {
                row = row.child(control(t(cx, OPEN), ("review-blob", index)).on_click(move |_, _, cx| cx.open_url(&page)));
            }
            if eligible {
                let caption = if selected { REMOVE } else { ADD };
                row = row.child(control(t(cx, caption), ("review-toggle", index)).on_click(cx.listener(move |view, _, _, cx| {
                    if view.selected.remove(&id).is_none() {
                        view.selected.insert(id.clone(), game.clone());
                    }
                    cx.notify();
                })));
            }
            rows = rows.child(row);
        }
        rows = rows.child(self.pagination(cx, self.tables_page, review.tables.len(), true));
        if eligible && !review.tables.is_empty() {
            let tools = h_flex()
                .gap(px(6.))
                .flex_wrap()
                .child(control(t(cx, SELECT_ALL), "discover-select-all").on_click(cx.listener(|view, _, _, cx| {
                    if let Some(review) = &view.review {
                        for row in &review.tables {
                            view.selected.entry(row.id.clone()).or_insert_with(|| row.game.clone());
                        }
                    }
                    cx.notify();
                })))
                .child(control(t(cx, CLEAR), "discover-select-none").on_click(cx.listener(|view, _, _, cx| {
                    view.selected.clear();
                    cx.notify();
                })))
                .when(!self.selected.is_empty(), |tools| {
                    tools.child(control(t(cx, APPROVE), "discover-approve").on_click(cx.listener(|view, _, _, cx| view.approve(cx))))
                });
            rows = rows.child(tools);
        }
        rows
    }
}

impl Render for DiscoveryPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let summary = tf(
            cx,
            SUMMARY,
            &[("candidates", Arg::Str(&self.candidates.len().to_string())), ("active", Arg::Str(&self.approved.len().to_string()))],
        );
        let mut panel = v_flex().gap(px(6.)).pt(px(12.)).child(
            h_flex()
                .gap(px(8.))
                .flex_wrap()
                .child(control(t(cx, TITLE), "discover-toggle").on_click(cx.listener(|view, _, _, cx| {
                    view.open = !view.open;
                    cx.notify();
                })))
                .child(mono(summary, TYPE_CAPTION).text_color(rgb(DIM))),
        );
        if !self.open {
            return panel;
        }
        if self.busy {
            return panel.child(mono(t(cx, BUSY), TYPE_CAPTION));
        }
        panel = panel
            .child(h_flex().child(control(t(cx, FIND), "discover-search").on_click(cx.listener(|view, _, _, cx| view.refresh(true, cx)))));
        if !self.problems.is_empty() {
            panel = panel.child(mono(t(cx, PARTIAL), TYPE_CAPTION));
            for problem in &self.problems {
                panel = panel.child(mono(problem.clone(), TYPE_CAPTION).text_color(rgb(DIM)));
            }
        }
        if let Some(review) = &self.review {
            return panel.child(self.inspected(review, cx));
        }
        for (index, item) in self.approved.iter().enumerate() {
            let slug = item.slug.clone();
            let open = slug.clone();
            let label = tf(cx, ACTIVE, &[("name", Arg::Str(&slug)), ("files", Arg::Str(&item.files.len().to_string()))]);
            let exclude = if self.confirm.as_deref() == Some(&slug) { CONFIRM } else { EXCLUDE };
            panel = panel.child(
                h_flex()
                    .gap(px(6.))
                    .flex_wrap()
                    .child(mono(label, TYPE_CAPTION))
                    .child(
                        control(t(cx, CHECK), ("approved-check", index))
                            .on_click(cx.listener(move |view, _, _, cx| view.review(open.clone(), cx))),
                    )
                    .child(
                        control(t(cx, exclude), ("approved-exclude", index))
                            .on_click(cx.listener(move |view, _, _, cx| view.exclude(slug.clone(), cx))),
                    ),
            );
        }
        panel.child(self.candidates(cx))
    }
}
