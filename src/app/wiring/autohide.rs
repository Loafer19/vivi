//! Auto-hide of the bars and the cursor after inactivity (Settings → Interface →
//! Auto-hide, #98), and the subtitle margin that keeps subtitles above the bottom bar.
//!
//! Rust decides when the controls are awake (`controls-visible`); the `AutoHide` global
//! tells the window which of the top bar, bottom bar and pointer actually hide, whether
//! open panels or a hovered bar keep them shown, and how they animate.

use crate::*;
use slint::winit_030::WinitWindowAccessor;
use slint::ComponentHandle;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Pointer movement (logical px) ignored by the "nudge" wake mode.
const NUDGE_PX: f32 = 12.0;
/// How long seek and volume keys show the controls in the "seek" key mode.
const BRIEF: Duration = Duration::from_millis(1500);
/// Height of the edge zones (logical px) of the "edge" wake mode.
const EDGE_PX: f32 = 120.0;

#[derive(Clone)]
struct Cfg {
    delay: Duration,
    /// "delay" | "fullscreen" | "never"
    mode: String,
    keep_paused: bool,
    keep_audio: bool,
    /// "move" | "nudge" | "edge"
    wake: String,
    /// "any" | "seek" | "none"
    keys: String,
}

impl Default for Cfg {
    fn default() -> Self {
        Self {
            delay: Duration::from_secs(2),
            mode: "delay".into(),
            keep_paused: true,
            keep_audio: false,
            wake: "move".into(),
            keys: "any".into(),
        }
    }
}

thread_local! {
    static CFG: RefCell<Cfg> = RefCell::new(Cfg::default());
}

/// The delay in seconds: 0.5–30 in half seconds; anything unreadable is 2 s.
pub(crate) fn delay_secs(v: f64) -> f64 {
    if v.is_finite() && v > 0.0 {
        ((v * 2.0).round() / 2.0).clamp(0.5, 30.0)
    } else {
        2.0
    }
}

/// Subtitle bottom margin (`sub-margin-y`) that lifts subtitles above the bottom bar
/// while it is shown. Returns `None` before the window has been laid out
/// (`logical_height <= 1.0`): dividing by that height would give a huge margin that
/// mpv rejects ("sub-margin-y=51862: Raw(-9)"), since the option must be <= 600.
/// The result is clamped to 0..=600.
fn sub_margin_y(bar: bool, logical_height: f32) -> Option<i64> {
    if logical_height.is_nan() || logical_height <= 1.0 {
        return None;
    }
    let margin = if bar {
        22 + (72.0 * 720.0 / logical_height) as i64
    } else {
        22
    };
    Some(margin.clamp(0, 600))
}

/// Apply Settings → Interface → Auto-hide.
pub(crate) fn configure(a: &AppWindow, i: &config::Interface) {
    CFG.with(|c| {
        *c.borrow_mut() = Cfg {
            delay: Duration::from_secs_f64(delay_secs(i.autohide_secs)),
            mode: i.autohide_mode.clone(),
            keep_paused: i.autohide_keep_paused,
            keep_audio: i.autohide_keep_audio,
            wake: i.autohide_wake.clone(),
            keys: i.autohide_keys.clone(),
        }
    });
    let g = a.global::<crate::AutoHide>();
    g.set_top(i.autohide_top);
    g.set_bottom(i.autohide_bottom);
    g.set_cursor(i.autohide_cursor);
    g.set_keep_panel(i.autohide_keep_panel);
    g.set_keep_hover(i.autohide_keep_hover);
    g.set_anim(match i.autohide_anim.as_str() {
        "fade" => 1,
        "slide" => 2,
        _ => 0,
    });
    reconsider();
}

/// Whether the controls can hide right now (media playing, mode allows it).
fn hideable(cfg: &Cfg, has_media: bool, playing: bool, fullscreen: bool) -> bool {
    let mode_ok = match cfg.mode.as_str() {
        "never" => false,
        "fullscreen" => fullscreen,
        _ => true,
    };
    mode_ok && has_media && (playing || !cfg.keep_paused)
}

/// Whether the controls should stay shown after `idle` without activity.
fn should_show(
    cfg: &Cfg,
    has_media: bool,
    playing: bool,
    fullscreen: bool,
    idle: Duration,
    brief: bool,
    audio_only: bool,
) -> bool {
    let wait = if brief {
        cfg.delay.min(BRIEF)
    } else {
        cfg.delay
    };
    !(hideable(cfg, has_media, playing, fullscreen)
        && idle > wait
        && !(cfg.keep_audio && audio_only))
}

thread_local! {
    static TIMER: slint::Timer = slint::Timer::default();
    static RUN: RefCell<Option<Rc<dyn Fn()>>> = RefCell::new(None);
}

/// Drop the hide callback. It holds the player; the timer only calls back into it (#134).
pub(crate) fn release() {
    RUN.with(|r| {
        r.borrow_mut().take();
    });
}

/// Re-evaluate visibility and the subtitle margin; arm a one-shot for the hide
/// deadline only while something can actually hide (#107).
pub(crate) fn reconsider() {
    let run = RUN.with(|r| r.borrow().clone());
    if let Some(run) = run {
        run();
    }
}

pub(crate) fn wire(app: &AppWindow, player: &Rc<Player>) {
    // When the controls were last woken; `brief` shortens the next idle wait.
    let last = Rc::new(Cell::new(Instant::now()));
    let brief = Rc::new(Cell::new(false));
    // Where the pointer last was while the controls were shown (the "nudge" mode
    // measures from it).
    let anchor = Rc::new(Cell::new((f32::NAN, f32::NAN)));
    let wake = {
        let last = last.clone();
        let brief = brief.clone();
        let weak = app.as_weak();
        Rc::new(move |short: bool| {
            let Some(a) = weak.upgrade() else { return };
            let hidden = !a.get_controls_visible();
            last.set(Instant::now());
            // A seek key only shows hidden controls briefly; it does not cut short
            // controls the mouse woke.
            brief.set(short && (hidden || brief.get()));
            if hidden {
                a.set_controls_visible(true);
            }
            reconsider();
        })
    };
    {
        let weak = app.as_weak();
        app.on_cursor_hidden_changed(move |hidden| {
            // Slint only pushes `TouchArea.mouse-cursor` to winit on mouse input events,
            // so when the idle timer hides the UI with a stationary pointer the OS cursor
            // would stay visible until the next event (#156). Tell winit directly.
            if let Some(a) = weak.upgrade() {
                a.window()
                    .with_winit_window(|w| w.set_cursor_visible(!hidden));
            }
        });
    }
    {
        let wake = wake.clone();
        app.on_activity(move || wake(false));
    }
    {
        let wake = wake.clone();
        let weak = app.as_weak();
        app.on_pointer_moved(move |x, y| {
            let Some(a) = weak.upgrade() else { return };
            let shown = a.get_controls_visible();
            let (ax, ay) = anchor.get();
            if shown || ax.is_nan() {
                anchor.set((x, y));
            }
            if shown {
                wake(false);
                return;
            }
            let ok = match CFG.with(|c| c.borrow().wake.clone()).as_str() {
                "nudge" => (x - ax).hypot(y - ay) >= NUDGE_PX,
                "edge" => {
                    let h = a
                        .window()
                        .size()
                        .to_logical(a.window().scale_factor())
                        .height;
                    y <= EDGE_PX || y >= h - EDGE_PX
                }
                _ => true,
            };
            if ok {
                anchor.set((x, y));
                wake(false);
            }
        });
    }
    {
        let wake = wake.clone();
        app.on_key_activity(move |text, shift, ctrl, alt| {
            match CFG.with(|c| c.borrow().keys.clone()).as_str() {
                "none" => {}
                "seek" => {
                    use keymap::Action as A;
                    if matches!(
                        keymap::lookup(&text, shift, ctrl, alt),
                        Some(A::SeekForward | A::SeekBack | A::VolumeUp | A::VolumeDown)
                    ) {
                        wake(true);
                    }
                }
                _ => wake(false),
            }
        });
    }
    {
        let sub_margin = Cell::new(-1i64);
        let hp = player.clone();
        let weak = app.as_weak();
        let last = last.clone();
        let brief = brief.clone();
        let run = Rc::new(move || {
            let Some(a) = weak.upgrade() else { return };
            let cfg = CFG.with(|c| c.borrow().clone());
            let wait = if brief.get() {
                cfg.delay.min(BRIEF)
            } else {
                cfg.delay
            };
            let pb = a.global::<crate::Playback>();
            let can_hide = hideable(
                &cfg,
                pb.get_has_media(),
                pb.get_playing(),
                a.get_fullscreen(),
            );
            let want = should_show(
                &cfg,
                pb.get_has_media(),
                pb.get_playing(),
                a.get_fullscreen(),
                last.get().elapsed(),
                brief.get(),
                crate::viz::audio_only(&hp),
            );
            if a.get_controls_visible() != want {
                a.set_controls_visible(want);
            }
            // Lift subtitles above the bottom bar while it is shown.
            // Same as `show-ui` in ui/app.slint: an open panel, library, drawer or
            // menu keeps the bars up while "Keep shown while a panel or menu is open".
            let ah = a.global::<crate::AutoHide>();
            let ov = a.global::<crate::Overlays>();
            let held = ah.get_keep_panel()
                && (ov.get_library_open()
                    || ov.get_drawer_open()
                    || !a.global::<crate::Menus>().get_menu_kind().is_empty());
            let bar = want || !ah.get_bottom() || ov.get_panel_open() || held;
            let h = a
                .window()
                .size()
                .to_logical(a.window().scale_factor())
                .height;
            if let Some(margin) = sub_margin_y(bar, h) {
                if sub_margin.get() != margin {
                    sub_margin.set(margin);
                    hp.set("sub-margin-y", &margin.to_string());
                }
            }
            TIMER.with(|t| {
                if can_hide && want {
                    let left = wait.saturating_sub(last.get().elapsed());
                    t.start(
                        slint::TimerMode::SingleShot,
                        left.max(Duration::from_millis(1)),
                        reconsider,
                    );
                } else {
                    t.stop();
                }
            });
        });
        RUN.with(|r| *r.borrow_mut() = Some(run));
    }
    reconsider();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sub_margin_waits_for_the_window_size() {
        assert_eq!(sub_margin_y(true, 0.0), None);
        assert_eq!(sub_margin_y(false, 0.0), None);
        assert_eq!(sub_margin_y(true, 1.0), None);
    }

    #[test]
    fn sub_margin_is_clamped_for_tiny_windows() {
        assert_eq!(sub_margin_y(true, 2.0), Some(600));
        assert_eq!(sub_margin_y(true, 40.0), Some(600));
    }

    #[test]
    fn sub_margin_lifts_subtitles_above_the_bar() {
        assert_eq!(sub_margin_y(true, 720.0), Some(94));
        assert_eq!(sub_margin_y(true, 1080.0), Some(70));
    }

    #[test]
    fn sub_margin_is_small_when_the_bar_is_hidden() {
        assert_eq!(sub_margin_y(false, 720.0), Some(22));
        assert_eq!(sub_margin_y(false, 2.0), Some(22));
    }

    #[test]
    fn delay_is_half_seconds_within_range() {
        assert_eq!(delay_secs(2.0), 2.0);
        assert_eq!(delay_secs(0.2), 0.5);
        assert_eq!(delay_secs(0.74), 0.5);
        assert_eq!(delay_secs(0.76), 1.0);
        assert_eq!(delay_secs(99.0), 30.0);
        assert_eq!(delay_secs(0.0), 2.0);
        assert_eq!(delay_secs(f64::NAN), 2.0);
    }

    #[test]
    fn idle_without_media_stays_shown() {
        let cfg = Cfg::default();
        assert!(should_show(
            &cfg,
            false,
            false,
            false,
            Duration::from_secs(10),
            false,
            false
        ));
        assert!(!hideable(&cfg, false, false, false));
    }

    #[test]
    fn playing_hides_after_the_delay() {
        let cfg = Cfg::default();
        assert!(should_show(
            &cfg,
            true,
            true,
            false,
            Duration::from_millis(500),
            false,
            false
        ));
        assert!(!should_show(
            &cfg,
            true,
            true,
            false,
            Duration::from_secs(3),
            false,
            false
        ));
    }

    #[test]
    fn keep_paused_does_not_hide_while_paused() {
        let cfg = Cfg::default();
        assert!(cfg.keep_paused);
        assert!(should_show(
            &cfg,
            true,
            false,
            false,
            Duration::from_secs(10),
            false,
            false
        ));
    }
}
