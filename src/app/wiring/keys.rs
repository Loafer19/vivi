//! The window `key` callback: keymap actions first, then unbound keys go to mpv.

use crate::*;
use slint::ComponentHandle;
use std::rc::Rc;

pub(crate) fn wire(
    app: &AppWindow,
    player: &Rc<Player>,
    toggle_fs: impl Fn() + 'static,
    open_file: impl Fn() + 'static,
) {
    // App-wide plugin shortcuts (declared via `shortcut` on `palette.command`, #147).
    // Fires from the root capture FocusScope so Alt+T / Alt+Shift+T etc. work in Library,
    // Downloads, and every other Vivi view, not only when the mpv surface has focus.
    app.on_plugin_shortcut(move |text, shift, ctrl, alt| {
        if !(alt || ctrl) {
            return false;
        }
        let s = text.as_str();
        // Built-in player shortcuts keep priority.
        if keymap::lookup(s, shift, ctrl, alt).is_some() {
            return false;
        }
        let latin = LAST_PHYSICAL
            .with(std::cell::Cell::get)
            .and_then(|pk| crate::app::keys::physical_key(pk, s, false, false));
        if let Some(ref l) = latin {
            if keymap::lookup(l, shift, ctrl, alt).is_some() {
                return false;
            }
        }
        let hit = crate::plugins::match_shortcut(s, shift, ctrl, alt).or_else(|| {
            latin
                .as_deref()
                .and_then(|l| crate::plugins::match_shortcut(l, shift, ctrl, alt))
        });
        if let Some((id, cmd)) = hit {
            return crate::plugins::run(&id, &cmd, &[]);
        }
        false
    });
    let p = player.clone();
    let weak = app.as_weak();
    app.on_key(move |text, shift, ctrl, alt| {
        let s = text.as_str();
        if key_debug() {
            let cps: Vec<String> = s.chars().map(|c| format!("U+{:04X}", c as u32)).collect();
            eprintln!(
                "vivi: key {s:?} [{}] shift={shift} ctrl={ctrl} alt={alt}",
                cps.join(" ")
            );
        }
        use keymap::Action as A;
        let own_alt = |a: Option<A>| {
            matches!(
                a,
                Some(
                    A::Visualizer
                        | A::EqPreset
                        | A::EqToggle
                        | A::AbSetA
                        | A::AbSetB
                        | A::AbClear
                        | A::AbNudge
                        | A::SkipSegment
                        | A::UndoSkip
                        | A::SubtitleOffsetAlt
                )
            )
        };
        let mut action = keymap::lookup(s, shift, ctrl, alt);
        // The player's Alt shortcuts by physical key, so Alt+A works on a Cyrillic (or
        // any) layout like the mpv key names of packages do (`forward_key`).
        if alt && !own_alt(action) {
            let latin = LAST_PHYSICAL
                .with(std::cell::Cell::get)
                .and_then(|pk| crate::app::keys::physical_key(pk, s, false, false));
            if let Some(l) = latin {
                let alt_action = keymap::lookup(&l, shift, ctrl, alt);
                if own_alt(alt_action) {
                    action = alt_action;
                }
            }
        }
        // Alt combinations belong to mpv scripts / plugin packages, except the player's
        // own Alt shortcuts (equalizer, A-B loop) and V (the visualizer cycles with Alt
        // held too, as it always did).
        if alt && !own_alt(action) {
            return forward_key(&p, s, ctrl, alt);
        }
        let Some(action) = action else {
            forward_key(&p, s, ctrl, alt);
            return false;
        };
        let skip =
            |a: &std::sync::atomic::AtomicU32| a.load(std::sync::atomic::Ordering::Relaxed) as f64;
        let step = if shift {
            skip(&settings::LONG_SKIP)
        } else {
            skip(&settings::SHORT_SKIP)
        };
        let vstep = skip(&settings::VOLUME_STEP);
        let Some(a) = weak.upgrade() else {
            return false;
        };
        match action {
            A::PlayPause => p.toggle_pause(),
            A::SeekForward => p.seek_rel(step),
            A::SeekBack => p.seek_rel(-step),
            A::VolumeUp => p.add_volume(vstep),
            A::VolumeDown => p.add_volume(-vstep),
            A::SpeedStep | A::SpeedReset if !a.global::<crate::Playback>().get_has_media() => {
                return false;
            }
            A::SpeedStep => {
                let step = mouse::speed_step();
                let delta = if s == "<" { -step } else { step };
                let cur = p.get("speed").and_then(|v| v.parse().ok()).unwrap_or(1.0);
                p.set("speed", &mouse::speed_after(cur, delta).to_string());
                crate::status::refresh();
            }
            A::SpeedReset => {
                p.set("speed", "1");
                crate::status::refresh();
            }
            A::Fullscreen => toggle_fs(),
            A::Miniplayer => {
                if a.global::<crate::Playback>().get_has_media() {
                    a.global::<crate::Playback>().invoke_toggle_mini();
                }
            }
            A::Mute => p.toggle_mute(),
            A::Stop => a.global::<crate::Playback>().invoke_stop(),
            A::CloseMedia => {
                if a.global::<crate::Playback>().get_has_media() {
                    a.global::<crate::Playback>().invoke_stop();
                }
            }
            A::QueueStep => p.playlist_step(!shift),
            A::AbLoop => a.global::<crate::Panel>().invoke_run("ab-loop".into()),
            A::AbSetA | A::AbSetB | A::AbClear | A::AbNudge | A::FrameStep
                if !a.global::<crate::Playback>().get_has_media() =>
            {
                forward_key(&p, s, ctrl, alt);
                return false;
            }
            A::AbSetA => abloop::set(&a, &p, abloop::Point::A),
            A::AbSetB => abloop::set(&a, &p, abloop::Point::B),
            A::AbClear => abloop::clear(&a, &p),
            A::AbNudge => abloop::nudge_last(
                &a,
                &p,
                if s == slint::SharedString::from(slint::platform::Key::LeftArrow).as_str() {
                    -1.0
                } else {
                    1.0
                },
            ),
            A::FrameStep => abloop::step(&p, s == "."),
            // Alt+K / Alt+Shift+K: the Skip button. With Skip Intro & Credits off they go
            // to mpv, where packages such as SponsorBlock (older Vivi behaviour) bind them.
            A::SkipSegment | A::UndoSkip
                if !(a.global::<crate::Playback>().get_has_media()
                    && plugins::active(plugins::skip_intro::ID)) =>
            {
                forward_key(&p, s, ctrl, alt);
                return false;
            }
            A::SkipSegment => crate::plugins::command(plugins::skip_intro::ID, "key", &[]),
            A::UndoSkip => crate::plugins::command(plugins::skip_intro::ID, "undo", &[]),
            A::Karaoke => crate::plugins::command(plugins::lyrics::ID, "display", &["next".into()]),
            A::FindLyrics => crate::plugins::command(plugins::lyrics::ID, "search-open", &[]),
            // [ ] lyrics timing offset (Shift or { }: 0.5 s).
            A::LyricsOffset => {
                let big = shift || s == "{" || s == "}";
                let d = if big { 0.5 } else { 0.1 };
                let d = if s == "[" || s == "{" { -d } else { d };
                crate::plugins::command(plugins::lyrics::ID, "offset", &[d.to_string()]);
            }
            A::PitchDown => crate::pitch::step(&a, &p, -1),
            A::PitchUp => crate::pitch::step(&a, &p, 1),
            A::PitchReset => crate::pitch::reset(&a, &p, true),
            // Alt+Z / Alt+X without media go to mpv (older packages bind them there).
            A::SubtitleOffsetAlt if !a.global::<crate::Playback>().get_has_media() => {
                forward_key(&p, s, ctrl, alt);
                return false;
            }
            // z / x and Alt+Z / Alt+X: subtitle offset −0.1 / +0.1 s (Shift: 1 s), saved
            // per file by the player itself (with or without Subtitle Search).
            A::SubtitleOffset | A::SubtitleOffsetAlt => {
                let big = shift || s == "Z" || s == "X";
                let d = if big { 1.0 } else { 0.1 };
                let d = if s.eq_ignore_ascii_case("z") { -d } else { d };
                suboffset::command(&a, &p, &d.to_string());
            }
            // V next, Shift+V previous mode; other media keep the key for mpv.
            A::Visualizer => {
                let back = shift || s == "V";
                if !crate::viz::step(&a, if back { -1 } else { 1 }) {
                    forward_key(&p, s, ctrl, alt);
                    return false;
                }
            }
            A::Record => a.global::<crate::Playback>().invoke_toggle_record(),
            A::HideUi => toggle_ui_hidden(&a),
            A::Quit => {
                let _ = slint::quit_event_loop();
            }
            A::OpenFile => open_file(),
            A::Settings => {
                a.global::<crate::Overlays>()
                    .set_settings_open(!a.global::<crate::Overlays>().get_settings_open());
                a.global::<crate::Settings>().invoke_refresh(
                    a.global::<crate::Settings>().get_category(),
                    "".into(),
                    false,
                );
            }
            A::Extensions => crate::extwin::toggle(&a),
            A::Palette => crate::palette::toggle(&a),
            A::LibrarySearch => crate::libview::open_search(&a),
            A::Bookmark => a.global::<crate::Bookmarks>().invoke_add(),
            A::Shortcuts => a
                .global::<crate::Overlays>()
                .set_shortcuts_open(!a.global::<crate::Overlays>().get_shortcuts_open()),
            A::EqPreset => a.global::<crate::FxState>().invoke_preset_action(
                "cycle".into(),
                "".into(),
                "".into(),
            ),
            A::EqToggle => a.global::<crate::FxState>().invoke_preset_action(
                "toggle".into(),
                "".into(),
                "".into(),
            ),
            A::Escape => {
                overlays::escape(&a);
            }
        }
        true
    });
}
