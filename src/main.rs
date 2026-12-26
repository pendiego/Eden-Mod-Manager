#![windows_subsystem = "windows"]

mod addons;
mod app;
mod catalog;
mod emu;
mod gamebanana;
mod http;
mod i18n;
mod install;
mod nsz;
mod pack;
mod prefs;
mod profiles;
mod rt;
mod saves;
mod trace;
mod ui;
mod update;

use std::sync::Arc;

use gpui_kit::{
    App, AppContext as _, QuitMode, TaskExt as _, TitlebarOptions, WindowBounds, WindowDecorations, WindowOptions, px,
    size,
};
use ui::theme;

#[cfg(target_os = "linux")]
fn window_icon() -> Option<Arc<image::RgbaImage>> {
    image::load_from_memory(include_bytes!("../icons/128x128.png")).ok().map(|i| Arc::new(i.to_rgba8()))
}

#[cfg(not(target_os = "linux"))]
fn window_icon() -> Option<Arc<image::RgbaImage>> {
    None
}

fn window_options(mica: bool, cx: &mut App) -> WindowOptions {
    let sz = if cfg!(windows) { size(px(1440.), px(880.)) } else { size(px(1100.), px(720.)) };
    WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, sz, cx)),
        titlebar: Some(TitlebarOptions::default()),
        focus: true,
        show: true,
        is_resizable: true,
        is_minimizable: true,
        window_min_size: Some(size(px(900.), px(600.))),
        app_id: Some("eden-mod-manager".into()),
        window_background: theme::window_background(mica),
        window_decorations: Some(WindowDecorations::Server),
        icon: window_icon(),
        ..Default::default()
    }
}

fn main() {
    trace::mark("main");
    trace::init();
    let (handle, events) = app::AppHandle::new();
    let application = gpui_kit::application().with_assets(gpui_kit::assets::Assets);
    trace::mark("app");
    application.run(move |cx| {
        trace::mark("run");
        gpui_kit::init(cx);
        trace::mark("init");
        theme::register_fonts(cx);
        cx.set_http_client(Arc::new(http::Http));
        // única leitura de disco antes do primeiro quadro
        let prefs = prefs::load_ui(&handle);
        let mica = prefs.mica && theme::mica_available();
        theme::apply(&theme::pal(theme::is_dark(cx.window_appearance()), mica), 1., cx);
        trace::mark("theme");
        cx.set_quit_mode(QuitMode::LastWindowClosed);
        let cleanup = handle.clone();
        rt::spawn_blocking(move || {
            if let Some(e) = app::current_emu(&cleanup) {
                install::cleanup_tmp(&e.mods_dir());
            }
            update::cleanup_old_exe();
        });
        let opts = window_options(mica, cx);
        gpui_kit::open_window(opts, cx, move |window, cx| {
            trace::mark("view");
            window.set_window_title("Eden Mod Manager");
            cx.new(|cx| ui::View::new(handle, events, prefs, window, cx))
        })
        .detach_and_log_err(cx);
        #[cfg(feature = "gallery")]
        {
            let mut opts = window_options(false, cx);
            opts.window_bounds = Some(WindowBounds::centered(None, size(px(1100.), px(800.)), cx));
            opts.focus = false;
            opts.app_id = Some("eden-mod-manager-gallery".into());
            gpui_kit::open_window(opts, cx, move |window, cx| {
                window.set_window_title("Design system");
                cx.new(|cx| ui::gallery::Gallery::new(window, cx))
            })
            .detach_and_log_err(cx);
        }
    });
}
