//! Settings dialog model, live application of settings and per-show presets (#16).

mod apply;
mod customize;
mod extensions;
mod mcp_clients;
mod onboarding;
mod rows;
mod schema;
pub(crate) use apply::*;
pub(crate) use customize::*;
pub(crate) use extensions::*;
pub(crate) use onboarding::*;
pub(crate) use rows::*;

use crate::app::state::{AppMsg, AppState};
use crate::config::{self, Config, Preset};
use crate::i18n;
use crate::library;
use crate::player::Player;
use crate::plugins;
use crate::{store, AppWindow, SettingRow, Theme};
use slint::{Color, ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};

/// The Remote Control extension (phone remote), pointed to from Controls → Remotes.
pub(crate) const REMOTE_CONTROL: &str = "remote-control";
pub(crate) const REMOTE_CONTROL_ROW: &str = "controls.remote_control";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RemoteAction {
    Install,
    Enable,
}

/// What the Remotes row offers: install, enable, or `None` (on: open its settings).
pub(crate) fn remote_control_action(c: &Config) -> Option<RemoteAction> {
    let m = plugins::manifests()
        .into_iter()
        .find(|m| m.id == REMOTE_CONTROL);
    remote_action(m.is_some(), m.is_some_and(|m| plugins::is_enabled(c, &m)))
}

fn remote_action(installed: bool, enabled: bool) -> Option<RemoteAction> {
    match (installed, enabled) {
        (false, _) => Some(RemoteAction::Install),
        (true, false) => Some(RemoteAction::Enable),
        (true, true) => None,
    }
}

/// Sidebar order as `(stable_id, english_label)`. The groups start at General (App),
/// Seeking & Steps (Controls), Playback (Media) and Network (System);
/// `ui/settings.slint` (`group`, `icons`) and the fixed indices in `ui/app.slint` /
/// `ui/panel.slint` follow this list.
pub(crate) const CATEGORIES: &[(&str, &str)] = &[
    ("general", i18n::tr_mark("General")),
    ("interface", i18n::tr_mark("Interface")),
    ("privacy", i18n::tr_mark("Privacy")),
    ("seeking-steps", i18n::tr_mark("Seeking & Steps")),
    ("keyboard-shortcuts", i18n::tr_mark("Keyboard Shortcuts")),
    ("mouse", i18n::tr_mark("Mouse")),
    ("remotes", i18n::tr_mark("Remotes")),
    ("playback", i18n::tr_mark("Playback")),
    ("video", i18n::tr_mark("Video")),
    ("audio", i18n::tr_mark("Audio")),
    ("subtitles", i18n::tr_mark("Subtitles")),
    ("library", i18n::tr_mark("Library")),
    ("network", i18n::tr_mark("Network")),
    ("performance", i18n::tr_mark("Performance")),
    ("recording", i18n::tr_mark("Recording")),
    ("extensions", i18n::tr_mark("Extensions")),
    ("about", i18n::tr_mark("About")),
];

pub fn category_names() -> Vec<SharedString> {
    CATEGORIES
        .iter()
        .map(|(_, label)| SharedString::from(crate::i18n::tr(label)))
        .collect()
}

pub fn category_ids() -> Vec<SharedString> {
    CATEGORIES
        .iter()
        .map(|(id, _)| SharedString::from(*id))
        .collect()
}
const ACCENTS: [&str; 9] = [
    "#D37918", "#C8452E", "#A68A1C", "#2E9A44", "#1E9AAE", "#2155C4", "#7C3FD1", "#C23B98",
    "#8C8C8C",
];

/// Index of a Settings category by name or id (0 = General when unknown). Old names
/// still work: "Controls" (the single page before 0.15) and "Skip Amounts" (0.15) open
/// Seeking & Steps.
pub fn category(name: &str) -> i32 {
    let name = match name {
        "Controls" | "Skip Amounts" => "Seeking & Steps",
        n => n,
    };
    CATEGORIES
        .iter()
        .position(|(id, label)| *id == name || *label == name)
        .unwrap_or(0) as i32
}

type RefreshFn = Rc<dyn Fn(bool)>;

thread_local! {
    static REFRESH: RefCell<Option<RefreshFn>> = const { RefCell::new(None) };
}

fn model_eq(a: &ModelRc<SharedString>, b: &ModelRc<SharedString>) -> bool {
    a.row_count() == b.row_count() && a.iter().zip(b.iter()).all(|(x, y)| x == y)
}

pub(crate) fn row_changed(o: &SettingRow, r: &SettingRow) -> bool {
    o.value != r.value
        || o.info != r.info
        || o.enabled != r.enabled
        || o.card != r.card
        || o.card_end != r.card_end
        || !model_eq(&o.options, &r.options)
        || !model_eq(&o.labels, &r.labels)
        || !model_eq(&o.actions, &r.actions)
}

/// Rebuild the visible settings rows (e.g. after a background plugin job finished).
pub fn refresh_ui() {
    if let Some(f) = REFRESH.with(|r| r.borrow().clone()) {
        f(false);
    }
}

/// Force-replace all visible settings rows on locale switch (and refresh Extensions).
pub fn refresh_ui_locale() {
    if let Some(f) = REFRESH.with(|r| r.borrow().clone()) {
        f(true);
    }
}

/// Bottom-bar actions that need the player.
fn bar_action(a: &AppWindow, p: &Player, id: &str) {
    match id {
        "back10" => p.seek_rel(-10.0),
        "fwd10" => p.seek_rel(10.0),
        "stop" => {
            p.set("pause", "yes");
            p.seek_abs(0.0);
        }
        "snapshot" => {
            p.run("screenshot");
            a.global::<crate::Notices>()
                .set_resume_text(i18n::tr("Snapshot saved").into());
        }
        "repeat" => {
            let on = !a.global::<crate::Playback>().get_repeat_on();
            p.set("loop-file", if on { "inf" } else { "no" });
            a.global::<crate::Playback>().set_repeat_on(on);
        }
        "shuffle" => {
            let on = !a.global::<crate::Playback>().get_shuffle_on();
            crate::loopsync::set_shuffle(a, p, on);
        }
        _ => {
            // A plugin's button (`controlbar.button`).
            if let Some((plugin, cmd)) = id
                .strip_prefix(config::PLUGIN_ITEM)
                .and_then(|r| r.split_once('|'))
            {
                crate::plugins::run(plugin, cmd, &[]);
            }
        }
    }
}

pub fn setup(app: &AppWindow, player: &Rc<Player>, cfg: AppState, log: bool) {
    app.global::<crate::Settings>()
        .set_categories(ModelRc::new(VecModel::from(category_names())));
    app.global::<crate::Settings>()
        .set_category_ids(ModelRc::new(VecModel::from(category_ids())));
    app.global::<crate::Settings>()
        .set_accent_names(strings(ACCENTS));
    app.global::<crate::Settings>()
        .set_accent_colors(ModelRc::new(VecModel::from(
            ACCENTS.iter().map(|a| hex(a)).collect::<Vec<_>>(),
        )));
    app.global::<crate::Customize>()
        .set_profiles(strings(config::PROFILES));
    apply_theme(app, &cfg.config());
    apply_toolbar(app, &cfg.config());
    apply_player(player, &cfg.config());
    apply_karaoke(app, &cfg.config());
    player.set_volume(cfg.config().audio.startup_volume as f64);
    let devices: Rc<Vec<String>> = Rc::new(
        player
            .audio_devices()
            .into_iter()
            .map(|(name, _)| name)
            .collect(),
    );

    let query = Rc::new(RefCell::new((0i32, String::new(), false)));
    let rows: Rc<VecModel<SettingRow>> = Rc::new(VecModel::default());
    app.global::<crate::Settings>()
        .set_rows(ModelRc::from(rows.clone()));
    // Update rows in place when the set of rows is unchanged, so focused
    // widgets (e.g. the language text fields) are not recreated.
    let refresh_with = {
        let w = app.as_weak();
        let cfg = cfg.clone();
        let query = query.clone();
        move |force: bool| {
            if force {
                if let Some(a) = w.upgrade() {
                    apply_karaoke(&a, &cfg.config());
                }
            }
            let q = query.borrow();
            let new = filtered(&cfg.config(), &devices, q.0, &q.1, q.2);
            let same = !force
                && new.len() == rows.row_count()
                && new
                    .iter()
                    .zip(rows.iter())
                    .all(|(a, b)| a.id == b.id && a.title == b.title && a.kind == b.kind);
            if same {
                for (i, r) in new.into_iter().enumerate() {
                    if rows.row_data(i).is_some_and(|o| row_changed(&o, &r)) {
                        rows.set_row_data(i, r);
                    }
                }
            } else {
                rows.set_vec(new);
            }
            // The Extensions window and the sidebar's Sources show the same plugins.
            crate::extwin::refresh();
        }
    };
    let refresh = {
        let refresh_with = refresh_with.clone();
        move || refresh_with(false)
    };
    let save = {
        let w = app.as_weak();
        let cfg = cfg.clone();
        move || {
            let res = cfg.save();
            if let Some(a) = w.upgrade() {
                a.global::<crate::Settings>().set_status(match res {
                    Ok(()) => i18n::tr1("Saved to {}", config::path().display()).into(),
                    Err(e) => i18n::tr1("Could not save: {}", e).into(),
                });
            }
        }
    };

    {
        let refresh_with = refresh_with.clone();
        REFRESH.with(|r| *r.borrow_mut() = Some(Rc::new(refresh_with)));
    }
    crate::about::setup(app, player, &cfg, save.clone());
    customize(app, player, &cfg, save.clone(), log);
    onboarding(app, &cfg, save.clone());
    {
        let refresh = refresh.clone();
        let query = query.clone();
        app.global::<crate::Settings>()
            .on_refresh(move |c, s, adv| {
                *query.borrow_mut() = (c, s.to_string(), adv);
                refresh();
            });
    }
    {
        let w = app.as_weak();
        let p = player.clone();
        let cfg = cfg.clone();
        let refresh = refresh.clone();
        let save = save.clone();
        app.global::<crate::Settings>()
            .on_setting_changed(move |id, value| {
                let Some(a) = w.upgrade() else { return };
                let v = value.as_str();
                if log {
                    eprintln!("setting {id} = {v}");
                }
                if id.starts_with("plugin.") {
                    let msg = plugins::setting_changed(&id, v);
                    a.global::<crate::Settings>()
                        .set_status(msg.unwrap_or_default().into());
                    onboarding::refresh_shortcuts();
                    refresh();
                    return;
                }
                if let Some(rest) = id.strip_prefix("shortcut.") {
                    let trimmed = v.trim();
                    if !trimmed.is_empty() && plugins::parse_shortcut(trimmed).is_none() {
                        a.global::<crate::Settings>()
                            .set_status(i18n::tr("Use a shortcut with Alt or Ctrl, e.g. Alt+T").into());
                        return;
                    }
                    let formatted = if trimmed.is_empty() {
                        String::new()
                    } else {
                        plugins::format_shortcut(trimmed)
                    };
                    cfg.send(AppMsg::SetPluginSetting(
                        plugins::SHORTCUTS_ID.into(),
                        rest.into(),
                        formatted,
                    ));
                    save();
                    a.global::<crate::Settings>().set_status("".into());
                    onboarding::refresh_shortcuts();
                    refresh();
                    return;
                }
                if let Some(rest) = id.strip_prefix("home.") {
                    crate::homeview::setting(rest, v);
                    refresh();
                    return;
                }
                if let Some(rest) = id.strip_prefix("src.") {
                    crate::extwin::source_setting(rest, v);
                    refresh();
                    return;
                }
                if id.as_str() == "ext.window" {
                    crate::extwin::open(&a, "", false);
                    return;
                }
                if let Some(pid) = id.strip_prefix("pkg.") {
                    if v == "uninstall" || v == "Uninstall" {
                        crate::extwin::confirm_uninstall(&a, pid, false);
                        return;
                    }
                    plugins::packages::action(pid, v);
                    refresh();
                    return;
                }
                if let Some(what) = id.strip_prefix("ext.") {
                    match what {
                        "tab" => plugins::packages::with_state(|s| {
                            s.tab = match v {
                                "browse" | "Browse" => "browse",
                                _ => "installed",
                            }
                            .into();
                            s.status.clear();
                        }),
                        "check" => plugins::packages::check(true),
                        "autocheck" | crate::notify::KEY => {
                            cfg.send(AppMsg::SetPluginSetting(
                                plugins::packages::GLOBAL_ID.into(),
                                what.into(),
                                v.into(),
                            ));
                            save();
                        }
                        _ => {}
                    }
                    refresh();
                    return;
                }
                if let Some(what) = id.strip_prefix("scripts.") {
                    match what {
                        "startup" => {
                            cfg.send(AppMsg::SetPluginSetting(
                                plugins::scripts::GLOBAL_ID.into(),
                                "startup".into(),
                                v.into(),
                            ));
                            save();
                        }
                        "folder" => {
                            let d = config::scripts_dir();
                            let _ = std::fs::create_dir_all(&d);
                            open_url(&d.to_string_lossy());
                        }
                        "rescan" => {
                            let n = plugins::rescan();
                            a.global::<crate::Settings>().set_status(
                                i18n::tr_n(
                                    "{n} mpv script found",
                                    "{n} mpv scripts found",
                                    n as u64,
                                )
                                .into(),
                            );
                        }
                        "catalog" => open_url(CATALOG_URL),
                        _ => {}
                    }
                    refresh();
                    return;
                }
                if let Some(client) = id.strip_prefix("mcp.connect.") {
                    let status = match mcp_clients::connect_id(client) {
                        Ok((c, path, mcp_clients::Merge::Added)) => i18n::tr_fmt(
                            "Connected {name} to {path}",
                            &[("name", &c.name()), ("path", &path.display())],
                        ),
                        Ok((c, path, mcp_clients::Merge::AlreadyPresent)) => i18n::tr_fmt(
                            "{name} already has vivi-mcp ({path})",
                            &[("name", &c.name()), ("path", &path.display())],
                        ),
                        Err(e) => i18n::tr1("Could not connect: {}", e),
                    };
                    a.global::<crate::Settings>().set_status(status.into());
                    refresh();
                    return;
                }
                if id.as_str() == REMOTE_CONTROL_ROW {
                    let action = remote_control_action(&cfg.config());
                    match action {
                        Some(RemoteAction::Install) => {
                            plugins::packages::install_and_enable(&a, REMOTE_CONTROL)
                        }
                        Some(RemoteAction::Enable) => {
                            let msg = plugins::setting_changed(
                                &plugins::toggle_id(REMOTE_CONTROL),
                                "true",
                            );
                            refresh();
                            plugins::packages::toast(
                                msg.as_deref()
                                    .unwrap_or(i18n::tr("Enabled Remote Control")),
                            );
                        }
                        None => crate::extwin::open(&a, REMOTE_CONTROL, true),
                    }
                    return;
                }
                let mut rescan = false;
                let mut remote = None;
                let mut language = None;
                // File dialogs block this thread: pick before borrowing the config, so no
                // borrow is held across them.
                let picked = match id.as_str() {
                    "general.log_file" if v == "::browse" => Some(
                        rfd::FileDialog::new()
                            .set_title(i18n::tr("Log file"))
                            .set_file_name("vivi.log")
                            .save_file(),
                    ),
                    "video.screenshot_dir" | "recording.dir" if v == "::browse" => Some(
                        rfd::FileDialog::new()
                            .set_title(i18n::tr("Choose folder"))
                            .pick_folder(),
                    ),
                    "library.add" => Some(
                        rfd::FileDialog::new()
                            .set_title(i18n::tr("Add library folder"))
                            .pick_folder(),
                    ),
                    _ => None,
                };
                {
                    // Edit a private copy and commit it at the end of the block: nothing
                    // in here holds the shared state while it calls into the UI.
                    let mut c = Config::clone(&cfg.config());
                    match id.as_str() {
                        "interface.theme" => c.interface.theme = v.trim().to_lowercase(),
                        id if schema::has(id) => {
                            schema::set(&mut c, id, v);
                            if id == "general.remote_control" {
                                remote = Some(c.general.remote_control);
                            }
                            if id == "general.check_updates" {
                                // The same switch is on Settings → About.
                                a.global::<crate::About>()
                                    .set_auto_check(c.general.check_updates);
                            }
                            if id == "general.language" {
                                language = Some(c.general.language.clone());
                            }
                        }
                        "general.log_file" | "video.screenshot_dir" | "recording.dir" => {
                            let mut val = v.to_string();
                            if v == "::browse" {
                                let Some(d) = picked.flatten() else { return };
                                val = d.to_string_lossy().into_owned();
                            }
                            match id.as_str() {
                                "general.log_file" => c.general.log_file = val,
                                "video.screenshot_dir" => c.video.screenshot_dir = val,
                                _ => c.recording.dir = val,
                            }
                        }
                        "interface.profile" => {
                            if let Some(t) = config::profile_toolbar(v) {
                                c.interface.toolbar = t;
                                c.interface.bar_style = config::profile_style(v).into();
                                c.interface.volume_style = config::profile_volume(v).into();
                            }
                            c.interface.profile = v.into();
                        }
                        "interface.customize" => {
                            drop(c);
                            a.global::<crate::Overlays>().set_settings_open(false);
                            a.global::<crate::Customize>()
                                .invoke_select_profile("".into());
                            return;
                        }
                        "interface.onboarding" => {
                            a.global::<crate::Overlays>().set_settings_open(false);
                            a.global::<crate::Settings>().set_onboarding_step(0);
                            a.global::<crate::Overlays>().set_onboarding_open(true);
                            return;
                        }
                        "subtitles.outline" => {
                            c.subtitles.outline = match v {
                                "None" => 0.0,
                                "Thin" => 1.5,
                                "Thick" => 5.0,
                                _ => 3.0,
                            }
                        }
                        "video.reset_picture" => {
                            let v = &mut c.video;
                            (v.hue, v.brightness, v.contrast, v.saturation, v.gamma) =
                                (0, 0, 0, 0, 0);
                        }
                        "video.aspect" => {
                            c.video.aspect = if v == "Automatic" {
                                "no".into()
                            } else {
                                v.into()
                            }
                        }
                        k if k.starts_with("stub.") => {
                            c.stubs.insert(k.into(), v.into());
                            match k {
                                // The miniplayer stays on top either way.
                                k if k == config::ON_TOP.0 && !a.get_mini() => {
                                    crate::winstate::apply_on_top(&a, c.stub(config::ON_TOP))
                                }
                                k if k == config::HIDDEN_FILES.0 => rescan = true,
                                _ => {}
                            }
                        }
                        "privacy.recent" => {
                            // The library re-renders from the config: let go of it first.
                            drop(c);
                            a.global::<crate::Library>().invoke_clear_recent();
                            a.global::<crate::Settings>()
                                .set_status(i18n::tr("Recent files cleared").into());
                            return;
                        }
                        "privacy.scrobbler" => {
                            let id = rows::SCROBBLER;
                            match rows::scrobbler_action(&c) {
                                "Install" => {
                                    drop(c);
                                    crate::plugins::packages::install_and_enable(&a, id);
                                }
                                "Enable" => {
                                    drop(c);
                                    let msg = crate::plugins::setting_changed(
                                        &crate::plugins::toggle_id(id),
                                        "true",
                                    );
                                    crate::settings::refresh_ui();
                                    crate::plugins::packages::toast(
                                        msg.as_deref().unwrap_or(i18n::tr("Enabled Scrobbler")),
                                    );
                                }
                                _ => {
                                    drop(c);
                                    crate::extwin::open(&a, id, true);
                                }
                            }
                            return;
                        }
                        "privacy.bookmarks" => {
                            drop(c);
                            let n = crate::bookmarks::count();
                            if n == 0 {
                                a.global::<crate::Settings>()
                                    .set_status(i18n::tr("No bookmarks to clear").into());
                                return;
                            }
                            let w = a.as_weak();
                            crate::dialogs::confirm_core(
                                &a,
                                "clear-bookmarks",
                                i18n::tr("Clear bookmarks"),
                                &i18n::tr_n(
                                    "Delete {n} bookmark?",
                                    "Delete {n} bookmarks?",
                                    n as u64,
                                ),
                                i18n::tr("Every saved bookmark of every file and its saved frame is deleted. This cannot be undone."),
                                i18n::tr("Clear"),
                                move || {
                                    let n = crate::bookmarks::clear_all();
                                    if let Some(a) = w.upgrade() {
                                        a.global::<crate::Settings>().set_status(
                                            i18n::tr_n(
                                                "{n} bookmark cleared",
                                                "{n} bookmarks cleared",
                                                n as u64,
                                            )
                                            .into(),
                                        );
                                    }
                                },
                            );
                            return;
                        }
                        "privacy.plays" => {
                            let n = library::open_db(&library::db_path())
                                .map_or(0, |c| crate::smart::play_count(&c));
                            if n == 0 {
                                a.global::<crate::Settings>()
                                    .set_status(i18n::tr("The play history is empty").into());
                                return;
                            }
                            let w = a.as_weak();
                            crate::dialogs::confirm_core(
                                &a,
                                "clear-plays",
                                i18n::tr("Clear play history"),
                                &i18n::tr_n("Forget {n} play?", "Forget {n} plays?", n as u64),
                                i18n::tr("Top this week, Most played and the other smart playlists start over. Your files and playlists are not touched."),
                                i18n::tr("Clear"),
                                move || {
                                    let n = library::open_db(&library::db_path())
                                        .map_or(0, |c| crate::smart::clear_history(&c));
                                    if let Some(a) = w.upgrade() {
                                        a.global::<crate::Settings>().set_status(
                                            i18n::tr_n(
                                                "{n} play forgotten",
                                                "{n} plays forgotten",
                                                n as u64,
                                            )
                                            .into(),
                                        );
                                        a.global::<crate::Library>().invoke_refresh();
                                    }
                                },
                            );
                            return;
                        }
                        "privacy.watch_later" => {
                            let _ = std::fs::remove_dir_all(store::watch_later_dir());
                            let _ = std::fs::create_dir_all(store::watch_later_dir());
                            a.global::<crate::Settings>()
                                .set_status(i18n::tr("Resume positions cleared").into());
                            return;
                        }
                        "library.add" => {
                            if let Some(d) = picked.flatten() {
                                let d = d
                                    .to_string_lossy()
                                    .replace('\\', "/")
                                    .trim_end_matches('/')
                                    .to_string();
                                if !c.library.folders.contains(&d) {
                                    c.library.folders.push(d);
                                }
                            }
                            rescan = true;
                        }
                        "library.rescan" => rescan = true,
                        "library.clear_thumbs" => {
                            crate::images::clear();
                            refresh();
                            a.global::<crate::Settings>()
                                .set_status(i18n::tr("Image cache cleared").into());
                            return;
                        }
                        k if k.starts_with("library.remove:") => {
                            let f = &k["library.remove:".len()..];
                            c.library.folders.retain(|x| x != f);
                            rescan = true;
                        }
                        k if k.starts_with("preset.delete:") => {
                            c.presets.remove(&k["preset.delete:".len()..]);
                        }
                        _ => return,
                    }
                    cfg.replace(c);
                }
                apply_theme(&a, &cfg.config());
                apply_toolbar(&a, &cfg.config());
                apply_player(&p, &cfg.config());
                apply_karaoke(&a, &cfg.config());
                sync_panel(&a, &p);
                save();
                if let Some(lang) = language {
                    crate::i18n::apply(&a, &p, &lang);
                } else {
                    refresh();
                }
                if rescan {
                    a.global::<crate::Library>().invoke_rescan();
                }
                // "Allow AI agents and scripts" opens or closes the control socket now
                // (#94), and the top-bar remote chip follows.
                if let Some(on) = remote {
                    crate::ipc::set_allowed(on);
                    if on {
                        crate::ipc::setup(&a, &p, true);
                    }
                    crate::status::refresh();
                }
            });
    }
    {
        let w = app.as_weak();
        let p = player.clone();
        let cfg = cfg.clone();
        app.global::<crate::Panel>().on_save_preset(move || {
            let Some(a) = w.upgrade() else { return };
            let Some(path) = p.get("path") else { return };
            let key = config::show_key(&path);
            let (k, preset) = (key.clone(), current_preset(&p));
            cfg.update(move |c| {
                c.presets.insert(k, preset);
            });
            save();
            refresh();
            a.global::<crate::Notices>()
                .set_resume_text(i18n::tr1("Preset saved for “{}”", &key).into());
            if log {
                eprintln!("preset saved: {key} {:?}", cfg.config().presets.get(&key));
            }
        });
    }
    {
        let w = app.as_weak();
        let cfg = cfg.clone();
        app.global::<crate::Lyrics>()
            .on_set_karaoke(move |style, bg| {
                let Some(a) = w.upgrade() else { return };
                update_karaoke(&a, &cfg, &style, &bg, false);
            });
    }
    {
        let w = app.as_weak();
        let cfg = cfg.clone();
        app.global::<crate::Panel>()
            .on_set_karaoke(move |style, bg| {
                let Some(a) = w.upgrade() else { return };
                update_karaoke(&a, &cfg, &style, &bg, false);
            });
    }
}

fn cycle_opt<'a>(opts: &[&'a str], cur: &str) -> &'a str {
    let i = opts
        .iter()
        .position(|x| x.eq_ignore_ascii_case(cur))
        .unwrap_or(0);
    opts[(i + 1) % opts.len()]
}

pub(crate) fn update_karaoke(a: &AppWindow, cfg: &AppState, style: &str, bg: &str, toast: bool) {
    let mut changed_what = None;
    {
        let mut c = Config::clone(&cfg.config());
        if !style.is_empty() {
            let next = if style == "next" {
                cycle_opt(&config::KARAOKE_STYLES, &c.karaoke.style)
            } else {
                config::normalize_karaoke_style(style)
            };
            if c.karaoke.style != next {
                c.karaoke.style = next.into();
                changed_what = Some(i18n::tr1("Karaoke style: {}", i18n::tr(next)));
            }
        }
        if !bg.is_empty() {
            let next = if bg == "next" {
                cycle_opt(&config::KARAOKE_BACKGROUNDS, &c.karaoke.background)
            } else {
                config::normalize_karaoke_background(bg)
            };
            if c.karaoke.background != next {
                c.karaoke.background = next.into();
                changed_what = Some(i18n::tr1("Karaoke background: {}", i18n::tr(next)));
            }
        }
        if changed_what.is_some() {
            cfg.replace(c);
        }
    }
    if let Some(msg) = changed_what {
        apply_karaoke(a, &cfg.config());
        let _ = cfg.save();
        refresh_ui();
        if toast {
            crate::plugins::toast(a, &msg);
        }
    }
}

/// Config volume style name ("Cone", "Bar", …) as the typed UI state.
fn volume_style(s: &str) -> crate::VolumeStyle {
    match config::volume_style_name(s) {
        "Bar" => crate::VolumeStyle::Bar,
        "Popup" => crate::VolumeStyle::Popup,
        "Percent" => crate::VolumeStyle::Percent,
        _ => crate::VolumeStyle::Cone,
    }
}

/// Config bar style name ("Compact", "Classic", …) as the typed UI state.
fn bar_style(s: &str) -> crate::BarStyle {
    match config::bar_style_name(s) {
        "Classic" => crate::BarStyle::Classic,
        "Waveform" => crate::BarStyle::Waveform,
        "Plain" => crate::BarStyle::Plain,
        _ => crate::BarStyle::Compact,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn remote_control_row_offers_install_enable_or_settings() {
        assert_eq!(
            super::remote_action(false, false),
            Some(RemoteAction::Install)
        );
        assert_eq!(
            super::remote_action(true, false),
            Some(RemoteAction::Enable)
        );
        assert_eq!(super::remote_action(true, true), None);
    }

    use super::*;
    #[test]
    fn search_spans_categories() {
        let c = Config::default();
        let r = filtered(&c, &[], 0, "language", false);
        let hits: Vec<_> = r.iter().filter(|r| r.kind != "header").collect();
        assert!(hits.len() >= 2);
        // Grouped by page: each page's matches follow a card title with its name.
        let heads: Vec<&str> = r
            .iter()
            .filter(|r| r.kind == "header")
            .map(|r| r.title.as_str())
            .collect();
        assert!(
            heads.contains(&"General") && heads.contains(&"Audio"),
            "{heads:?}"
        );
        assert!(hits.iter().all(|h| r
            .iter()
            .any(|x| x.kind == "header" && x.title == h.category)));
        // Performance: hwdec is basic, video-sync is behind "Advanced Options".
        let perf = category("Performance");
        let basic = filtered(&c, &[], perf, "", false);
        assert!(basic.iter().any(|r| r.id.as_str() == "playback.hwdec"));
        assert!(basic.iter().any(|r| r.kind.as_str() == "advanced"));
        assert!(basic
            .iter()
            .all(|r| r.id.as_str() != "performance.video_sync"));
        let adv = filtered(&c, &[], perf, "", true);
        assert!(adv
            .iter()
            .any(|r| r.id.as_str() == "performance.video_sync"));
    }
    #[test]
    fn controls_group_pages() {
        // The indices ui/settings.slint (group labels), ui/app.slint (Library) and
        // ui/panel.slint (Playback … Subtitles) use.
        let at = |n: &str| category(n);
        assert_eq!(
            [
                at("General"),
                at("Seeking & Steps"),
                at("Playback"),
                at("Network")
            ],
            [0, 3, 7, 12]
        );
        assert_eq!(
            [
                at("Video"),
                at("Audio"),
                at("Subtitles"),
                at("Library"),
                at("Extensions")
            ],
            [8, 9, 10, 11, 15]
        );
        // Older names open the renamed page.
        assert_eq!(at("Controls"), 3);
        assert_eq!(at("Skip Amounts"), 3);
        let c = Config::default();
        let ids = |n: &str| -> Vec<String> {
            filtered(&c, &[], at(n), "", false)
                .iter()
                .map(|r| r.id.to_string())
                .collect()
        };
        let skip = ids("Seeking & Steps");
        for id in [
            "playback.precise_seek",
            "controls.short_skip",
            "controls.long_skip",
            "audio.volume_step",
            "controls.speed_step",
        ] {
            assert!(skip.iter().any(|i| i == id), "{id}");
        }
        let mouse = ids("Mouse");
        for (_, id, _) in crate::mouse::BUTTONS {
            assert!(mouse.iter().any(|i| i == id), "{id}");
        }
        assert!(mouse.iter().any(|i| i == "controls.wheel"));
        let remotes = ids("Remotes");
        assert!(remotes.iter().any(|i| i == REMOTE_CONTROL_ROW));
        assert!(remotes.iter().any(|i| i == "general.remote_control"));
        assert!(!ids("General").iter().any(|i| i == "general.remote_control"));
        let keys = filtered(&c, &[], at("Keyboard Shortcuts"), "", false);
        assert!(keys.iter().filter(|r| r.kind.as_str() == "key").count() > 20);
        // The speed step shows as one of its choices.
        assert!(!ids("Playback").iter().any(|i| i == "playback.precise_seek"));
        let row = filtered(&c, &[], at("Seeking & Steps"), "", false)
            .into_iter()
            .find(|r| r.id.as_str() == "controls.speed_step")
            .unwrap();
        assert_eq!(row.value.as_str(), "0.05×");
        assert!(row.options.iter().any(|o| o.as_str() == "0.25×"));
    }
    #[test]
    fn every_category_has_rows() {
        let c = Config::default();
        let ids = category_ids();
        let names = category_names();
        assert_eq!(ids.len(), CATEGORIES.len());
        assert_eq!(names.len(), CATEGORIES.len());
        assert_eq!(ids[16].as_str(), "about");
        assert_eq!(CATEGORIES[16], ("about", "About"));
        assert_eq!(category("about"), 16);
        assert_eq!(category("seeking-steps"), 3);
        // About is a custom page (ui/about.slint), not setting rows.
        for i in 0..CATEGORIES.len() - 1 {
            assert!(!filtered(&c, &[], i as i32, "", false).is_empty(), "{i}");
        }
        assert_eq!(mpv_color("#FF0000", 50), "#7FFF0000");
        assert_eq!(lead_num("10 s"), 10);
    }
    #[test]
    fn theme_selector_includes_oled() {
        let opts = |theme: &str| {
            let mut c = Config::default();
            c.interface.theme = theme.into();
            let row = all_rows(&c, &[])
                .into_iter()
                .find(|(r, _)| r.id.as_str() == "interface.theme")
                .unwrap()
                .0;
            let options: Vec<String> = row.options.iter().map(|o| o.to_string()).collect();
            (row.value.to_string(), options)
        };
        let (value, options) = opts("system");
        assert_eq!(value, "System");
        assert_eq!(
            options,
            ["System", "Light", "Dark", "OLED"]
                .map(String::from)
                .to_vec()
        );
        assert_eq!(opts("oled").0, "OLED");
        assert_eq!(opts("OLED").0, "OLED");
        assert_eq!(opts("dark").0, "Dark");
        assert_eq!(opts("light").0, "Light");
    }
    #[test]
    fn pages_are_cards() {
        let c = Config::default();
        for i in 0..CATEGORIES.len() - 1 {
            for adv in [false, true] {
                let r = filtered(&c, &[], i as i32, "", adv);
                for (j, row) in r.iter().enumerate() {
                    let prev = j.checked_sub(1).map(|p| &r[p]);
                    match row.card.as_str() {
                        // A card body follows its header or another body row.
                        "row" => assert!(
                            prev.is_some_and(|p| !p.card.is_empty() && !p.card_end),
                            "{i} {}",
                            row.title
                        ),
                        "" => assert!(matches!(row.kind.as_str(), "advanced")),
                        _ => assert!(prev.is_none_or(|p| p.card.is_empty() || p.card_end)),
                    }
                }
                // Every card is closed.
                let open = r
                    .iter()
                    .filter(|r| matches!(r.card.as_str(), "head" | "first"))
                    .count();
                assert_eq!(open, r.iter().filter(|r| r.card_end).count(), "{i}");
            }
        }
        // Placeholders that do nothing are hidden; the window ones work.
        let all = all_rows(&c, &[]);
        let stubs: Vec<&str> = all
            .iter()
            .map(|(r, _)| r.id.as_str())
            .filter(|id| id.starts_with("stub."))
            .collect();
        assert_eq!(
            stubs,
            [
                config::REMEMBER_WINDOW.0,
                config::ON_TOP.0,
                config::FIT,
                config::AUTOPLAY.0,
                config::HIDDEN_FILES.0
            ]
        );
        assert!(all
            .iter()
            .all(|(r, _)| !r.info.contains("Not available yet")));
    }
    #[test]
    fn dependent_rows_fold_away() {
        let mut c = Config::default();
        let ids = |c: &Config| -> Vec<String> {
            filtered(c, &[], 0, "", false)
                .iter()
                .map(|r| r.id.to_string())
                .collect()
        };
        // Auto-hide's rows fold away while controls never hide (#98).
        let iface = |c: &Config| -> Vec<String> {
            filtered(c, &[], 1, "", false)
                .iter()
                .map(|r| r.id.to_string())
                .collect()
        };
        assert!(iface(&c).iter().any(|i| i == "interface.autohide"));
        c.interface.autohide_mode = "never".into();
        let never = iface(&c);
        assert!(never.iter().any(|i| i == "interface.autohide_mode"));
        assert!(!never.iter().any(|i| i.starts_with("interface.autohide_k")));
        assert!(!never.iter().any(|i| i == "interface.autohide"));
        c.interface.autohide_mode = "delay".into();
        assert!(!ids(&c).iter().any(|i| i == "general.log_file"));
        c.general.save_log = true;
        assert!(ids(&c).iter().any(|i| i == "general.log_file"));
        // Search still finds them.
        c.general.save_log = false;
        assert!(filtered(&c, &[], 0, "log file", false)
            .iter()
            .any(|r| r.id.as_str() == "general.log_file"));
    }

    #[test]
    fn row_diff_detects_option_label_changes() {
        let make = |opts: &[&str], labels: &[&str], actions: &[&str]| SettingRow {
            id: "general.language".into(),
            category: "General".into(),
            title: "Interface language".into(),
            info: "Language".into(),
            kind: "choice".into(),
            value: "system".into(),
            options: strings(opts.iter().copied()),
            swatches: ModelRc::default(),
            labels: strings(labels.iter().copied()),
            actions: strings(actions.iter().copied()),
            minimum: 0.0,
            maximum: 0.0,
            step: 0.0,
            enabled: true,
            card: "row".into(),
            card_end: false,
            nested: false,
        };
        let base = make(
            &["system", "en", "zh-CN"],
            &["System default", "English", "简体中文"],
            &[],
        );
        let same = make(
            &["system", "en", "zh-CN"],
            &["System default", "English", "简体中文"],
            &[],
        );
        let label_changed = make(
            &["system", "en", "zh-CN"],
            &["跟随系统", "English", "简体中文"],
            &[],
        );
        let option_changed = make(&["system", "en"], &["System default", "English"], &[]);
        let action_changed = make(
            &["system", "en", "zh-CN"],
            &["System default", "English", "简体中文"],
            &["run"],
        );
        let mut value_changed = make(
            &["system", "en", "zh-CN"],
            &["System default", "English", "简体中文"],
            &[],
        );
        value_changed.value = "zh-CN".into();

        assert!(!row_changed(&base, &same));
        assert!(row_changed(&base, &label_changed));
        assert!(row_changed(&base, &option_changed));
        assert!(row_changed(&base, &action_changed));
        assert!(row_changed(&base, &value_changed));
    }
}
