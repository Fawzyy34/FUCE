#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod plugins;

use std::{env, path::PathBuf, sync::Arc};

use client::{Capabilities, Registry, catalog::CatalogSource, storage::Paths};
use gpui_kit::{AppContext as _, TitlebarOptions, WindowOptions, px, size};
use shell::Root;

use self::plugins::Host;

fn main() {
    // One FUCE at a time: a second start shows the first, which may sit in the tray. An update's restart
    // waits for the one it replaces instead.
    if !tray::claim(updater::restarted()) {
        return;
    }
    let portable = env::current_exe().ok().and_then(|exe| {
        let directory = exe.parent()?;
        directory.join("portable.flag").is_file().then(|| directory.join("data"))
    });
    let catalog_dir =
        portable.unwrap_or_else(|| PathBuf::from(env::var_os("LOCALAPPDATA").expect("LOCALAPPDATA is set on Windows")).join("FUCE"));
    let data_dir = catalog_dir.join("Impulse");
    journal::init(&data_dir);
    if let Ok(exe) = env::current_exe() {
        updater::cleanup(&exe);
    }
    let paths = Paths::new(data_dir.clone());
    let registry = Arc::new(Registry::default());
    // The title bar marks it.
    let elevated = agent::elevated();
    let catalog = Arc::new(CatalogSource::new(catalog_dir));
    registry.add(Capabilities { games: Some(catalog.clone()), ..Capabilities::default() });
    // The crate, not this module of the same name.
    let store = ::plugins::Store::new(paths.plugins(), paths.plugin_lock(), paths.plugin_cache());
    let plugins = Arc::new(client::plugins::Plugins::new(Arc::new(Host(store)), registry.clone()));
    plugins.start();
    gpui_kit::application().with_assets(shell::Assets).run(move |cx| {
        gpui_kit::init(cx);
        shell::init(&data_dir, registry.clone(), catalog, cx);
        // Where the window was last time, else centered.
        let (window_bounds, display_id) = shell::window_placement(&data_dir, size(px(1280.), px(800.)), cx);
        let options = WindowOptions {
            window_bounds: Some(window_bounds),
            display_id,
            titlebar: Some(TitlebarOptions { title: Some("FUCE".into()), appears_transparent: true, ..Default::default() }),
            window_min_size: Some(size(px(1024.), px(640.))),
            ..Default::default()
        };
        // The remote panel's server on the LAN address.
        #[cfg(feature = "remote")]
        let serve: Option<shell::Serve> = Some(|side| {
            let server = remote::Server::bind()?;
            Ok((server.address(), Box::pin(server.serve(side))))
        });
        #[cfg(not(feature = "remote"))]
        let serve = None;
        gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| Root::new(registry, plugins, data_dir, serve, elevated, window, cx)))
            .expect("failed to open window");
        // gpui-pre-windows keeps running after the last window closes.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                journal::closing();
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
    });
}
