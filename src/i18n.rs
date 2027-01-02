use std::borrow::Cow;
use std::cell::RefCell;
use std::fmt::{Display, Write as _};
use std::sync::atomic::{AtomicUsize, Ordering};

#[allow(dead_code)]
mod catalog {
    include!(concat!(env!("OUT_DIR"), "/i18n_catalog.rs"));
}

pub use catalog::{LangInfo, LANGUAGES};

static ACTIVE_LOCALE: AtomicUsize = AtomicUsize::new(0);

#[cfg(test)]
thread_local! {
    static TEST_LOCALE: std::cell::Cell<Option<usize>> = const { std::cell::Cell::new(None) };
}

#[cfg(test)]
fn active_locale() -> usize {
    TEST_LOCALE
        .with(|c| c.get())
        .unwrap_or_else(|| ACTIVE_LOCALE.load(Ordering::Relaxed))
}

#[cfg(not(test))]
fn active_locale() -> usize {
    ACTIVE_LOCALE.load(Ordering::Relaxed)
}

pub type RefreshHook = fn();

thread_local! {
    static REFRESH_HOOKS: RefCell<Vec<RefreshHook>> = const { RefCell::new(Vec::new()) };
}

/// Registers a zero-argument hook invoked by [`apply`] after the active locale changes.
/// Duplicate registrations of the same function pointer are ignored.
pub fn register_refresh_hook(hook: RefreshHook) {
    REFRESH_HOOKS.with(|hooks| {
        let mut hooks = hooks.borrow_mut();
        if !hooks.iter().any(|&h| h as usize == hook as usize) {
            hooks.push(hook);
        }
    });
}

fn run_refresh_hooks() {
    let hooks: Vec<RefreshHook> = REFRESH_HOOKS.with(|h| h.borrow().clone());
    for hook in hooks {
        hook();
    }
}

fn apply_locale_transition(spec: &str, update_ui: impl FnOnce()) {
    set_active_spec(spec);
    update_ui();
    run_refresh_hooks();
}

/// Switches the active locale, updates Slint's bundled translations, notifies plugins,
/// rebuilds Settings categories and rows, and invokes all registered module refresh hooks.
pub fn apply(app: &crate::AppWindow, player: &crate::player::Player, spec: &str) {
    use slint::ComponentHandle;
    apply_locale_transition(spec, || {
        crate::plugins::refresh_locale(player);
        app.global::<crate::Settings>()
            .set_categories(slint::ModelRc::new(slint::VecModel::from(
                crate::settings::category_names(),
            )));
        crate::settings::refresh_ui_locale();
    });
}

/// Initializes the active locale from `VIVI_LANG` (if non-empty) or `cfg.general.language`,
/// and notifies Slint of the selected bundled translation.
pub fn init(cfg: &crate::config::Config) {
    let env_lang = std::env::var("VIVI_LANG").ok();
    let spec = resolve_init_spec(env_lang.as_deref(), &cfg.general.language);
    set_active_spec(spec);
}

fn resolve_init_spec<'a>(env_lang: Option<&'a str>, cfg_lang: &'a str) -> &'a str {
    env_lang
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(cfg_lang)
}

/// Updates the active locale index and selects Slint's bundled translation directory.
/// Errors from `slint::select_bundled_translation` are logged only when `VIVI_LOG` is set.
pub fn set_active_spec(spec: &str) -> &'static LangInfo {
    let sys = if normalize_config_lang(spec) == "system" {
        sys_locale::get_locale()
    } else {
        None
    };
    let idx = resolve_locale(spec, sys.as_deref());
    #[cfg(test)]
    TEST_LOCALE.with(|c| c.set(Some(idx)));
    #[cfg(not(test))]
    ACTIVE_LOCALE.store(idx, Ordering::Relaxed);
    let lang = LANGUAGES.get(idx).unwrap_or(&LANGUAGES[0]);
    if let Err(e) = slint::select_bundled_translation(lang.po_dir) {
        if std::env::var_os("VIVI_LOG").is_some() {
            eprintln!(
                "vivi: i18n select_bundled_translation({:?}) failed: {e}",
                lang.po_dir
            );
        }
    }
    lang
}

/// Normalizes a persisted config language value (`""`, `"English"`, `"system"` -> `"system"`,
/// `_` -> `-`, canonical casing for known `LANGUAGES`).
pub fn normalize_config_lang(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.eq_ignore_ascii_case("system")
        || trimmed.eq_ignore_ascii_case("English")
    {
        return "system".to_string();
    }
    let normalized = trimmed.replace('_', "-");
    if let Some(lang) = LANGUAGES
        .iter()
        .find(|l| l.id.eq_ignore_ascii_case(&normalized))
    {
        lang.id.to_string()
    } else {
        normalized
    }
}

/// Resolves a configured language spec (and optional OS locale) to an index into [`LANGUAGES`].
/// Always falls back to `0` (`en`) when unmatched.
pub fn resolve_locale(spec: &str, system_locale: Option<&str>) -> usize {
    let normalized = normalize_config_lang(spec);
    if normalized == "system" {
        return system_locale.and_then(match_locale_tag).unwrap_or(0);
    }
    match_locale_tag(&normalized).unwrap_or(0)
}

fn find_exact_id(id: &str) -> Option<usize> {
    LANGUAGES
        .iter()
        .position(|lang| lang.id.eq_ignore_ascii_case(id))
}

fn match_locale_tag(raw: &str) -> Option<usize> {
    let base = raw
        .trim()
        .split(['.', '@'])
        .next()
        .unwrap_or_default()
        .replace('_', "-");
    if base.is_empty() {
        return None;
    }
    if let Some(idx) = find_exact_id(&base) {
        return Some(idx);
    }
    let lower = base.to_ascii_lowercase();
    let parts: Vec<&str> = lower.split('-').filter(|p| !p.is_empty()).collect();
    let primary = *parts.first()?;

    // Chinese script/region fallback: never map Traditional Chinese to zh-CN
    // (or Simplified Chinese to zh-TW) by stripping the script subtag first.
    if primary == "zh" {
        let script = parts.get(1).copied().filter(|s| s.len() == 4);
        let region = parts
            .iter()
            .skip(1)
            .copied()
            .find(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic()));
        return match (script, region) {
            (Some("hans"), _) => find_exact_id("zh-CN"),
            (Some("hant"), _) => find_exact_id("zh-TW"),
            (_, Some("cn" | "sg")) => find_exact_id("zh-CN"),
            (_, Some("tw" | "hk" | "mo")) => find_exact_id("zh-TW"),
            (None, None) if parts.len() == 1 => find_exact_id("zh-CN"),
            _ => None,
        };
    }

    // Strip script subtag (e.g. sr-Latn-RS -> sr-RS) when present.
    if parts.len() >= 3 && parts[1].len() == 4 {
        let lang_region = format!("{primary}-{}", parts[2]);
        if let Some(idx) = find_exact_id(&lang_region) {
            return Some(idx);
        }
    }

    find_exact_id(primary)
}

pub fn current() -> &'static LangInfo {
    let idx = active_locale();
    LANGUAGES.get(idx).unwrap_or(&LANGUAGES[0])
}

pub fn current_bcp47() -> &'static str {
    current().id
}

pub fn tr(msgid: &'static str) -> &'static str {
    tr_ctx("", msgid)
}

pub fn tr_ctx(ctx: &'static str, msgid: &'static str) -> &'static str {
    let locale = active_locale();
    if locale == 0 {
        return msgid;
    }
    catalog::lookup(locale, ctx, msgid).unwrap_or(msgid)
}

pub fn tr_n(singular: &'static str, plural: &'static str, n: u64) -> String {
    tr_n_ctx("", singular, plural, n)
}

#[allow(dead_code)]
pub fn tr_n_ctx(ctx: &'static str, singular: &'static str, plural: &'static str, n: u64) -> String {
    let locale = active_locale();
    let fallback = if n == 1 { singular } else { plural };
    let template = if locale == 0 {
        fallback
    } else {
        catalog::lookup_plural(locale, ctx, singular, n).unwrap_or(fallback)
    };
    let n_str = n.to_string();
    format_template(template, &[("n", &n_str)])
}

pub fn tr_fmt(msgid: &'static str, args: &[(&str, &dyn Display)]) -> String {
    format_template(tr(msgid), args)
}

#[allow(dead_code)]
pub fn tr_fmt_ctx(ctx: &'static str, msgid: &'static str, args: &[(&str, &dyn Display)]) -> String {
    format_template(tr_ctx(ctx, msgid), args)
}

pub fn tr1(msgid: &'static str, arg: impl Display) -> String {
    format_single(tr(msgid), &arg)
}

pub fn tr_dyn(s: &str) -> Cow<'_, str> {
    let locale = active_locale();
    if locale == 0 {
        return Cow::Borrowed(s);
    }
    match catalog::lookup(locale, "", s) {
        Some(translated) => Cow::Borrowed(translated),
        None => Cow::Borrowed(s),
    }
}

/// Whether `label` is `msgid` itself or its translation in any bundled locale.
/// Lets host logic recognize a canonical English label even when an external plugin
/// sent the localized text (for example a dialog's secondary button).
pub fn is_msgid_or_translation(label: &str, msgid: &str) -> bool {
    label == msgid
        || (1..LANGUAGES.len()).any(|locale| catalog::lookup(locale, "", msgid) == Some(label))
}

/// Compile-time no-op marker for canonical English strings stored in static tables
/// or manifests so `vivi-i18n extract` picks them up while UI projections call [`tr_dyn`].
pub const fn tr_mark(s: &'static str) -> &'static str {
    s
}

fn format_with(template: &str, mut write_arg: impl FnMut(&str, &mut String) -> bool) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after_open = &rest[open + 1..];
        let Some(close) = after_open.find('}') else {
            out.push_str(&rest[open..]);
            return out;
        };
        let key = &after_open[..close];
        if let Some(nested) = key.find('{') {
            out.push('{');
            out.push_str(&key[..nested]);
            rest = &after_open[nested..];
            continue;
        }
        if !write_arg(key, &mut out) {
            out.push('{');
            out.push_str(key);
            out.push('}');
        }
        rest = &after_open[close + 1..];
    }
    out.push_str(rest);
    out
}

fn format_template(template: &str, args: &[(&str, &dyn Display)]) -> String {
    format_with(template, |key, out| {
        let Some((_, val)) = args.iter().find(|(k, _)| *k == key) else {
            return false;
        };
        let _ = write!(out, "{val}");
        true
    })
}

fn format_single(template: &str, arg: &dyn Display) -> String {
    format_with(template, |key, out| {
        if key.is_empty() || key == "0" {
            let _ = write!(out, "{arg}");
            true
        } else {
            false
        }
    })
}

#[cfg(test)]
pub(crate) struct TestLocaleGuard {
    prev: Option<usize>,
}

#[cfg(test)]
impl TestLocaleGuard {
    pub(crate) fn set(spec: &str) -> Self {
        let prev = TEST_LOCALE.with(|c| c.get());
        set_active_spec(spec);
        Self { prev }
    }
}

#[cfg(test)]
impl Drop for TestLocaleGuard {
    fn drop(&mut self) {
        TEST_LOCALE.with(|c| c.set(self.prev));
        let idx = self.prev.unwrap_or(0);
        let _ = slint::select_bundled_translation(LANGUAGES[idx].po_dir);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brazilian_portuguese_resolves_and_translates() {
        let idx = resolve_locale("system", Some("pt_BR.UTF-8"));
        assert_eq!(LANGUAGES[idx].id, "pt-BR");
        assert_eq!(resolve_locale("pt_BR", None), idx);

        let _guard = TestLocaleGuard::set("pt-BR");
        assert_eq!(tr("Settings"), "Configurações");
        assert_eq!(tr_n("{n} video", "{n} videos", 1), "1 vídeo");
        assert_eq!(tr_n("{n} video", "{n} videos", 2), "2 vídeos");
    }

    #[test]
    fn turkish_resolves_and_translates() {
        let idx = resolve_locale("system", Some("tr_TR.UTF-8"));
        assert_eq!(LANGUAGES[idx].id, "tr");
        assert_eq!(LANGUAGES[idx].autonym, "Türkçe");
        assert_eq!(resolve_locale("tr", None), idx);
        assert_eq!(resolve_locale("tr-TR", None), idx);

        let _guard = TestLocaleGuard::set("tr");
        assert_eq!(tr("Settings"), "Ayarlar");
        assert_eq!(tr("Search"), "Ara");
        assert_eq!(tr_n("{n} video", "{n} videos", 1), "1 video");
        assert_eq!(tr_n("{n} video", "{n} videos", 2), "2 video");
    }

    #[test]
    fn vietnamese_resolves_and_translates() {
        let idx = resolve_locale("system", Some("vi_VN.UTF-8"));
        assert_eq!(LANGUAGES[idx].id, "vi");
        assert_eq!(LANGUAGES[idx].autonym, "Tiếng Việt");
        assert_eq!(resolve_locale("vi", None), idx);
        assert_eq!(resolve_locale("vi-VN", None), idx);

        let _guard = TestLocaleGuard::set("vi");
        assert_eq!(tr("Settings"), "Cài đặt");
        assert_eq!(tr("Search"), "Tìm kiếm");
        assert_eq!(tr_n("{n} video", "{n} videos", 1), "1 video");
        assert_eq!(tr_n("{n} video", "{n} videos", 2), "2 video");
    }

    #[test]
    fn resolve_locale_handles_system_variants_and_fallbacks() {
        assert_eq!(LANGUAGES[resolve_locale("en", Some("zh-CN"))].id, "en");
        assert_eq!(LANGUAGES[resolve_locale("zh-CN", None)].id, "zh-CN");
        assert_eq!(LANGUAGES[resolve_locale("zh_CN", None)].id, "zh-CN");
        assert_eq!(
            LANGUAGES[resolve_locale("system", Some("zh-Hans-CN"))].id,
            "zh-CN"
        );
        assert_eq!(
            LANGUAGES[resolve_locale("system", Some("zh_CN.UTF-8"))].id,
            "zh-CN"
        );
        assert_eq!(
            LANGUAGES[resolve_locale("system", Some("zh-SG"))].id,
            "zh-CN"
        );
        assert_eq!(
            LANGUAGES[resolve_locale("system", Some("zh-Hant-TW"))].id,
            "en"
        );
        assert_eq!(
            LANGUAGES[resolve_locale("system", Some("zh-Hant-CN"))].id,
            "en"
        );
        assert_eq!(
            LANGUAGES[resolve_locale("system", Some("zh-Hant-SG"))].id,
            "en"
        );
        assert_eq!(LANGUAGES[resolve_locale("system", Some("zh-yue"))].id, "en");
        assert_eq!(LANGUAGES[resolve_locale("system", Some("zh"))].id, "zh-CN");
        assert_eq!(LANGUAGES[resolve_locale("system", Some("fr-FR"))].id, "en");
        assert_eq!(LANGUAGES[resolve_locale("uk", None)].id, "uk");
        assert_eq!(LANGUAGES[resolve_locale("system", Some("uk-UA"))].id, "uk");
        assert_eq!(
            LANGUAGES[resolve_locale("system", Some("uk_UA.UTF-8"))].id,
            "uk"
        );
        assert_eq!(LANGUAGES[resolve_locale("unknown-XX", None)].id, "en");
        assert_eq!(
            LANGUAGES[resolve_locale("unknown-XX", Some("zh-CN"))].id,
            "en"
        );
        assert_eq!(
            LANGUAGES[resolve_locale("English", Some("zh-CN"))].id,
            "zh-CN"
        );
        assert_eq!(LANGUAGES[resolve_locale("", Some("zh-CN"))].id, "zh-CN");
    }

    #[test]
    fn normalize_config_lang_maps_legacy_english_to_system() {
        assert_eq!(normalize_config_lang("English"), "system");
        assert_eq!(normalize_config_lang(""), "system");
        assert_eq!(normalize_config_lang("system"), "system");
        assert_eq!(normalize_config_lang("en"), "en");
        assert_eq!(normalize_config_lang("zh_CN"), "zh-CN");
    }

    #[test]
    fn format_template_reorders_and_avoids_double_substitution() {
        // Literal "{b}" inside value of "a" must not be replaced by arg "b".
        let out = format_template("{b} — {a}", &[("a", &"{b}"), ("b", &"FIRST")]);
        assert_eq!(out, "FIRST — {b}");
        let out1 = format_single("Open {} now", &"file_{}.mkv");
        assert_eq!(out1, "Open file_{}.mkv now");
        assert_eq!(format_single("{0} ({0})", &"x_{0}"), "x_{0} (x_{0})");
        assert_eq!(
            format_template("{unknown} {a}", &[("a", &"ok")]),
            "{unknown} ok"
        );
        assert_eq!(
            format_template("unclosed {a", &[("a", &"ok")]),
            "unclosed {a"
        );
        assert_eq!(format_template("{bad {a}", &[("a", &"ok")]), "{bad ok");
    }

    #[test]
    fn resolve_init_spec_prefers_non_empty_env_override() {
        assert_eq!(resolve_init_spec(Some("en"), "zh-CN"), "en");
        assert_eq!(resolve_init_spec(Some(" zh-CN "), "en"), "zh-CN");
        assert_eq!(resolve_init_spec(Some(""), "zh-CN"), "zh-CN");
        assert_eq!(resolve_init_spec(Some("   "), "zh-CN"), "zh-CN");
        assert_eq!(resolve_init_spec(None, "zh-CN"), "zh-CN");
    }

    #[test]
    fn runtime_lookup_uses_compiled_catalog_and_falls_back_to_english() {
        let _restore = TestLocaleGuard::set("zh-CN");
        assert_eq!(current_bcp47(), "zh-CN");
        assert_eq!(tr("System default"), "跟随系统");
        assert_eq!(tr_dyn("System default"), "跟随系统");
        assert_eq!(tr_mark("System default"), "System default");
        assert_eq!(tr("Untranslated sentinel"), "Untranslated sentinel");
        assert_eq!(tr_ctx("other-ctx", "System default"), "System default");
        assert_eq!(tr_n("{n} item", "{n} items", 1), "1 项");
        assert_eq!(tr_n("{n} item", "{n} items", 3), "3 项");
        assert_eq!(tr_n("{n} sentinel", "{n} sentinels", 1), "1 sentinel");
        assert_eq!(tr_n("{n} sentinel", "{n} sentinels", 3), "3 sentinels");
        assert_eq!(tr_n_ctx("ctx", "{n} file", "{n} files", 2), "2 files");
        assert_eq!(
            tr_fmt("{b} / {a}", &[("a", &"{b}"), ("b", &"B")]),
            "B / {b}"
        );
        assert_eq!(
            tr_fmt_ctx("ctx", "{b} / {a}", &[("a", &"{b}"), ("b", &"B")]),
            "B / {b}"
        );
        assert_eq!(tr1("Open {}", "a_{}.mp4"), "打开 a_{}.mp4");
        assert_eq!(tr1("Sentinel {}", "a_{}.mp4"), "Sentinel a_{}.mp4");

        assert_eq!(set_active_spec("en").id, "en");
        assert_eq!(current_bcp47(), "en");
        assert_eq!(tr("System default"), "System default");
        assert_eq!(tr_dyn("System default"), "System default");
    }

    #[test]
    fn apply_updates_active_locale_and_invokes_registered_refresh_hooks() {
        let _restore = TestLocaleGuard::set("en");
        static EVENTS: std::sync::Mutex<Vec<(&'static str, &'static str)>> =
            std::sync::Mutex::new(Vec::new());
        fn hook_a() {
            EVENTS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(("a", current_bcp47()));
        }
        fn hook_b() {
            EVENTS
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(("b", current_bcp47()));
        }

        let prev_hooks = REFRESH_HOOKS.with(|h| std::mem::take(&mut *h.borrow_mut()));
        EVENTS.lock().unwrap_or_else(|e| e.into_inner()).clear();

        register_refresh_hook(hook_a);
        register_refresh_hook(hook_b);
        register_refresh_hook(hook_a); // duplicate must be ignored

        apply_locale_transition("en", || {});
        assert_eq!(current_bcp47(), "en");
        apply_locale_transition("zh-CN", || {});
        assert_eq!(current_bcp47(), "zh-CN");
        apply_locale_transition("en", || {});
        assert_eq!(current_bcp47(), "en");

        let got = EVENTS.lock().unwrap_or_else(|e| e.into_inner()).clone();
        REFRESH_HOOKS.with(|h| *h.borrow_mut() = prev_hooks);

        assert_eq!(
            got,
            vec![
                ("a", "en"),
                ("b", "en"),
                ("a", "zh-CN"),
                ("b", "zh-CN"),
                ("a", "en"),
                ("b", "en"),
            ]
        );
    }
}
