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

    let (player, events, mpv_events) = Player::new(app::wiring::events::wake)?;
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
    let interop = {
        let c = cfg.config();
        (c.playback.hwdec_interop.clone(), c.playback.hwdec.clone())
    };
    if let Err(e) = render::attach(&app, player.mpv.clone(), interop) {
        // The window never ran, but thread-locals already hold the player. Leaving
        // here the ordinary way destroys mpv inside ExitProcess on Windows (#134).
        quit_player(&app, &player);
        destroy_player(app, player, mpv_events);
        return Err(e.into());
    }
    let p = player.clone();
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
    if let Err(e) = app.show() {
        drop(p);
        quit_player(&app, &player);
        destroy_player(app, player, mpv_events);
        return Err(e.into());
    }
    winstate::shown(&app, &cfg.config());
    let looped = slint::run_event_loop_until_quit();
    // The OpenGL window could not be created (no usable driver): restart in software mode
    // once the player and remote-control socket are shut down below.
    let relaunch = looped.is_err() && !render::gl_started();
    if cfg.update_with(|c| winstate::save(&app, c)) == Some(true) {
        cfg.save_or_log();
    }
    // The extra `Rc` from opening the CLI files. The local `player` has to be the
    // last one when `destroy_player` drops it.
    drop(p);
    quit_player(&app, &player);
    // Relaunch before `mpv_terminate_destroy`, which can hang on a stuck script.
    // The old process still exits: `destroy_player` arms a timeout.
    let failed = if let Err(e) = looped {
        if relaunch && app::startup::relaunch_software(&e.to_string()) {
            None
        } else {
            Some(e)
        }
    } else {
        None
    };
    destroy_player(app, player, mpv_events);
    if let Some(e) = failed {
        return Err(e.into());
    }
    Ok(())
}

/// Hide the window, free the software render context, and tell mpv to quit.
/// The GL render context stays until [`destroy_player`] drops the window, while
/// this player still holds the core.
fn quit_player(app: &AppWindow, player: &Player) {
    let _ = app.hide();
    render::release();
    player.save_position();
    // Scripts get their shutdown event and their download tools are stopped.
    player.shutdown(std::time::Duration::from_secs(3));
    ipc::cleanup();
}

/// Drop every main-thread owner of the player, then the player itself.
///
/// libmpv's destructor (`mpv_terminate_destroy`) waits for libmpv's threads. On
/// Windows those slots used to live in thread-local storage and run from
/// `ExitProcess`, after the system had already stopped every other thread, so
/// `vivi.exe` stayed in Task Manager with exit code 0 (#134).
fn destroy_player(app: AppWindow, player: Rc<Player>, mpv_events: std::thread::JoinHandle<()>) {
    // The window callback owns the GL render context and one `Arc<Mpv>`. Free
    // that context while `player` still keeps the core alive.
    drop(app);
    release_player_slots();
    // A script stuck in `quit` must not keep Vivi running. This thread is not an
    // mpv client, so it can still exit if the destructor waits forever. Armed
    // before the join: the event thread may be the one that is stuck.
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_secs(5));
        std::process::exit(0);
    });
    // Its `Arc` has to be gone before the last drop, and must not be the last
    // drop. `mpv_terminate_destroy` then runs on this stack.
    let _ = mpv_events.join();
    render::discard_waiting();
    let refs = Rc::strong_count(&player);
    let owners = std::sync::Arc::strong_count(&player.mpv);
    if refs != 1 || owners != 1 {
        eprintln!("vivi: shutdown left {refs} player refs and {owners} mpv owners");
    }
    drop(player);
}

/// Clear thread-locals that hold `Rc<Player>` or, through it, the mpv core.
/// Slots that only keep a `Weak<AppWindow>` stay as they are.
fn release_player_slots() {
    app::wiring::events::release();
    app::wiring::autohide::release();
    // The position ticker and two single-shots are not window callbacks.
    // Drop them while `destroy_player` still holds the player (#134).
    app::session::release();
    app::panel::release();
    ticker::release();
    bookmarks::release();
    menus::release();
    status::release();
    tray::release();
    plugins::release();
    viz::release();
    sleep::release();
    transitions::release();
    downloads::release();
    streams::release();
    nowplaying::release();
    desktop::release();
    ipc::release();
}

pub(crate) fn playlist_items() -> slint::ModelRc<Item> {
    items(
        store::playlists()
            .into_iter()
            .map(|(n, p)| (p.to_string_lossy().into_owned(), n, false)),
    )
}
