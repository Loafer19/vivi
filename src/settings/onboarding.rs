//! First-run onboarding dialog.

use super::*;

thread_local! {
    static LOCALE_APP: RefCell<Option<slint::Weak<AppWindow>>> = const { RefCell::new(None) };
}

fn push_onboarding_labels(app: &AppWindow) {
    use crate::keymap::Action as A;
    // (label, first key, second key or "") per row. Each key is drawn as its own
    // badge. Labels and keys come from the keymap; the two-way rows name both
    // directions, and Play / pause lists both of its keys.
    let rows: Vec<(std::borrow::Cow<'_, str>, &str, &str)> = [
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
                (i18n::tr_dyn(label), first, second)
            }
            A::SeekForward => (
                i18n::tr("Seek (Shift: long skip)").into(),
                crate::keymap::shown(A::SeekBack),
                keys,
            ),
            A::VolumeUp => (
                i18n::tr("Volume").into(),
                keys,
                crate::keymap::shown(A::VolumeDown),
            ),
            _ => (i18n::tr_dyn(label), keys, ""),
        }
    })
    .collect();
    let settings = app.global::<crate::Settings>();
    settings.set_onboarding_actions(strings(rows.iter().map(|r| r.0.as_ref())));
    settings.set_onboarding_keys(strings(rows.iter().map(|r| r.1)));
    settings.set_onboarding_keys2(strings(rows.iter().map(|r| r.2)));
    // The `?` overlay lists the whole keymap, followed by enabled plugin shortcuts (#147).
    let mut actions: Vec<String> = crate::keymap::rows()
        .map(|k| i18n::tr_dyn(k.0).into_owned())
        .collect();
    let mut keys: Vec<String> = crate::keymap::rows().map(|k| k.1.to_string()).collect();
    for ps in crate::plugins::plugin_shortcuts_active() {
        if !ps.shortcut.is_empty() {
            actions.push(ps.label);
            keys.push(ps.shortcut);
        }
    }
    settings.set_shortcut_actions(strings(actions));
    settings.set_shortcut_keys(strings(keys));
}

fn refresh_locale() {
    if let Some(a) = LOCALE_APP.with(|s| s.borrow().as_ref().and_then(|w| w.upgrade())) {
        push_onboarding_labels(&a);
    }
}

/// Re-populate the `?` shortcuts overlay (called when plugins load or a shortcut is rebound).
pub(crate) fn refresh_shortcuts() {
    refresh_locale();
}

pub(crate) fn onboarding(app: &AppWindow, cfg: &AppState, save: impl Fn() + 'static) {
    push_onboarding_labels(app);
    LOCALE_APP.with(|s| *s.borrow_mut() = Some(app.as_weak()));
    i18n::register_refresh_hook(refresh_locale);
    app.global::<crate::Overlays>()
        .set_onboarding_open(!cfg.config().interface.onboarded);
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
