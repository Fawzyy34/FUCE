use std::{path::PathBuf, sync::Arc};

use blocking::unblock;
use client::catalog::mz_save::{MAX_GOLD, Save};
use gpui_kit::{
    Context, Entity, IntoElement, PathPromptOptions, Render, Window,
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
use crate::ui::{
    text::{t, tf},
    theme::*,
    widgets::{mono, number_field},
};

const EDITOR: Key = Key("fuce-mz-editor");
const DESCRIPTION: Key = Key("fuce-mz-description");
const OPEN: Key = Key("fuce-mz-open");
const GOLD: Key = Key("fuce-mz-gold");
const PREVIEW: Key = Key("fuce-mz-preview");
const EXPORT: Key = Key("fuce-mz-export");
const EXPORTED: Key = Key("fuce-mz-exported");
const ERROR: Key = Key("fuce-mz-error");
const BUSY: Key = Key("fuce-file-working");

#[derive(Default)]
enum Status {
    #[default]
    Ready,
    Busy,
    Exported(PathBuf),
    Error(String),
}

pub(super) struct SavePanel {
    file: Option<(PathBuf, Arc<Save>)>,
    gold: Entity<InputState>,
    status: Status,
}

impl SavePanel {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let gold =
            cx.new(|cx| InputState::new(window, cx).validate(|text, _| text.len() <= 8 && text.bytes().all(|byte| byte.is_ascii_digit())));
        cx.subscribe(&gold, |_, _, event, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        })
        .detach();
        Self { file: None, gold, status: Status::Ready }
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.status, Status::Busy) {
            return;
        }
        self.status = Status::Busy;
        cx.notify();
        let pick = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: Some(t(cx, OPEN)) });
        cx.spawn_in(window, async move |view, cx| {
            let result: anyhow::Result<_> = async {
                let Some(path) = pick.await??.and_then(|paths| paths.into_iter().next()) else { return Ok(None) };
                unblock(move || {
                    let save = Arc::new(Save::open(&path)?);
                    Ok(Some((path, save)))
                })
                .await
            }
            .await;
            let _ = view.update_in(cx, |view, window, cx| {
                view.status = match result {
                    Ok(Some((path, save))) => {
                        view.gold.update(cx, |field, cx| field.set_value(save.gold().to_string(), window, cx));
                        view.file = Some((path, save));
                        Status::Ready
                    }
                    Ok(None) => Status::Ready,
                    Err(error) => Status::Error(format!("{error:#}")),
                };
                cx.notify();
            });
        })
        .detach();
    }

    fn export(&mut self, cx: &mut Context<Self>) {
        if matches!(self.status, Status::Busy) {
            return;
        }
        let Some((input, save)) = &self.file else { return };
        let Ok(gold) = self.gold.read(cx).value().parse::<u32>() else { return };
        if gold > MAX_GOLD || gold == save.gold() {
            return;
        }

        let Some(directory) = input.parent() else { return };
        let Some(stem) = input.file_stem().and_then(|s| s.to_str()) else { return };
        let name = format!("{stem}-fuce.rmmzsave");
        let pick = cx.prompt_for_new_path(directory, Some(&name));
        let save = save.clone();
        self.status = Status::Busy;
        cx.notify();
        cx.spawn(async move |view, cx| {
            let result: anyhow::Result<_> = async {
                let Some(destination) = pick.await?? else { return Ok(None) };
                unblock(move || {
                    save.write_copy(gold, &destination)?;
                    Ok(Some(destination))
                })
                .await
            }
            .await;
            let _ = view.update(cx, |view, cx| {
                view.status = match result {
                    Ok(Some(path)) => Status::Exported(path),
                    Ok(None) => Status::Ready,
                    Err(error) => Status::Error(format!("{error:#}")),
                };
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for SavePanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let busy = matches!(self.status, Status::Busy);
        let mut panel = v_flex()
            .gap(px(6.))
            .pt(px(12.))
            .child(mono(t(cx, EDITOR), TYPE_LABEL).text_color(rgb(TEXT)))
            .child(mono(t(cx, DESCRIPTION), TYPE_CAPTION).text_color(rgb(DIM)))
            .when(!busy, |panel| {
                panel.child(
                    h_flex().child(control(t(cx, OPEN), "mz-open").on_click(cx.listener(|view, _, window, cx| view.open(window, cx)))),
                )
            });

        if let Some((path, save)) = &self.file {
            let new_gold = self.gold.read(cx).value().parse::<u32>().ok().filter(|&value| value <= MAX_GOLD);
            panel = panel.child(mono(path.to_string_lossy().into_owned(), TYPE_CAPTION).text_color(rgb(DIM))).child(
                h_flex().gap(px(8.)).child(mono(t(cx, GOLD), TYPE_LABEL).text_color(rgb(TEXT))).child(number_field(&self.gold, 104., busy)),
            );
            if let Some(value) = new_gold.filter(|&value| !busy && value != save.gold()) {
                let previous = save.gold().to_string();
                let value = value.to_string();
                panel = panel.child(
                    h_flex()
                        .gap(px(8.))
                        .flex_wrap()
                        .child(mono(tf(cx, PREVIEW, &[("from", Arg::Str(&previous)), ("to", Arg::Str(&value))]), TYPE_CAPTION))
                        .child(control(t(cx, EXPORT), "mz-export").on_click(cx.listener(|view, _, _, cx| view.export(cx)))),
                );
            }
        }

        match &self.status {
            Status::Ready => panel,
            Status::Busy => panel.child(mono(t(cx, BUSY), TYPE_CAPTION).text_color(rgb(DIM))),
            Status::Exported(path) => {
                panel.child(mono(tf(cx, EXPORTED, &[("path", Arg::Str(&path.to_string_lossy()))]), TYPE_CAPTION).text_color(rgb(TEXT_2)))
            }
            Status::Error(error) => panel.child(mono(tf(cx, ERROR, &[("error", Arg::Str(error))]), TYPE_CAPTION).text_color(rgb(TEXT_2))),
        }
    }
}
