#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod abloop;
mod about;
mod app;
mod bookmarks;
mod config;
mod desktop;
mod dialogs;
mod downloads;
mod drawer;
mod error;
mod extwin;
mod filepick;
mod fx;
mod home;
mod homeview;
mod images;
mod ipc;
mod keymap;
mod library;
mod libview;
mod loading;
mod loopsync;
mod menus;
mod mini;
mod mouse;
#[cfg(target_os = "linux")]
mod mpris;
mod notify;
mod nowplaying;
mod overlays;
mod palette;
mod peaks;
mod pitch;
mod player;
mod plugins;
mod preview;
mod render;
mod scenes;
mod settings;
mod sleep;
mod smart;
mod status;
mod store;
mod streams;
mod sublocal;
mod suboffset;
mod textmatch;
mod ticker;
mod transitions;
mod tray;
mod util;
mod viz;
mod winstate;

use app::debug::{debug_ui, open_plugin_link, panel_tab, screenshot_mode};
use app::keys::{forward_key, key_debug, LAST_PHYSICAL};
use app::panel::*;
use app::session::*;
use player::{Player, PlayerEvent};
use slint::ComponentHandle;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

slint::include_modules!();

fn main() -> std::process::ExitCode {
    // Windows: --version, --help and errors go to the console vivi was started from.
    app::fatal::attach_console();
    app::fatal::install_panic_hook();
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            app::fatal::report(&e.to_string());
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    // NVIDIA-only machines: load just the NVIDIA EGL vendor (no Mesa). Must run before
    // any thread starts, since it sets an environment variable.
    #[cfg(target_os = "linux")]
    app::egl::select_vendor();
    // --version / --help answer before any window, mpv or thread starts.
    let (cli, links) = match app::cli::parse(std::env::args().skip(1)) {
        app::cli::Cli::Version => {
            println!("{}", app::cli::version());
            return Ok(());
        }
        app::cli::Cli::Help => {
            print!("{}", app::cli::USAGE);
            return Ok(());
        }
        app::cli::Cli::Run {
            files,
            links,
            unknown,
        } => {
            for u in unknown {
                eprintln!("vivi: unknown option {u} (ignored; see vivi --help)");
            }
            (files, links)
        }
    };
    // A Vivi with a tray icon is running: it shows its window and opens the files.
    if links.is_empty() && tray::forward(&cli) {
        return Ok(());
    }
    app::startup::init()?;

    let app = AppWindow::new()?;
    let log = std::env::var_os("VIVI_LOG").is_some();

    let (player, events) = Player::new(app::wiring::events::wake)?;
    let player = Rc::new(player);
    let cfg = app::state::AppState::new(config::Config::load());
    app::startup::setup_features(&app, &player, &cfg, log);

    // Drain player events on the UI thread.
    app::wiring::events::wire(&app, &player, &cfg, events, log);

    // First CLI file opens once rendering is ready; further files are queued.
    // vivi://plugin/<id> (marketplace "Open in Vivi") opens the plugin in Extensions → Browse.
    if let Some(id) = links.iter().find_map(|a| plugins::packages::deep_link(a)) {
        open_plugin_link(&app, &id);
    }
    let p = player.clone();
    let interop = {
        let c = cfg.config();
        (c.playback.hwdec_interop.clone(), c.playback.hwdec.clone())
    };
    render::attach(&app, player.mpv.clone(), interop)?;
    // Opening goes through render::when_ready, so these load once the render context exists.
    let mut it = cli.iter();
    if let Some(first) = it.next() {
        p.open(first);
    }
    for f in it {
        p.enqueue(f);
    }

    let (toggle_fs, open_file) = app::wiring::transport::wire(&app, &player, &cfg);
    mouse::wire(&app, &player);

    app::wiring::keys::wire(&app, &player, toggle_fs, open_file);

    // Auto-hide controls/cursor after inactivity while playing.
    app::wiring::autohide::wire(&app, &player);

    app::wiring::window::wire(&app, &player);

    side_panel(&app, &player, log);
    queue_and_resume(&app, &player, log);

    // The loop runs until Quit (not until the last window closes), so closing can hide
    // the window to the tray while playback continues (src/tray.rs).
    winstate::restore(&app, &cfg.config());
    app.show()?;
    winstate::shown(&app, &cfg.config());
    let looped = slint::run_event_loop_until_quit();
    // The OpenGL window could not be created (no usable driver): restart in software mode
    // once the player and remote-control socket are shut down below.
    let relaunch = looped.is_err() && !render::gl_started();
    if cfg.update_with(|c| winstate::save(&app, c)) == Some(true) {
        cfg.save_or_log();
    }
    let _ = app.hide();
    render::release();
    player.save_position();
    // Scripts get their shutdown event and their download tools are stopped.
    player.shutdown(std::time::Duration::from_secs(3));
    ipc::cleanup();
    if let Err(e) = looped {
        if !(relaunch && app::startup::relaunch_software(&e.to_string())) {
            return Err(e.into());
        }
    }
    // mpv waits for every script to finish; one stuck in a loop must not keep Vivi running.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(5));
        std::process::exit(0);
    });
    Ok(())
}

pub(crate) fn playlist_items() -> slint::ModelRc<Item> {
    items(
        store::playlists()
            .into_iter()
            .map(|(n, p)| (p.to_string_lossy().into_owned(), n, false)),
    )
}
