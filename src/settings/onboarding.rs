//! First-run onboarding dialog.

use super::*;

pub(crate) fn onboarding(app: &AppWindow, cfg: &AppState, save: impl Fn() + 'static) {
    use crate::keymap::Action as A;
    // (label, first key, second key or "") per row. Each key is drawn as its own
    // badge. Labels and keys come from the keymap; the two-way rows name both
    // directions, and Play / pause lists both of its keys.
    let rows: Vec<(&str, &str, &str)> = [
        A::PlayPause,
        A::SeekForward,
        A::VolumeUp,
        A::Fullscreen,
        A::OpenFile,
        A::Shortcuts,
    ]
    .iter()
    .map(|&a| {
        let (label, keys) = crate::keymap::rows_of(&[a])[0];
        match a {
            A::PlayPause => {
                let (first, second) = keys.split_once("  ").unwrap_or((keys, ""));
                (label, first, second)
            }
            A::SeekForward => (
                "Seek (Shift: long skip)",
                crate::keymap::shown(A::SeekBack),
                keys,
            ),
            A::VolumeUp => ("Volume", keys, crate::keymap::shown(A::VolumeDown)),
            _ => (label, keys, ""),
        }
    })
    .collect();
    let settings = app.global::<crate::Settings>();
    settings.set_onboarding_actions(strings(rows.iter().map(|r| r.0)));
    settings.set_onboarding_keys(strings(rows.iter().map(|r| r.1)));
    settings.set_onboarding_keys2(strings(rows.iter().map(|r| r.2)));
    app.global::<crate::Overlays>()
        .set_onboarding_open(!cfg.config().interface.onboarded);
    // The `?` overlay lists the whole keymap.
    let all: Vec<_> = crate::keymap::rows().collect();
    app.global::<crate::Settings>()
        .set_shortcut_actions(strings(all.iter().map(|k| k.0)));
    app.global::<crate::Settings>()
        .set_shortcut_keys(strings(all.iter().map(|k| k.1)));
    let w = app.as_weak();
    let cfg = cfg.clone();
    app.global::<crate::Settings>().on_onboarding_done(move || {
        if let Some(a) = w.upgrade() {
            a.global::<crate::Overlays>().set_onboarding_open(false);
        }
        cfg.update(move |c| c.interface.onboarded = true);
        save();
    });
}
