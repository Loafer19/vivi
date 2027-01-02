//! Host services for downloadable plugins (packages, mpv Lua/JS scripts).
//!
//! Scripts cannot draw Slint, so Vivi draws for them. A package sends
//! `script-message <name> <id> …` broadcasts and gets the user's answers back as
//! `script-message-to <script> vivi-ui <json>`:
//!
//! * `vivi-dialog <id> <json>`: open / update the shared music dialog (rows with covers,
//!   list / grid, sources, chips, filters, details, actions, paging) owned by `id`.
//! * `vivi-dialog-close <id>`.
//! * `vivi-confirm <id> <key> <json>`: a warning / confirm dialog; the answer comes back
//!   as the `confirm` event with `[key, "yes" | "no"]`.
//! * `vivi-media-meta <id> <json>`: title / artist / album / cover of URLs the package
//!   queued; Vivi shows them on the now-playing card (and as the cover in Recent).
//! * `vivi-protect <id> <path>` / `vivi-wipe <id> <path>`: make a file in the package's
//!   own data folder private (0600) or overwrite and delete it (credentials).
//!
//! * `vivi-content <id> [surface] <json>` / `vivi-content-clear`: live content of the
//!   package's Home widget and drawer tab ([`super::content`]); `vivi-drawer <id>` opens
//!   the side drawer on its tab ([`crate::drawer::request`]).
//!
//! What this host offers is published as [`API_KEY`] (integer [`API_VERSION`]) and
//! [`FEATURES_KEY`] (space-separated [`FEATURES`]), so packages need not guess from
//! unrelated flags. Older Vivi leaves both unset.
//!
//! Covers are http(s) URLs or local paths; Vivi downloads them into its image cache
//! (`plugin-covers`) and decodes them at row / tile size. Packages that never send these
//! messages are unaffected. See docs/dev/plugins-architecture.md ("Host API for packages").

use serde::Deserialize;
use slint::{ComponentHandle, Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// `user-data/vivi/host-api`: the integer [`API_VERSION`] while this host API exists.
pub const API_KEY: &str = "user-data/vivi/host-api";
/// Version of the package host API (1: issue #83, the first build that sets it).
pub const API_VERSION: i64 = 1;
/// `user-data/vivi/host-features`: [`FEATURES`] joined with spaces.
pub const FEATURES_KEY: &str = "user-data/vivi/host-features";
/// `user-data/vivi/locale`: active BCP-47 locale tag (e.g. `"en"`, `"zh-CN"`).
pub const LOCALE_KEY: &str = "user-data/vivi/locale";
/// Host features a package can rely on when listed:
/// * `dialog`: `vivi-dialog` / `vivi-dialog-close` (the shared plugin dialog),
/// * `confirm`: `vivi-confirm`,
/// * `media-meta`: `vivi-media-meta`,
/// * `contributions`: manifest `[[contributes]]` points (Home widget, drawer tab, …),
/// * `content`: `vivi-content` / `vivi-content-clear` (live Home widget and drawer tab),
/// * `drawer`: `vivi-drawer <id> [open|close|toggle]`,
/// * `bars`: the `bar` field on content rows and dialog rows (a native bar),
/// * `info-dialog`: `info_only` dialogs (no search box, no per-row play / queue),
/// * `indicators`: `vivi-indicator` / `vivi-indicator-clear` (top-bar status chips),
/// * `sleep`: `vivi-sleep <spec>` (the shared sleep timer, state in `user-data/vivi/sleep`),
/// * `menu-when`: `when` / `when_source` / `hidden` on player-menu contributions and
///   `vivi-menu <id> [command] show|hide` (#93),
/// * `plugin-shortcuts`: Vivi registers `shortcut` on `palette.command` app-wide, including user rebindings (#147),
/// * `locale`: [`LOCALE_KEY`] (`user-data/vivi/locale`) reflects the active BCP-47 locale
///   at startup and on live language switches.
pub const FEATURES: [&str; 13] = [
    "dialog",
    "confirm",
    "media-meta",
    "contributions",
    "content",
    "drawer",
    "bars",
    "info-dialog",
    "indicators",
    "sleep",
    "menu-when",
    "locale",
    "plugin-shortcuts",
];

/// [`FEATURES`] as published in [`FEATURES_KEY`].
pub fn features() -> String {
    FEATURES.join(" ")
}

/// One result row (`rows` of [`DialogUpdate`]).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Row {
    pub title: String,
    pub sub: String,
    /// Small badge on the row / tile ("Song", "Album", a source name).
    pub badge: String,
    /// Outlined chip after the badge ("♥ Liked", a licence); hidden when empty.
    pub chip: String,
    /// The chip in the success colour.
    pub chip_ok: bool,
    pub dur: String,
    /// Cover: http(s) URL or local path.
    pub cover: String,
    /// The row's download button is enabled.
    pub dl: bool,
    /// Already downloaded (offline): a check mark on the tile / row.
    pub saved: bool,
    pub selected: bool,
    /// A native bar (0–1) under the title in place of `sub` (stats, levels).
    pub bar: Option<f64>,
}

/// A dialog filter dropdown.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Filter {
    pub name: String,
    pub options: Vec<String>,
    pub value: String,
}

/// `vivi-dialog` payload: every field is optional; only the given ones change.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct DialogUpdate {
    /// Open the dialog (and take it over from its current owner).
    pub open: bool,
    pub title: Option<String>,
    pub placeholder: Option<String>,
    pub search_label: Option<String>,
    pub query: Option<String>,
    pub sources: Option<Vec<String>>,
    pub source: Option<String>,
    pub chips: Option<Vec<String>>,
    pub chip: Option<String>,
    pub actions: Option<Vec<String>>,
    pub filters: Option<Vec<Filter>>,
    pub rows: Option<Vec<Row>>,
    pub status: Option<String>,
    pub busy: Option<bool>,
    pub detail: Option<String>,
    /// Large cover above the detail text (http(s) URL or local path); "" hides it.
    /// A `detail` without it hides the cover too.
    pub detail_cover: Option<String>,
    pub primary: Option<String>,
    pub secondary: Option<String>,
    pub has_more: Option<bool>,
    /// Offer the list / grid toggle.
    pub grid_toggle: Option<bool>,
    /// Show cover tiles instead of rows.
    pub grid: Option<bool>,
    /// Text the *Copy* action puts on the clipboard.
    pub copy: Option<String>,
    /// Read-only dialog (statistics, reports): no search box, no per-row play / queue /
    /// download buttons, double click and Enter only select. Reset when another plugin
    /// takes the dialog over.
    pub info_only: Option<bool>,
}

/// `vivi-confirm` payload.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Confirm {
    pub title: String,
    pub heading: String,
    pub text: String,
    pub ok: String,
}

/// `vivi-media-meta` payload: one URL or `{"items": [...]}`.
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
#[serde(default)]
pub struct Meta {
    pub url: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover: String,
    /// First part of the card's info line (e.g. the service name).
    pub info: String,
    /// Optional, for `user-data/vivi/now-playing` (`crate::nowplaying`): album artist,
    /// MusicBrainz recording id, length in seconds, kind (`music` / `video` / `podcast`
    /// / `stream`) and service name (else `info`).
    pub album_artist: String,
    pub mbid: String,
    pub duration: f64,
    pub kind: String,
    pub service: String,
    pub items: Vec<Meta>,
}

/// Most URLs remembered for the now-playing card.
const META_MAX: usize = 5000;

#[derive(Default)]
struct Host {
    /// Packages that opened a dialog / confirm this run (their UI events are forwarded).
    owners: HashSet<String>,
    rows: Vec<Row>,
    grid: bool,
    /// The dialog's row model, updated in place (a new model would rebuild every delegate).
    model: Option<Rc<VecModel<crate::FmRow>>>,
    /// Covers being decoded (url, size): asked once, not again on every refresh.
    decoding: HashSet<(String, u32)>,
    /// A coalesced [`refresh_rows`] is scheduled.
    refresh_queued: bool,
    asked: HashSet<String>,
    /// Downloaded cover files by URL.
    files: HashMap<String, PathBuf>,
    meta: HashMap<String, (String, Meta)>,
    np_url: String,
    /// `nowplaying::current_id` the card shows (-1: the package's own metadata).
    np_id: i64,
    /// Cover URL of the card.
    np_cover: String,
    np_shown: bool,
    /// Cover of the detail pane (`detail_cover`).
    detail_cover: String,
    timer: Option<slint::Timer>,
}

thread_local! {
    static HOST: RefCell<Host> = RefCell::new(Host::default());
}

/// Whether a package described `url` with `vivi-media-meta` (its now-playing card is
/// drawn here, not by Network Streams).
pub fn has_meta(url: &str) -> bool {
    HOST.with(|h| h.borrow().meta.contains_key(url))
}

/// The package metadata of `url` (package id, metadata), if one sent it.
pub fn meta_for(url: &str) -> Option<(String, Meta)> {
    HOST.with(|h| h.borrow().meta.get(url).cloned())
}

/// Whether package `id` owns host UI this run (its dialog callbacks are forwarded).
pub fn owns(id: &str) -> bool {
    HOST.with(|h| h.borrow().owners.contains(id))
}

/// The cached cover file of `url` (Recent / library rows), if already downloaded.
pub fn cached_cover(url: &str) -> Option<PathBuf> {
    if url.is_empty() {
        return None;
    }
    super::network_streams::cached_with_ext(&cover_dir(), url, &["jpg", "png"])
}

fn cover_dir() -> PathBuf {
    crate::store::cache_dir().join("plugin-covers")
}

fn cover_base(url: &str) -> PathBuf {
    cover_dir().join(super::network_streams::hash_name(url))
}

/// Download `url` into the cover cache (local paths are used as they are). Blocking: call
/// it from a worker thread.
pub fn fetch_cover(url: &str) -> Option<PathBuf> {
    if let Some(p) = url
        .strip_prefix("file://")
        .or(url.starts_with('/').then_some(url))
    {
        let p = PathBuf::from(p);
        return p.is_file().then_some(p);
    }
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return None;
    }
    if let Some(p) = cached_cover(url) {
        return Some(p);
    }
    let base = cover_base(url);
    if super::network_streams::hashed_file(&cover_dir(), url, |h| format!("{h}.none")).is_file() {
        return None;
    }
    std::fs::create_dir_all(cover_dir()).ok()?;
    let b = super::web::get_bytes(url, 4 * 1024 * 1024).ok().flatten();
    let ext = match b.as_deref() {
        Some([0x89, b'P', b'N', b'G', ..]) => "png",
        Some([0xFF, 0xD8, ..]) => "jpg",
        Some(w @ [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..]) => {
            return store_webp(&base, w, url);
        }
        _ => {
            let _ = std::fs::write(base.with_extension("none"), b"");
            return None;
        }
    };
    let p = base.with_extension(ext);
    std::fs::write(&p, b?).ok()?;
    Some(p)
}

/// A WebP cover re-encoded as PNG next to `base` (the cache only keeps PNG / JPEG). One
/// that does not decode is logged (the site only, not the URL: it may carry a token) and
/// marked `.none`, so it is not fetched and decoded again.
fn store_webp(base: &Path, b: &[u8], url: &str) -> Option<PathBuf> {
    let p = base.with_extension("png");
    let tmp = base.with_extension("tmp");
    match image::load_from_memory_with_format(b, image::ImageFormat::WebP) {
        Ok(img) => {
            img.save_with_format(&tmp, image::ImageFormat::Png).ok()?;
            std::fs::rename(&tmp, &p).ok()?;
            Some(p)
        }
        Err(e) => {
            eprintln!("vivi: cover from {}: WebP not decoded: {e}", url_host(url));
            let _ = std::fs::write(base.with_extension("none"), b"");
            None
        }
    }
}

/// The host of an http(s) URL, without user info, port, path or query (for logs).
fn url_host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = auth.rsplit_once('@').map_or(auth, |(_, h)| h);
    host.split(':').next().unwrap_or("")
}

/// Fetch the covers of `urls` on worker threads, then decode them in the image cache.
fn want_covers(urls: Vec<String>) {
    let urls: Vec<String> = HOST.with(|h| {
        let mut h = h.borrow_mut();
        urls.into_iter()
            .filter(|u| !u.is_empty() && h.asked.insert(u.clone()))
            .collect()
    });
    if urls.is_empty() {
        return;
    }
    let chunk = urls.len().div_ceil(4).max(1);
    for part in urls.chunks(chunk) {
        let part = part.to_vec();
        std::thread::spawn(move || {
            for u in part {
                let Some(p) = fetch_cover(&u) else { continue };
                let _ = slint::invoke_from_event_loop(move || {
                    HOST.with(|h| h.borrow_mut().files.insert(u, p));
                    schedule_refresh();
                });
            }
        });
    }
}

/// One [`refresh_rows`] (and now-playing cover) for any number of covers that arrived
/// within a frame or two. Calling it per cover rebuilt every row per decoded cover, and
/// each rebuild asked again for every cover still decoding: with ~1000 rows that never
/// finished (100% CPU, gigabytes of queued callbacks).
fn schedule_refresh() {
    let first = HOST.with(|h| !std::mem::replace(&mut h.borrow_mut().refresh_queued, true));
    if first {
        slint::Timer::single_shot(std::time::Duration::from_millis(40), || {
            HOST.with(|h| h.borrow_mut().refresh_queued = false);
            refresh_rows();
            refresh_np_cover();
            refresh_detail_cover();
        });
    }
}

/// A decoded cover of `url` at `size` px from the image cache (its byte budget bounds
/// memory), requesting the decode once when missing.
fn cover(url: &str, size: u32) -> Option<slint::Image> {
    let k = (url.to_string(), size);
    let (file, busy) = HOST.with(|h| {
        let h = h.borrow();
        (h.files.get(url).cloned(), h.decoding.contains(&k))
    });
    let file = file?;
    if busy {
        return None;
    }
    let k2 = k.clone();
    let now = crate::images::get(&file, size, move |_| {
        HOST.with(|h| h.borrow_mut().decoding.remove(&k2));
        schedule_refresh();
    });
    if now.is_none() {
        HOST.with(|h| h.borrow_mut().decoding.insert(k));
    }
    now
}

/// Rows whose covers are decoded: the visible window plus one window before and after.
fn cover_range(first: i32, count: i32, len: usize) -> std::ops::Range<usize> {
    let count = count.max(1) as usize;
    let first = first.max(0) as usize;
    let lo = first.saturating_sub(count);
    let hi = (first + 2 * count).min(len);
    lo.min(hi)..hi
}

fn app() -> Option<crate::AppWindow> {
    super::with(|r| r.app.upgrade()).flatten()
}

fn strings(v: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(
        v.iter()
            .map(|s| s.as_str().into())
            .collect::<Vec<SharedString>>(),
    ))
}

const COPY_CREDIT_ACTION: &str = "Copy credit";

fn default_action_ids(actions: &[String]) -> (Vec<String>, String) {
    let ids = actions.to_vec();
    let copy_id = if actions.iter().any(|a| a == COPY_CREDIT_ACTION) {
        COPY_CREDIT_ACTION.to_string()
    } else {
        String::new()
    };
    (ids, copy_id)
}

fn compute_secondary_enabled(
    secondary: &str,
    selected: i32,
    detail: &str,
    results_len: usize,
    info_only: bool,
    busy: bool,
    rich: bool,
) -> bool {
    if info_only {
        return true;
    }
    if busy && !rich {
        return false;
    }
    // `secondary` is the displayed label: an external plugin may send it localized, so
    // match the canonical English label or any bundled translation of it.
    let is = |msgid: &str| crate::i18n::is_msgid_or_translation(secondary, msgid);
    if is("Preview only") {
        return false;
    }
    if is("Choose file…") {
        return true;
    }
    results_len > 0 && (selected >= 0 || is("Write all") || (rich && !detail.is_empty()))
}

fn sync_secondary_enabled(st: &crate::MusicDialogState<'_>, selected: i32) {
    let caps = st.get_caps();
    let enabled = compute_secondary_enabled(
        st.get_secondary().as_str(),
        selected,
        st.get_detail().as_str(),
        st.get_results().row_count(),
        caps.info,
        st.get_busy(),
        caps.rich,
    );
    st.set_secondary_enabled(enabled);
}

/// Rebuild the dialog's rows from the package's rows and the decoded covers.
fn refresh_rows() {
    let Some(a) = app() else { return };
    let st = a.global::<crate::MusicDialogState>();
    let (rows, grid) = HOST.with(|h| {
        let h = h.borrow();
        (h.rows.clone(), h.grid)
    });
    if rows.is_empty() || !owns(&st.get_owner()) {
        return;
    }
    let size = if grid {
        crate::images::TILE
    } else {
        crate::images::ROW
    };
    let near = cover_range(st.get_win_first(), st.get_win_count(), rows.len());
    let fm: Vec<crate::FmRow> = rows
        .iter()
        .enumerate()
        .map(|(i, r)| {
            // Rows far from the viewport hold no image (bounded memory).
            let img = near.contains(&i).then(|| cover(&r.cover, size)).flatten();
            crate::FmRow {
                title: r.title.as_str().into(),
                sub: r.sub.as_str().into(),
                badge: r.badge.as_str().into(),
                lic: r.chip.as_str().into(),
                free: r.chip_ok,
                dur: r.dur.as_str().into(),
                has_cover: img.is_some(),
                cover: img.unwrap_or_default(),
                dl: r.dl,
                saved: r.saved,
                selected: r.selected,
                bar: super::content::fraction(r.bar).unwrap_or(-1.0),
            }
        })
        .collect();
    let model = HOST.with(|h| h.borrow().model.clone());
    match model {
        // Same model still shown: change only the rows that differ, append new ones.
        Some(m) if same_model(&st.get_tracks(), &m) && m.row_count() <= fm.len() => {
            for (i, row) in fm.into_iter().enumerate() {
                if i < m.row_count() {
                    if m.row_data(i).as_ref() != Some(&row) {
                        m.set_row_data(i, row);
                    }
                } else {
                    m.push(row);
                }
            }
        }
        _ => {
            let m = Rc::new(VecModel::from(fm));
            st.set_tracks(ModelRc::from(m.clone()));
            HOST.with(|h| h.borrow_mut().model = Some(m));
        }
    }
}

fn same_model(shown: &ModelRc<crate::FmRow>, m: &Rc<VecModel<crate::FmRow>>) -> bool {
    shown
        .as_any()
        .downcast_ref::<VecModel<crate::FmRow>>()
        .map(|v| v as *const _)
        == Some(Rc::as_ptr(m))
}

/// Apply a `vivi-dialog` update from package `id`.
pub fn dialog(a: &crate::AppWindow, id: &str, u: DialogUpdate) {
    let st = a.global::<crate::MusicDialogState>();
    // Scrolling changes which rows get covers (see `cover_range`).
    st.on_window_changed(schedule_refresh);
    let ov = a.global::<crate::Overlays>();
    let fresh = st.get_owner() != id;
    if fresh {
        if !u.open {
            return; // someone else's dialog is showing: wait for the next open
        }
        st.set_owner(id.into());
        st.set_query("".into());
        st.set_chip("".into());
        st.set_tracks(ModelRc::new(VecModel::from(Vec::<crate::FmRow>::new())));
        st.set_results(ModelRc::new(VecModel::from(Vec::<crate::Item>::new())));
        st.set_filters(ModelRc::new(VecModel::from(Vec::<crate::MdFilter>::new())));
        st.set_actions(strings(&[]));
        st.set_action_ids(strings(&[]));
        st.set_copy_action_id("".into());
        st.set_sources(strings(&[]));
        st.set_source_labels(strings(&[]));
        st.set_chips(strings(&[]));
        st.set_chip_labels(strings(&[]));
        st.set_detail("".into());
        st.set_copy("".into());
        st.set_status("".into());
        st.set_has_more(false);
        st.set_title("".into());
        st.set_primary(crate::i18n::tr("Play").into());
        st.set_secondary("".into());
        st.set_secondary_enabled(false);
        st.set_search_label(crate::i18n::tr("Search").into());
        HOST.with(|h| h.borrow_mut().rows.clear());
    }
    HOST.with(|h| h.borrow_mut().owners.insert(id.to_string()));
    st.set_caps(crate::MdCaps {
        logos: false,
        chips: true,
        rich: true,
        grid: u.grid_toggle.unwrap_or(st.get_caps().grid),
        info: u.info_only.unwrap_or(!fresh && st.get_caps().info),
    });
    macro_rules! set {
        ($f:ident, $s:ident) => {
            if let Some(v) = u.$f {
                st.$s(v.as_str().into());
            }
        };
    }
    if u.detail_cover.is_some() || u.detail.is_some() {
        let c = u.detail_cover.clone().unwrap_or_default();
        HOST.with(|h| h.borrow_mut().detail_cover = c.clone());
        st.set_detail_cover_owner(id.into());
        if !c.is_empty() {
            want_covers(vec![c]);
        }
        refresh_detail_cover();
    }
    set!(title, set_title);
    set!(placeholder, set_placeholder);
    set!(search_label, set_search_label);
    set!(query, set_query);
    set!(source, set_source);
    set!(chip, set_chip);
    set!(status, set_status);
    set!(detail, set_detail);
    set!(primary, set_primary);
    set!(secondary, set_secondary);
    set!(copy, set_copy);
    if let Some(v) = &u.sources {
        st.set_sources(strings(v));
    }
    if let Some(v) = &u.chips {
        st.set_chips(strings(v));
    }
    if let Some(v) = &u.actions {
        let (ids, copy_id) = default_action_ids(v);
        st.set_actions(strings(v));
        st.set_action_ids(strings(&ids));
        st.set_copy_action_id(copy_id.into());
    }
    if let Some(v) = u.busy {
        st.set_busy(v);
    }
    if let Some(v) = u.has_more {
        st.set_has_more(v);
    }
    if let Some(g) = u.grid {
        st.set_grid(g);
    }
    if let Some(f) = &u.filters {
        let f: Vec<crate::MdFilter> = f
            .iter()
            .map(|f| crate::MdFilter {
                name: f.name.as_str().into(),
                options: strings(&f.options),
                labels: ModelRc::default(),
                value: f.value.as_str().into(),
            })
            .collect();
        st.set_filters(ModelRc::new(VecModel::from(f)));
    }
    let grid = st.get_caps().grid && st.get_grid();
    HOST.with(|h| h.borrow_mut().grid = grid);
    if let Some(rows) = u.rows {
        // Plain items too: the dialog's selection / accessibility use them.
        let items: Vec<crate::Item> = rows
            .iter()
            .map(|r| crate::Item {
                key: r.title.as_str().into(),
                label: r.sub.as_str().into(),
                selected: r.selected,
            })
            .collect();
        st.set_results(ModelRc::new(VecModel::from(items)));
        let urls = rows.iter().map(|r| r.cover.clone()).collect();
        let empty = rows.is_empty();
        HOST.with(|h| h.borrow_mut().rows = rows);
        if empty {
            st.set_tracks(ModelRc::new(VecModel::from(Vec::<crate::FmRow>::new())));
        }
        refresh_rows();
        want_covers(urls);
    }
    sync_secondary_enabled(&st, st.get_selected());
    if u.open {
        ov.set_settings_open(false);
        // A page of the Streams hub for sources, a modal otherwise (#86).
        crate::streams::open_dialog(a);
    }
}

/// `vivi-dialog-close <id>`.
pub fn dialog_close(a: &crate::AppWindow, id: &str) {
    if a.global::<crate::MusicDialogState>().get_owner() == id {
        a.global::<crate::Overlays>().set_md_open(false);
    }
}

/// The `vivi-ui` JSON for a dialog / confirm callback.
pub fn event_json(a: Option<&crate::AppWindow>, name: &str, args: &[String]) -> String {
    let mut v = serde_json::json!({ "event": name, "args": args });
    if let Some(a) = a {
        let st = a.global::<crate::MusicDialogState>();
        v["query"] = st.get_query().as_str().into();
        v["source"] = st.get_source().as_str().into();
        v["chip"] = st.get_chip().as_str().into();
        v["grid"] = (st.get_caps().grid && st.get_grid()).into();
    }
    v.to_string()
}

/// A UI callback addressed to package `id` (not a built-in plugin). Forwarded as
/// `script-message-to <script> vivi-ui <json>` when the package owns host UI.
pub fn ui_event(id: &str, name: &str, args: &[String]) {
    if !owns(id) {
        return;
    }
    let a = app();
    if let Some(a) = &a {
        let st = a.global::<crate::MusicDialogState>();
        match name {
            "select" => {
                let sel = args
                    .first()
                    .and_then(|s| s.parse::<i32>().ok())
                    .unwrap_or_else(|| st.get_selected());
                sync_secondary_enabled(&st, sel);
            }
            "search" | "chip" | "filter" => sync_secondary_enabled(&st, -1),
            _ => {}
        }
    }
    if name == "view" {
        let g = args.first().map(String::as_str) == Some("grid");
        HOST.with(|h| h.borrow_mut().grid = g);
        refresh_rows();
    }
    let json = event_json(a.as_ref(), name, args);
    super::run(id, "vivi-ui", &[json]);
}

/// `vivi-confirm <id> <key> <json>`.
pub fn confirm(a: &crate::AppWindow, id: &str, key: &str, c: Confirm) {
    HOST.with(|h| h.borrow_mut().owners.insert(id.to_string()));
    let ok = if c.ok.is_empty() {
        crate::i18n::tr("OK")
    } else {
        &c.ok
    };
    crate::dialogs::confirm(a, id, key, &c.title, &c.heading, &c.text, ok);
}

/// `vivi-media-meta <id> <json>`.
pub fn media_meta(id: &str, m: Meta) {
    let mut list = m.items.clone();
    if !m.url.is_empty() {
        list.push(Meta {
            items: Vec::new(),
            ..m
        });
    }
    HOST.with(|h| {
        let mut h = h.borrow_mut();
        if h.meta.len() + list.len() > META_MAX {
            h.meta.clear();
        }
        for x in list {
            h.meta.insert(x.url.clone(), (id.to_string(), x));
        }
        h.np_url.clear(); // re-read the playing entry
        if h.timer.is_none() {
            let t = slint::Timer::default();
            t.start(
                slint::TimerMode::Repeated,
                std::time::Duration::from_millis(500),
                now_playing,
            );
            h.timer = Some(t);
        }
    });
    // The shared now-playing track picks it up (also when it describes the playing URL).
    crate::nowplaying::refresh();
}

/// The now-playing card for URLs a package described.
fn now_playing() {
    let Some(a) = app() else { return };
    let Some(player) = super::with(|r| r.player.clone()) else {
        return;
    };
    let path = player.get("path").unwrap_or_default();
    let np = a.global::<crate::NowPlaying>();
    let m = HOST.with(|h| h.borrow().meta.get(&path).map(|m| m.1.clone()));
    let show = m.is_some()
        && a.global::<crate::Playback>().get_has_media()
        && a.global::<crate::Viz>().get_audio();
    let Some(m) = m.filter(|_| show) else {
        let was = HOST.with(|h| std::mem::take(&mut h.borrow_mut().np_shown));
        if was {
            np.set_show(false);
            HOST.with(|h| h.borrow_mut().np_url.clear());
        }
        return;
    };
    // Title, artist, album and cover come from the shared now-playing track (the
    // package's metadata merged with tags and stream titles), once it describes `path`.
    let t = crate::nowplaying::current();
    let t = (t.path == path).then_some(t);
    let np_id = t.as_ref().map_or(-1, |_| crate::nowplaying::current_id());
    let changed = HOST.with(|h| {
        let mut h = h.borrow_mut();
        h.np_shown = true;
        let c = h.np_url != path || h.np_id != np_id;
        h.np_url = path.clone();
        h.np_id = np_id;
        c
    });
    if changed {
        let (title, artist, album, cover) = match &t {
            Some(t) => (&t.title, &t.artist, &t.album, &t.cover),
            None => (&m.title, &m.artist, &m.album, &m.cover),
        };
        np.set_station(title.as_str().into());
        let sub: Vec<&str> = [artist.as_str(), album.as_str()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        np.set_track(sub.join(" · ").into());
        np.set_has_logo(false);
        np.set_music(m.kind == "music" || !path.contains("://"));
        HOST.with(|h| h.borrow_mut().np_cover = cover.clone());
        want_covers(vec![cover.clone()]);
        refresh_np_cover();
    }
    let g = |k: &str| player.get(k).filter(|v| !v.trim().is_empty());
    let mut info: Vec<String> = Vec::new();
    if !m.info.is_empty() {
        info.push(m.info.clone());
    }
    if let Some(c) = g("audio-codec-name") {
        info.push(c.to_uppercase());
    }
    if let Some(b) = g("audio-bitrate")
        .and_then(|b| b.parse::<f64>().ok())
        .filter(|b| *b > 0.0)
    {
        info.push(format!("{:.0} kbps", b / 1000.0));
    }
    np.set_info(info.join(" · ").into());
    if !np.get_show() {
        np.set_show(true);
    }
}

fn refresh_np_cover() {
    let (url, shown) = HOST.with(|h| {
        let h = h.borrow();
        (h.np_cover.clone(), h.np_shown)
    });
    if !shown || url.is_empty() {
        return;
    }
    if let (Some(img), Some(a)) = (cover(&url, crate::images::TILE), app()) {
        let np = a.global::<crate::NowPlaying>();
        np.set_logo(img);
        np.set_has_logo(true);
    }
}

/// The detail pane's cover, once fetched and decoded (asked again by `schedule_refresh`).
fn refresh_detail_cover() {
    let Some(a) = app() else { return };
    let url = HOST.with(|h| h.borrow().detail_cover.clone());
    let img = (!url.is_empty())
        .then(|| cover(&url, crate::images::TILE))
        .flatten();
    let st = a.global::<crate::MusicDialogState>();
    st.set_has_detail_cover(img.is_some());
    if let Some(i) = img {
        st.set_detail_cover(i);
    }
}

/// The data folder of package `id` (`<data>/plugin-data/<id>`).
pub fn data_dir(id: &str) -> PathBuf {
    crate::store::data_dir().join("plugin-data").join(id)
}

/// `path` when it is inside `root` (no `..` escapes, symlinks resolved).
pub(crate) fn inside(root: &Path, path: &str) -> Option<PathBuf> {
    let p = Path::new(path);
    let canon = p.canonicalize().ok()?;
    let root = root.canonicalize().ok()?;
    canon.starts_with(&root).then_some(canon)
}

/// `vivi-protect <id> <path>`: owner-only permissions (0600) on a file in the package's
/// data folder. No-op on Windows (files there are per-user already).
pub fn protect(id: &str, path: &str) -> bool {
    let Some(p) = inside(&data_dir(id), path) else {
        eprintln!("vivi: {id}: vivi-protect outside its data folder ignored");
        return false;
    };
    private(&p)
}

/// Owner-only permissions on a package data file or folder (see [`protect`]).
pub fn make_private(p: &Path) -> bool {
    private(p)
}

#[cfg(unix)]
fn private(p: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let mode = if p.is_dir() { 0o700 } else { 0o600 };
    std::fs::set_permissions(p, std::fs::Permissions::from_mode(mode)).is_ok()
}

#[cfg(not(unix))]
fn private(p: &Path) -> bool {
    p.exists()
}

/// `vivi-wipe <id> <path>`: overwrite a file in the package's data folder with zeros,
/// then delete it.
pub fn wipe(id: &str, path: &str) -> bool {
    let Some(p) = inside(&data_dir(id), path).filter(|p| p.is_file()) else {
        return false;
    };
    if let Ok(n) = std::fs::metadata(&p).map(|m| m.len()) {
        let _ = std::fs::write(&p, vec![0u8; n as usize]);
    }
    std::fs::remove_file(&p).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dialog_json() {
        let u: DialogUpdate = serde_json::from_str(
            r#"{"open":true,"title":"T","rows":[{"title":"a","sub":"b","cover":"https://x/y.jpg","dl":true,"saved":true}],
                "filters":[{"name":"Add to","options":["A","B"]}],"grid_toggle":true,"unknown":1,
                "detail_cover":"https://x/big.jpg"}"#,
        )
        .unwrap();
        assert!(u.open);
        assert_eq!(u.title.as_deref(), Some("T"));
        assert_eq!(u.query, None);
        let r = &u.rows.as_ref().unwrap()[0];
        assert_eq!((r.title.as_str(), r.dl, r.chip.as_str()), ("a", true, ""));
        assert!(r.saved);
        assert_eq!(u.detail_cover.as_deref(), Some("https://x/big.jpg"));
        assert_eq!(u.filters.unwrap()[0].options, ["A", "B"]);
        assert_eq!(u.grid_toggle, Some(true));
        assert_eq!(u.info_only, None);
        assert_eq!(r.bar, None);
        let d: DialogUpdate = serde_json::from_str("{}").unwrap();
        assert_eq!(d, DialogUpdate::default());
        let i: DialogUpdate =
            serde_json::from_str(r#"{"info_only":true,"rows":[{"title":"Mon","bar":0.4}]}"#)
                .unwrap();
        assert_eq!(i.info_only, Some(true));
        assert_eq!(i.rows.unwrap()[0].bar, Some(0.4));
    }

    #[test]
    fn host_features_are_published_as_words() {
        let f = features();
        for w in [
            "dialog",
            "content",
            "drawer",
            "bars",
            "info-dialog",
            "indicators",
            "sleep",
            "menu-when",
        ] {
            assert!(f.split(' ').any(|x| x == w), "{w}");
        }
        assert!(!f.contains("  "));
        assert_eq!(API_VERSION, 1);
    }

    #[test]
    fn host_features_advertises_locale() {
        assert_eq!(LOCALE_KEY, "user-data/vivi/locale");
        assert!(FEATURES.contains(&"locale"));
        assert!(features().split(' ').any(|w| w == "locale"));
    }

    #[test]
    fn meta_and_confirm_json() {
        let m: Meta = serde_json::from_str(
            r#"{"items":[{"url":"u1","title":"A"},{"url":"u2","title":"B","artist":"C"}]}"#,
        )
        .unwrap();
        assert_eq!(m.items.len(), 2);
        assert_eq!(m.items[1].artist, "C");
        let c: Confirm = serde_json::from_str(r#"{"title":"t","text":"x"}"#).unwrap();
        assert_eq!((c.title.as_str(), c.ok.as_str()), ("t", ""));
    }

    #[test]
    fn event_payload() {
        let j: serde_json::Value =
            serde_json::from_str(&event_json(None, "select", &["3".into()])).unwrap();
        assert_eq!(j["event"], "select");
        assert_eq!(j["args"][0], "3");
    }

    #[test]
    fn protect_and_wipe_stay_inside_the_data_folder() {
        let root = std::env::temp_dir().join(format!("vivi-host-{}", std::process::id()));
        let own = root.join("own");
        std::fs::create_dir_all(&own).unwrap();
        let f = own.join("cookies.txt");
        std::fs::write(&f, "secret").unwrap();
        let outside = root.join("other.txt");
        std::fs::write(&outside, "x").unwrap();
        assert!(inside(&own, f.to_str().unwrap()).is_some());
        let escape = own.join("../other.txt");
        assert!(inside(&own, escape.to_str().unwrap()).is_none());
        assert!(inside(&own, "/nonexistent/file").is_none());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn covers_only_near_the_viewport() {
        // ~1000 liked songs: only the visible window and one window around it.
        assert_eq!(cover_range(500, 30, 1000), 470..560);
        assert_eq!(cover_range(0, 30, 1000), 0..60);
        assert_eq!(cover_range(990, 30, 1000), 960..1000);
        assert_eq!(cover_range(0, 0, 5), 0..2);
        assert_eq!(cover_range(10, 30, 5), 0..5);
        assert!(cover_range(0, 60, 2000).len() <= 120);
    }

    #[test]
    fn covers_only_from_web_or_local_files() {
        assert_eq!(fetch_cover("ftp://x/y.png"), None);
        assert_eq!(fetch_cover("/nonexistent/cover.png"), None);
        assert_eq!(cached_cover(""), None);
    }

    #[test]
    fn webp_covers_become_png_or_are_marked_failed() {
        let dir = std::env::temp_dir().join(format!("vivi-host-webp-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let webp = include_bytes!("../../tests/fixtures/tiny.webp");
        let p = store_webp(
            &dir.join("good"),
            webp,
            "https://i.ytimg.com/vi_webp/x/a.webp",
        )
        .expect("WebP stored");
        assert_eq!(p, dir.join("good.png"));
        assert_eq!(image::image_dimensions(&p).unwrap(), (2, 2));
        // Broken: nothing stored, a `.none` marker so it is not fetched again.
        let bad = dir.join("bad");
        assert_eq!(store_webp(&bad, &webp[..20], "https://x/y.webp"), None);
        assert!(bad.with_extension("none").is_file());
        assert!(!bad.with_extension("png").exists());
        std::fs::remove_dir_all(&dir).unwrap();
        // Logs name the site only.
        assert_eq!(
            url_host("https://user:pw@cdn.example:8443/a.webp?token=s"),
            "cdn.example"
        );
        assert_eq!(url_host("http://i.ytimg.com/vi/x.webp"), "i.ytimg.com");
    }

    #[test]
    fn action_ids_and_secondary_enabled_are_decoupled() {
        let actions = vec!["Queue".into(), "Copy credit".into()];
        let (ids, copy_id) = default_action_ids(&actions);
        assert_eq!(ids, actions);
        assert_eq!(copy_id, "Copy credit");

        let no_copy = vec!["Queue".into()];
        let (ids2, copy_id2) = default_action_ids(&no_copy);
        assert_eq!(ids2, no_copy);
        assert_eq!(copy_id2, "");

        assert!(compute_secondary_enabled(
            "Download", 0, "", 2, false, false, true
        ));
        assert!(!compute_secondary_enabled(
            "Preview only",
            0,
            "",
            2,
            false,
            false,
            true
        ));
        assert!(compute_secondary_enabled(
            "Choose file…",
            -1,
            "",
            0,
            false,
            false,
            false
        ));
        assert!(!compute_secondary_enabled(
            "Choose file…",
            -1,
            "",
            0,
            false,
            true,
            false
        ));
        assert!(compute_secondary_enabled(
            "Write all",
            -1,
            "",
            3,
            false,
            false,
            false
        ));
        assert!(!compute_secondary_enabled(
            "Download", -1, "", 0, false, false, true
        ));
        assert!(compute_secondary_enabled(
            "Download", -1, "details", 1, false, false, true
        ));
        assert!(compute_secondary_enabled(
            "Preview only",
            -1,
            "",
            0,
            true,
            true,
            true
        ));

        // Localized labels (zh_CN) behave like their canonical English counterparts.
        assert!(!compute_secondary_enabled(
            "仅试听",
            0,
            "",
            2,
            false,
            false,
            true
        ));
        assert!(compute_secondary_enabled(
            "选择文件…",
            -1,
            "",
            0,
            false,
            false,
            false
        ));
    }
}
