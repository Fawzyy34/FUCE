#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

mod desktop;

use std::{fs, path::PathBuf};

use anyhow::{Context as _, Result};
use gpui_kit::{AppContext as _, Bounds, TitlebarOptions, WindowBounds, WindowOptions, px, size};

fn data_dir() -> Result<PathBuf> {
    let exe = std::env::current_exe()?;
    let program = exe.parent().context("Missing application directory")?;
    if program.join("portable.flag").is_file() {
        return Ok(program.join("data"));
    }
    Ok(
        PathBuf::from(std::env::var_os("LOCALAPPDATA").context("LOCALAPPDATA is unavailable")?)
            .join("FUCE"),
    )
}

fn main() {
    let directory = data_dir().and_then(|dir| {
        fs::create_dir_all(&dir)?;
        Ok(dir)
    });
    let directory = match directory {
        Ok(dir) => dir,
        Err(err) => {
            show_error(&format!("{err:#}"));
            return;
        }
    };
    let entries = match desktop::Library::open(directory) {
        Ok(entries) => entries,
        Err(err) => {
            show_error(&format!("{err:#}"));
            return;
        }
    };
    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let options = WindowOptions {
            titlebar: Some(TitlebarOptions {
                title: Some("FUCE · Fawzy Ultimate Cheat Engine".into()),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(1260.), px(800.)),
                cx,
            ))),
            window_min_size: Some(size(px(760.), px(520.))),
            ..Default::default()
        };
        if let Err(err) = gpui_kit::open_window(options, cx, |window, cx| {
            cx.new(|cx| desktop::Desktop::new(entries, window, cx))
        }) {
            show_error(&format!("{err:#}"));
            cx.quit();
        } else {
            cx.activate(true);
        }
    });
}

fn show_error(message: &str) {
    rfd::MessageDialog::new()
        .set_title("FUCE")
        .set_description(message)
        .set_level(rfd::MessageLevel::Error)
        .show();
}
