# Architecture overview

Vivi is one Rust binary: libmpv plays, Slint draws, and the mpv render API paints video
as an underlay beneath the Slint scene. This page maps the source tree; plugin
distribution and the package format are in [plugins-architecture.md](plugins-architecture.md).

## Process and threads

* The **UI thread** owns the Slint `AppWindow` and every `Rc` model. All Slint calls
  happen here; repeating work (player events, the control socket, plugin ticks, tray and
  MPRIS updates, …) runs as tasks of one shared scheduler, `ticker.rs`
  (`ticker::every(interval, f)`, `ticker::frames` for animation, `ticker::stop`): one
  timer armed for the next due task, so tasks with nearby intervals share wake-ups.
* The **player event thread** (`player.rs`) forwards libmpv events over a channel; the
  UI drains them in `app/wiring/events.rs`.
* **Background jobs** (network lookups, scans, downloads) run on plain threads and hand
  one result back through [`util::Task<T>`](../../src/util.rs) (spawn, then `poll` from a
  timer) or, for long-lived workers, a channel of messages.

## `src/`

| Path | Role |
| --- | --- |
| `main.rs` | Module list and `main`: build the window, run startup, enter the event loop. |
| `app/` | Application wiring split out of `main`: `startup.rs` (environment, backend, per-feature setup), `session.rs` (loading media, queue, resume, recent files), `panel.rs` (side panel models), `keys.rs` (mpv key translation), `debug.rs` (screenshot / test state). |
| `app/wiring/` | One file per callback family: `events.rs` (player events, script messages), `transport.rs` (play, seek, volume ...), `keys.rs` (window key callback), `autohide.rs`, `window.rs` (drag & drop). |
| `settings/` | Settings dialog: `mod.rs` (wiring, setup), `rows.rs` (row builder, categories, search), `extensions.rs` (installed cards, catalog), `apply.rs` (theme, mpv options, presets, toolbar), `customize.rs`, `onboarding.rs`, `schema.rs` (id → getter / setter). |
| `plugins/` | Plugin host (`mod.rs`), wire formats (`protocol.rs`), packages and scripts, shared HTTP (`web.rs`), and the built-in plugins (below). |
| `viz/` | Music visualizer: audio tap, FFT analysis, modes, software canvas. |
| `config.rs`, `store.rs` | Settings file and small XDG state files. |
| `player.rs`, `render.rs` | libmpv wrapper and the OpenGL render underlay. |
| `library.rs`, `libview.rs` | Media library (SQLite cache in WAL mode with `synchronous=NORMAL`, indexes on `kind` and `(artist, album)`; `MediaKind`; scans, thumbnails) and its UI controller (`Nav` sections; finished thumbnails find their rows through a per-model key index). |
| `menus.rs`, `dialogs.rs`, `overlays.rs`, `mini.rs`, `loading.rs`, `preview.rs` | Menus, small dialogs, Esc handling, miniplayer, stream loading overlay, seekbar preview (shows the Chapter Thumbnails cache, offers the package). |
| `fx.rs`, `peaks.rs`, `scenes.rs` | Equalizer / filters, seekbar waveform, package thumbnails. |
| `ipc/`, `mpris.rs`, `desktop.rs`, `about.rs` | Control socket (for `vivi-mcp`): `ipc/mod.rs` socket, connection threads and the `COMMANDS` table, one file per command family (`playback.rs`, `queue.rs`, `bookmarks.rs`, `ui.rs`, `plugins.rs`, `downloads.rs`); MPRIS2, desktop glue, About and update check. |
| `error.rs` | `Error` (message, I/O, database, JSON) and `error::Result`, replacing `Result<_, String>` step by step (the control-socket commands use it). |
| `i18n.rs`, `i18n_po.rs` | Runtime locale lookup, template formatting, live language switching, and gettext `.po` parsing shared with `build.rs` and `src/bin/vivi-i18n/`. |
| `bin/vivi-i18n/` | Developer CLI to extract an on-demand `locales/vivi.pot` template and to update and check the per-locale `.po` catalogs. |
| `ticker.rs` | The UI thread's shared scheduler for repeating tasks. |
| `keymap.rs` | Every shortcut, in match order. |
| `util.rs` | `clock` / `hms` / `human_size` formatting, Slint string models, `Task<T>`. |

## `ui/`

* `app.slint`: `AppWindow`, which only keeps window-level properties and the `key`,
  `activity` and `plugin-command` callbacks.
* `ui/state/*.slint`: one global per feature (`Playback`, `Panel`, `Library`, `Settings`,
  `Customize`, `Lyrics`, `Overlays`, ...). Rust reaches them as
  `app.global::<crate::Playback>()`; members never repeat the global's name
  (`Library.items`, not `Library.lib-items`).
* `ui/core/`: design tokens (`theme.slint`), typed enums (`types.slint`) and shared
  components (buttons, rows, dropdown, slider, modal, icons).
* Feature components: `panel.slint`, `library.slint`, `settings.slint`, `toolbar.slint`,
  `plugins.slint`, `dialogs.slint`, `filters.slint`, `menu.slint`, `viz.slint`, ...

## Accessibility and keyboard

* Slint's `accessibility` feature is on: AccessKit exposes the UI over AT-SPI (D-Bus,
  through zbus) on Linux. It needs no extra system libraries.
* Shared controls in `ui/core/` (buttons, toggle, segmented, dropdown, slider, rows) set
  `accessible-role`, `accessible-label` and their checked/value state, and take a `label`
  where the visible text is not the name.
* Every other clickable `TouchArea` names itself: `accessible-role` (button, tab,
  list-item, checkbox, slider, combobox) plus `accessible-label`; rows add
  `accessible-item-selected`, and double-click actions also get `accessible-action-default`.
  Icon-only buttons also show a `Tooltip` with the same text.
* Focusable controls wrap a `FocusScope` (Space/Enter activate) and draw the ring from
  `Theme.focus-ring` / `Metrics.focus-ring-w`. Window chrome sets `tab-focus: false`
  because its keys are shortcuts. In the main view Tab is a player key; when a dialog
  is open it moves focus instead (`dialog-open`).
* Blockers (scrims, "swallow clicks" areas) and the video surface stay unnamed.

## Screenshot hooks

Debug builds (or `VIVI_SCREENSHOT=1`) read env vars in `src/app/debug.rs` to open a UI
state directly: `VIVI_SETTINGS=<n or category name>`, `VIVI_MOUSE=<button>,…`, `VIVI_PANEL=<n>`, `VIVI_CUSTOMIZE=<profile>`,
`VIVI_LIB`, `VIVI_URL`, `VIVI_MUSIC`, `VIVI_STREAM_ERROR=<url>` (the failed-stream
banner with Retry / Copy), and others listed there.

## Icon conventions

* **Two-tone** (`TriIcon`, with base, accent and dim layers from `tools/icon_layers.py` in
  `assets/icons/layers/*-twotone-{a,b,d}.svg`) for icons drawn at about 18 px or larger:
  * control-bar buttons, side-panel tabs and context-menu rows;
  * settings categories and Customize tiles;
  * Recent and library tiles;
  * empty states and dialog headers.
* **Single-tone** (`Icon`, one tinted layer) for small glyphs of about 16 px or less:
  * Recent type badges, submenu chevrons, check marks and the close ×;
  * chip and inline icons (such as the Customize style previews);
  * status indicators (recording, A-B loop).
* At small sizes a second tone blurs into the first, and at large sizes a single tone reads
  flat next to the two-tone icons. When adding an icon, pick the variant by its rendered
  size, not by where its SVG came from.
* Draw a two-tone icon by name: `TriIcon { name: "search"; }`, `IconButton { duo: "play"; }`.
  The names come from `ui/core/duo.slint`, which `tools/icon_layers.py` writes from
  `assets/icons` (a name without layers draws single-tone, so `duo` is safe for any icon).
  Lookups that feed these take names too: `Tools.duo(id)`, `Icons.plugin-duo(key)`,
  `Icons.kind-duo(kind)`. New art: `<name>-twotone.svg` with the accent parts in `#D37918`
  and dim parts in `#AB6314`, then run the script (see `tools/icon_layers.py`).
* Player top / bottom bar buttons set `IconButton { bar: true; }`: they follow `Theme.bar-duo`
  (Settings → *Player bar icons*); `TriIcon { flat: true; }` draws the name single-tone (`Duo.single`).

## Internationalization (i18n)

* Translation catalogs live in `locales/<po_dir>/LC_MESSAGES/vivi.po`, maintained via
  `src/bin/vivi-i18n/` (`extract` / `update` / `check`) using the shared parser in
  `src/i18n_po.rs`. The `locales/vivi.pot` template is generated on demand by `extract`
  and not committed; `.po` files carry no `#: file:line` references, and `update` /
  `check` read the current source strings directly.
* `build.rs` compiles the Rust catalogs into `OUT_DIR/i18n_catalog.rs` and bundles the
  same `.po` files into Slint with `DefaultTranslationContext::None` so Slint `@tr(...)`
  and Rust `i18n::tr(...)` share one flat msgid space.
* `src/i18n.rs` resolves `VIVI_LANG` / `general.language` (defaulting to system locale),
  provides `tr`, `tr_ctx`, `tr_n`, `tr_fmt`, `tr1`, `tr_dyn`, and `tr_mark`, and switches
  locales live via `i18n::apply` (calling Slint's bundled translation selector,
  `plugins::refresh_locale` to update `user-data/vivi/locale`, Settings rebuild, and
  registered refresh hooks).
* **Canonical invariance:** config values, enum/action IDs, plugin `Manifest` base fields,
  and IPC/MCP responses stay canonical English across locales; translations are projected
  at the UI boundary only (with Settings search keeping English `Rows.en` alongside
  localized text).

## Conventions

* No colour, radius or font size literals outside `ui/core/theme.slint`.
* UI state crosses the boundary typed (`BarStyle`, `PanelTab`, `TagStatus`, ...), not as
  display strings.
* A plugin's module, struct and ID agree (`network_streams::NetworkStreams`,
  `network-streams`); IDs never change because settings are stored under them.
