//! Settings rows: the row builder, every category's rows and the search filter.

use super::*;

pub(crate) fn hex(s: &str) -> Color {
    let v = u32::from_str_radix(s.trim_start_matches('#'), 16).unwrap_or(0xD37918);
    Color::from_rgb_u8((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

/// Swatches for the subtitle text: white, yellow, light gray, light blue, light green, orange.
const SUB_TEXT_COLORS: [&str; 6] = [
    "#FFFFFF", "#FFE94D", "#C8C8C8", "#8FD3FF", "#A6E38A", "#FFB070",
];
/// Swatches for the subtitle outline: black, dark gray, gray, white, navy, dark red.
const SUB_OUTLINE_COLORS: [&str; 6] = [
    "#000000", "#333333", "#666666", "#FFFFFF", "#1A2A6C", "#7A1C1C",
];

pub(crate) fn strs(o: &[&str]) -> ModelRc<SharedString> {
    crate::util::strings(o.iter().copied())
}

/// Canonical English text kept alongside each row so bilingual settings search
/// matches both localized and English terms without leaking into `SettingRow`.
#[derive(Clone, Debug, Default)]
pub(crate) struct SearchText {
    pub(crate) title: String,
    pub(crate) info: String,
    pub(crate) category: String,
}

/// Builds the row list category by category; rows added after
/// [`Rows::advanced`] are hidden behind the "Advanced Options" bar.
pub(crate) struct Rows<'a> {
    pub(crate) c: &'a Config,
    pub(crate) v: Vec<(SettingRow, bool)>,
    pub(crate) en: Vec<SearchText>,
    pub(crate) cat: &'static str,
    pub(crate) adv: bool,
}

impl<'a> Rows<'a> {
    pub(crate) fn new(c: &'a Config, cat: &'static str) -> Self {
        Self {
            c,
            v: Vec::new(),
            en: Vec::new(),
            cat,
            adv: false,
        }
    }
    pub(crate) fn cat(&mut self, cat: &'static str) -> &mut Self {
        self.cat = cat;
        self.adv = false;
        self
    }
    pub(crate) fn advanced(&mut self) -> &mut Self {
        self.adv = true;
        self
    }
    pub(crate) fn push(
        &mut self,
        id: &str,
        title: &str,
        info: &str,
        kind: &str,
        value: String,
    ) -> &mut Self {
        self.en.push(SearchText {
            title: title.into(),
            info: info.into(),
            category: self.cat.into(),
        });
        let loc_title = i18n::tr_dyn(title);
        let loc_info = i18n::tr_dyn(info);
        self.v.push((
            SettingRow {
                id: id.into(),
                category: self.cat.into(),
                title: loc_title.as_ref().into(),
                info: loc_info.as_ref().into(),
                kind: kind.into(),
                value: value.into(),
                options: ModelRc::default(),
                swatches: ModelRc::default(),
                labels: ModelRc::default(),
                actions: ModelRc::default(),
                minimum: 0.0,
                maximum: 1.0,
                step: 1.0,
                enabled: true,
                card: "".into(),
                card_end: false,
                nested: false,
            },
            self.adv,
        ));
        self
    }
    /// Push a row whose title/info are already formatted for display, while recording
    /// separate canonical English strings for bilingual search.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn push_localized(
        &mut self,
        id: &str,
        title_en: &str,
        title_loc: &str,
        info_en: &str,
        info_loc: &str,
        kind: &str,
        value: String,
    ) -> &mut Self {
        self.en.push(SearchText {
            title: title_en.into(),
            info: info_en.into(),
            category: self.cat.into(),
        });
        self.v.push((
            SettingRow {
                id: id.into(),
                category: self.cat.into(),
                title: title_loc.into(),
                info: info_loc.into(),
                kind: kind.into(),
                value: value.into(),
                options: ModelRc::default(),
                swatches: ModelRc::default(),
                labels: ModelRc::default(),
                actions: ModelRc::default(),
                minimum: 0.0,
                maximum: 1.0,
                step: 1.0,
                enabled: true,
                card: "".into(),
                card_end: false,
                nested: false,
            },
            self.adv,
        ));
        self
    }
    pub(crate) fn last(&mut self) -> &mut SettingRow {
        &mut self.v.last_mut().expect("row").0
    }
    /// A section: a card titled `t` holding the rows that follow, until the next
    /// section or the Advanced Options bar (see [`cards`]).
    pub(crate) fn header(&mut self, t: &str) -> &mut Self {
        self.section(t, "", &[])
    }
    /// A section with a subtitle and buttons on the right of its title; a button sends
    /// `(id, "run")` like an action row.
    pub(crate) fn section(&mut self, t: &str, sub: &str, actions: &[(&str, &str)]) -> &mut Self {
        self.push("", t, sub, "header", String::new());
        let r = self.last();
        r.options = crate::util::strings(actions.iter().map(|(id, _)| *id));
        r.labels = crate::util::strings(actions.iter().map(|(_, l)| *l));
        self
    }
    /// The last row only matters while `on` (e.g. *Log file* under *Save a log*): it
    /// is indented under the row it depends on and folded away while `on` is false.
    pub(crate) fn depends(&mut self, on: bool) -> &mut Self {
        let r = self.last();
        r.nested = true;
        r.enabled = on;
        self
    }
    pub(crate) fn toggle(&mut self, id: &str, t: &str, info: &str, on: bool) -> &mut Self {
        self.push(id, t, info, "toggle", on.to_string())
    }
    pub(crate) fn choice(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        val: &str,
        o: &[&str],
    ) -> &mut Self {
        self.push(id, t, info, "choice", val.into());
        self.last().options = strs(o);
        self
    }
    pub(crate) fn choice_labeled(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        val: &str,
        keys: &[&str],
        labels: &[&str],
    ) -> &mut Self {
        debug_assert_eq!(keys.len(), labels.len());
        self.choice(id, t, info, val, keys);
        self.last().labels = strs(labels);
        self
    }
    /// A row of color swatches; `palette` holds #RRGGBB values. A stored color
    /// outside the palette still applies; no swatch is selected then.
    pub(crate) fn color(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        val: &str,
        palette: &[&str],
    ) -> &mut Self {
        self.push(id, t, info, "color", val.trim().to_uppercase());
        self.last().options = strs(palette);
        self.last().swatches = ModelRc::new(VecModel::from(
            palette.iter().map(|a| hex(a)).collect::<Vec<_>>(),
        ));
        self
    }
    pub(crate) fn seg(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        val: &str,
        o: &[&str],
    ) -> &mut Self {
        self.choice(id, t, info, val, o);
        self.last().kind = "segmented".into();
        self
    }
    pub(crate) fn seg_labeled(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        val: &str,
        keys: &[&str],
        labels: &[&str],
    ) -> &mut Self {
        debug_assert_eq!(keys.len(), labels.len());
        self.seg(id, t, info, val, keys);
        self.last().labels = strs(labels);
        self
    }
    pub(crate) fn buttons_with_actions(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        actions: &[&str],
        labels: &[&str],
    ) -> &mut Self {
        debug_assert_eq!(actions.len(), labels.len());
        self.push(id, t, info, "buttons", String::new());
        let r = self.last();
        r.actions = strs(actions);
        r.labels = strs(labels);
        self
    }
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn slider(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        val: f64,
        (min, max, step): (f32, f32, f32),
        labels: &[&str],
    ) -> &mut Self {
        self.push(id, t, info, "slider", format!("{val}"));
        let r = self.last();
        r.minimum = min;
        r.maximum = max;
        r.step = step;
        r.labels = strs(labels);
        self
    }
    pub(crate) fn text(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        val: &str,
        placeholder: &str,
    ) -> &mut Self {
        self.push(id, t, info, "text", val.into());
        self.last().options = strs(&[placeholder]);
        self
    }
    pub(crate) fn path(&mut self, id: &str, t: &str, info: &str, val: &str) -> &mut Self {
        self.push(id, t, info, "path", val.into())
    }
    pub(crate) fn action(&mut self, id: &str, t: &str, info: &str, label: &str) -> &mut Self {
        self.push(id, t, info, "action", label.into())
    }
    pub(crate) fn enabled(&mut self, on: bool) -> &mut Self {
        self.last().enabled = on;
        self
    }
    /// A setting kept in `[stubs]` (see [`Config::stub`]).
    pub(crate) fn stub_value(&self, id: &str, default: &str) -> String {
        self.c
            .stubs
            .get(id)
            .cloned()
            .unwrap_or_else(|| default.into())
    }
    pub(crate) fn stub_toggle(
        &mut self,
        id: &str,
        t: &str,
        info: &str,
        default: bool,
    ) -> &mut Self {
        let v = self.stub_value(id, &default.to_string());
        self.push(id, t, info, "toggle", v)
    }
}

/// Scrobbling is the Scrobbler extension's job: Settings → Privacy only points to it.
pub(crate) const SCROBBLER: &str = "scrobbler";

/// State of the Scrobbler extension: (installed, enabled).
fn scrobbler_state(c: &Config) -> (bool, bool) {
    let m = crate::plugins::manifests()
        .into_iter()
        .find(|m| m.id == SCROBBLER);
    let on = m.as_ref().is_some_and(|m| crate::plugins::is_enabled(c, m));
    (m.is_some(), on)
}

/// Button of the Privacy row: Install / Enable / Settings.
pub(crate) fn scrobbler_action(c: &Config) -> &'static str {
    match scrobbler_state(c) {
        (false, _) => "Install",
        (true, false) => "Enable",
        (true, true) => "Settings",
    }
}

fn scrobbler_info(c: &Config) -> &'static str {
    match scrobbler_state(c) {
        (false, _) => i18n::tr_mark("Played tracks are sent by the Scrobbler extension (Last.fm, ListenBrainz). It is not installed: Install opens it in Extensions, where it asks for its permissions first."),
        (true, false) => i18n::tr_mark("Played tracks are sent by the Scrobbler extension (Last.fm, ListenBrainz). It is installed but off."),
        (true, true) => i18n::tr_mark("The Scrobbler extension is on: accounts, filters and the offline queue are in its settings."),
    }
}

/// Settings → Library → Clear image cache: (canonical English, localized) description.
fn image_cache_info() -> (String, String) {
    let mb = |b: u64| b as f64 / (1024.0 * 1024.0);
    let used = format!("{:.1}", mb(crate::images::disk_usage()));
    let max = format!("{:.0}", mb(crate::images::DISK_BUDGET));
    (
        format!(
            "Thumbnails, covers and station logos in ~/.cache/vivi use {used} MB (at most {max} MB; oldest go first). They are made again when needed."
        ),
        i18n::tr_fmt(
            "Thumbnails, covers and station logos in ~/.cache/vivi use {used} MB (at most {max} MB; oldest go first). They are made again when needed.",
            &[("used", &used), ("max", &max)],
        ),
    )
}

/// Settings → Library: the folder list (one row per folder with its file count) or
/// its empty state; *Add folder…* and *Rescan* sit in the card's title.
fn library_folders(r: &mut Rows) {
    let empty = r.c.library.folders.is_empty();
    // The empty state has its own Add folder button.
    let actions: Vec<(&str, &str)> = if empty {
        Vec::new()
    } else {
        vec![
            ("library.add", i18n::tr("Add folder…")),
            ("library.rescan", i18n::tr("Rescan")),
        ]
    };
    r.cat("Library").section(
        i18n::tr_mark("Library folders"),
        i18n::tr_mark(
            "Scanned for video and music, sub-folders included. Vivi also rescans on start.",
        ),
        &actions,
    );
    if empty {
        r.push(
            "library.add",
            i18n::tr_mark("No folders yet"),
            i18n::tr_mark("Add the folders that hold your videos and music. Vivi scans them, including sub-folders."),
            "empty",
            i18n::tr("Add folder").into(),
        );
    }
    for f in &r.c.library.folders {
        let count = match crate::libview::folder_count(f) {
            Some(n) => i18n::tr_n("{n} file", "{n} files", n as u64),
            None => String::new(),
        };
        r.push_localized(
            &format!("library.remove:{f}"),
            f,
            f,
            "",
            "",
            "folder",
            count,
        );
    }
}

/// All rows; the bool marks "advanced" rows hidden behind "Advanced Options".
/// Every page is a list of sections (cards, see [`cards`]); placeholders that do
/// nothing yet are not shown (their `[stubs]` values are kept).
#[cfg(test)]
pub(crate) fn all_rows(c: &Config, devices: &[String]) -> Vec<(SettingRow, bool)> {
    all_rows_with_search(c, devices)
        .into_iter()
        .map(|(r, adv, _)| (r, adv))
        .collect()
}

fn all_rows_with_search(c: &Config, devices: &[String]) -> Vec<(SettingRow, bool, SearchText)> {
    let mut r = Rows::new(c, "General");
    let pct = ["-100", "0", "100"];
    let wayland = crate::winstate::wayland();

    // ---------- General ----------
    let lang_keys: Vec<&str> = std::iter::once("system")
        .chain(i18n::LANGUAGES.iter().map(|l| l.id))
        .collect();
    let lang_labels: Vec<&str> = std::iter::once(i18n::tr("System default"))
        .chain(i18n::LANGUAGES.iter().map(|l| l.autonym))
        .collect();
    r.cat("General")
        .header(i18n::tr_mark("Language"))
        .choice_labeled(
            "general.language",
            i18n::tr_mark("Interface language"),
            i18n::tr_mark("Language of menus and dialogs."),
            &schema::get(c, "general.language"),
            &lang_keys,
            &lang_labels,
        )
        .header(i18n::tr_mark("Startup"))
        .action(
            "interface.onboarding",
            i18n::tr_mark("Welcome tour"),
            i18n::tr_mark("Show the first-run introduction again."),
            i18n::tr("Show"),
        )
        .toggle(
            "general.check_updates",
            i18n::tr_mark("Check for updates automatically"),
            i18n::tr_mark("Ask GitHub for a newer Vivi release when Vivi starts. Nothing else is sent. Settings → About can also check now."),
            c.general.check_updates,
        )
        .header(i18n::tr_mark("Diagnostics"))
        .toggle(
            "general.save_log",
            i18n::tr_mark("Save a log"),
            i18n::tr_mark("Write a log of the player to a file, for bug reports (mpv log-file)."),
            c.general.save_log,
        )
        .path(
            "general.log_file",
            i18n::tr_mark("Log file"),
            i18n::tr_mark("Where the log is written."),
            &c.general.log_file,
        )
        .depends(c.general.save_log)
        .choice_labeled(
            "general.log_level",
            i18n::tr_mark("Log details"),
            i18n::tr_mark("How much the log records."),
            &schema::get(c, "general.log_level"),
            &["Errors only", "Warnings", "Everything"],
            &[
                i18n::tr("Errors only"),
                i18n::tr("Warnings"),
                i18n::tr("Everything"),
            ],
        )
        .depends(c.general.save_log);

    // ---------- Interface ----------
    r.cat("Interface")
        .header(i18n::tr_mark("Appearance"))
        .seg_labeled(
            "interface.theme",
            i18n::tr_mark("Theme"),
            i18n::tr_mark("System, Light, Dark or OLED (pure black) interface colors. System follows the desktop color scheme when it can be detected, and Light when it cannot (for example a bare session with no portal)."),
            &theme_label(&c.interface.theme),
            &["System", "Light", "Dark", "OLED"],
            &[
                i18n::tr("System"),
                i18n::tr("Light"),
                i18n::tr("Dark"),
                i18n::tr("OLED"),
            ],
        );
    r.push(
        "interface.accent",
        i18n::tr_mark("Accent color"),
        i18n::tr_mark("Highlight color for sliders, toggles and selection."),
        "color",
        c.interface.accent.clone(),
    );
    r.last().options = strs(&ACCENTS);
    r.last().swatches = ModelRc::new(VecModel::from(
        ACCENTS.iter().map(|a| hex(a)).collect::<Vec<_>>(),
    ));
    let (pos, top) = if wayland {
        (
            i18n::tr_mark("Open Vivi at the size it had when it was closed. Wayland compositors choose where windows open."),
            i18n::tr_mark("Wayland does not let apps keep themselves on top: use your compositor's pin or always-on-top rule instead. Works on X11, Windows and macOS."),
        )
    } else {
        (
            i18n::tr_mark("Open Vivi at the size and place it had when it was closed."),
            i18n::tr_mark("Stay in front of other windows. The miniplayer always does."),
        )
    };
    let hides = c.interface.autohide_mode != "never";
    let delay_labels = [
        i18n::tr1("{} s", 0.5),
        i18n::tr1("{} s", 15),
        i18n::tr1("{} s", 30),
    ];
    let delay_label_refs: Vec<&str> = delay_labels.iter().map(String::as_str).collect();
    r.seg_labeled(
        "interface.bar_icons",
        i18n::tr_mark("Player bar icons"),
        i18n::tr_mark("Icons on the player's top and bottom bars: two-tone with an accent detail, or single-tone. Other icons stay two-tone; small icons are always single-tone."),
        &schema::get(c, "interface.bar_icons"),
        &crate::config::BAR_ICONS,
        &[i18n::tr("Two-tone"), i18n::tr("Single-tone")],
    )
        .choice_labeled(
            "interface.panel_glass",
            i18n::tr_mark("Panel transparency"),
            i18n::tr_mark("How much of the video shows through the player's top and bottom bars, the library, the side panel and plugin drawers. Solid hides the video behind them."),
            &schema::get(c, "interface.panel_glass"),
            &schema::keys(schema::PANEL_GLASS),
            &schema::labels(schema::PANEL_GLASS),
        )
        .header(i18n::tr_mark("Toolbar"))
        .choice_labeled(
            "interface.profile",
            i18n::tr_mark("Toolbar profile"),
            i18n::tr_mark("Which buttons appear in the bottom bar. Minimal, Default and Power are built in; Custom is your own layout."),
            &c.interface.profile,
            &["Minimal", "Default", "Power", "Custom"],
            &[
                i18n::tr("Minimal"),
                i18n::tr("Default"),
                i18n::tr("Power"),
                i18n::tr("Custom"),
            ],
        )
        .action(
            "interface.customize",
            i18n::tr_mark("Customize player"),
            i18n::tr_mark("Choose, order and remove bottom-bar buttons."),
            i18n::tr("Customize…"),
        )
        .header(i18n::tr_mark("Auto-hide"))
        .choice_labeled(
            "interface.autohide_mode",
            i18n::tr_mark("Hide controls"),
            i18n::tr_mark("When the bars and the mouse pointer get out of the way of the video. Never keeps them on screen."),
            &schema::get(c, "interface.autohide_mode"),
            &schema::keys(schema::AUTOHIDE_MODE),
            &schema::labels(schema::AUTOHIDE_MODE),
        )
        .slider(
            "interface.autohide",
            i18n::tr_mark("Delay"),
            i18n::tr_mark("Time without mouse movement before the controls hide."),
            crate::app::wiring::autohide::delay_secs(c.interface.autohide_secs),
            (0.5, 30.0, 0.5),
            &delay_label_refs,
        )
        .depends(hides)
        .toggle(
            "interface.autohide_top",
            i18n::tr_mark("Hide the top bar"),
            i18n::tr_mark("The bar with the title, Open, Library and Settings. Pointing at the top edge still shows it."),
            c.interface.autohide_top,
        )
        .depends(hides)
        .toggle(
            "interface.autohide_bottom",
            i18n::tr_mark("Hide the bottom bar"),
            i18n::tr_mark("The seek bar and the playback buttons."),
            c.interface.autohide_bottom,
        )
        .depends(hides)
        .toggle(
            "interface.autohide_cursor",
            i18n::tr_mark("Hide the mouse pointer"),
            i18n::tr_mark("Over the video, together with the bars."),
            c.interface.autohide_cursor,
        )
        .depends(hides)
        .toggle(
            "interface.autohide_keep_paused",
            i18n::tr_mark("Keep shown while paused"),
            i18n::tr_mark("Off hides the controls of a paused video too."),
            c.interface.autohide_keep_paused,
        )
        .depends(hides)
        .toggle(
            "interface.autohide_keep_panel",
            i18n::tr_mark("Keep shown while a panel or menu is open"),
            i18n::tr_mark("The side panel, the library, a plugin drawer or a menu."),
            c.interface.autohide_keep_panel,
        )
        .depends(hides)
        .toggle(
            "interface.autohide_keep_hover",
            i18n::tr_mark("Keep shown while the pointer is over a bar"),
            i18n::tr_mark("The bars stay while you read the seek bar or a button's tooltip."),
            c.interface.autohide_keep_hover,
        )
        .depends(hides)
        .toggle(
            "interface.autohide_keep_audio",
            i18n::tr_mark("Keep shown for audio only"),
            i18n::tr_mark("Music and radio without a video track."),
            c.interface.autohide_keep_audio,
        )
        .depends(hides)
        .choice_labeled(
            "interface.autohide_wake",
            i18n::tr_mark("Show with the mouse"),
            i18n::tr_mark("What brings hidden controls back. Ignoring small bumps helps with a shaky desk or touchpad."),
            &schema::get(c, "interface.autohide_wake"),
            &schema::keys(schema::AUTOHIDE_WAKE),
            &schema::labels(schema::AUTOHIDE_WAKE),
        )
        .depends(hides)
        .choice_labeled(
            "interface.autohide_keys",
            i18n::tr_mark("Show with the keyboard"),
            i18n::tr_mark("Any key shows the controls for the whole delay. Seek and volume keys can show them for about a second and a half instead, and other keys not at all."),
            &schema::get(c, "interface.autohide_keys"),
            &schema::keys(schema::AUTOHIDE_KEYS),
            &schema::labels(schema::AUTOHIDE_KEYS),
        )
        .depends(hides)
        .seg_labeled(
            "interface.autohide_anim",
            i18n::tr_mark("Animation"),
            i18n::tr_mark("How the bars hide and come back."),
            &schema::get(c, "interface.autohide_anim"),
            &schema::keys(schema::AUTOHIDE_ANIM),
            &schema::labels(schema::AUTOHIDE_ANIM),
        )
        .depends(hides)
        .header(i18n::tr_mark("Window"))
        .choice_labeled(
            "general.close_button",
            i18n::tr_mark("Close button"),
            i18n::tr_mark("Minimize to tray keeps music and radio playing with an icon in the system tray (click it to bring Vivi back). Without a system tray, closing quits."),
            &schema::get(c, "general.close_button"),
            &crate::config::CLOSE_BUTTON,
            &[
                i18n::tr("Minimize to tray"),
                i18n::tr("Quit"),
            ],
        )
        .stub_toggle(
            config::REMEMBER_WINDOW.0,
            i18n::tr_mark("Remember window size and position"),
            pos,
            config::REMEMBER_WINDOW.1,
        )
        .stub_toggle(
            config::ON_TOP.0,
            i18n::tr_mark("Keep window above other windows"),
            top,
            config::ON_TOP.1,
        )
        .choice_labeled(
            config::FIT,
            i18n::tr_mark("Resize window to fit video"),
            i18n::tr_mark("When a video starts, size the window to the video (at most 90 % of the screen). Not while full screen or maximized, and not for windows your window manager tiles."),
            c.fit(),
            &config::FIT_CHOICES,
            &[
                i18n::tr("Never"),
                i18n::tr("Always"),
                i18n::tr("First video only"),
            ],
        )
        .header(i18n::tr_mark("Hints"))
        .toggle(
            "interface.hint_chapter_thumbnails",
            i18n::tr_mark("Suggest seek-bar frame previews"),
            i18n::tr_mark("Frame previews on the seek bar come from the Chapter Thumbnails extension. Without it, the first hover over the seek bar of a video offers to install it (once per session)."),
            c.interface.hint_chapter_thumbnails,
        );
    // Home widgets (src/homeview.rs): the same list as Customize Home on the Home screen.
    r.section(
        i18n::tr_mark("Home"),
        i18n::tr_mark("Widgets on the Home screen, in order. Customize Home on the Home screen edits the same list."),
        &[
            ("home.customize", i18n::tr("Customize on Home")),
            ("home.reset", i18n::tr("Reset to default")),
        ],
    );
    for w in crate::homeview::rows() {
        let crate::homeview::SettingsRow {
            id,
            title_en,
            title_loc,
            on,
            size,
            sizes,
        } = w;
        r.push_localized(
            &format!("home.{id}.on"),
            &title_en,
            &title_loc,
            "",
            "",
            "toggle",
            on.to_string(),
        );
        if sizes.len() > 1 {
            let o: Vec<&str> = sizes.iter().map(String::as_str).collect();
            r.seg(
                &format!("home.{id}.size"),
                i18n::tr_mark("Size"),
                i18n::tr_mark("S is ⅓ of the row, M is ⅔, L is full width."),
                &size,
                &o,
            )
            .depends(on);
        }
        // Keep actions as canonical English strings expected by homeview::setting.
        r.buttons_with_actions(
            &format!("home.{id}.move"),
            i18n::tr_mark("Position"),
            "",
            &["Move up", "Move down"],
            &[i18n::tr("Move up"), i18n::tr("Move down")],
        );
        r.depends(true);
    }

    // ---------- Privacy ----------
    let scrobbler_label = match scrobbler_action(c) {
        "Install" => i18n::tr("Install"),
        "Enable" => i18n::tr("Enable"),
        _ => i18n::tr("Settings"),
    };
    r.cat("Privacy")
        .header(i18n::tr_mark("History"))
        .toggle(
            "playback.resume",
            i18n::tr_mark("Remember the playback position"),
            i18n::tr_mark("Continue every file where you left off."),
            c.playback.resume,
        )
        .action(
            "privacy.recent",
            i18n::tr_mark("Clear recent files"),
            i18n::tr_mark("Forget the list on the start screen."),
            i18n::tr("Clear"),
        )
        .action(
            "privacy.watch_later",
            i18n::tr_mark("Clear resume positions"),
            i18n::tr_mark("Forget where you left off in every file."),
            i18n::tr("Clear"),
        )
        .toggle(
            "library.history",
            i18n::tr_mark("Keep a play history"),
            i18n::tr_mark("Count the songs and videos you play, on this computer only. Smart playlists such as Top this week and Most played are built from it."),
            c.library.history,
        )
        .action(
            "privacy.plays",
            i18n::tr_mark("Clear play history"),
            i18n::tr_mark("Forget which files you played and how often. Smart playlists start over (asks first)."),
            i18n::tr("Clear"),
        )
        .action(
            "privacy.bookmarks",
            i18n::tr_mark("Clear bookmarks"),
            i18n::tr_mark("Delete every saved bookmark and its saved frame (asks first)."),
            i18n::tr("Clear"),
        )
        .header(i18n::tr_mark("Scrobbling"))
        .action(
            "privacy.scrobbler",
            i18n::tr_mark("Submit played tracks to Last.fm / ListenBrainz"),
            scrobbler_info(c),
            scrobbler_label,
        );

    // ---------- Controls (#92): Seeking & Steps, Keyboard Shortcuts, Mouse, Remotes ----------
    let speed_steps: Vec<String> = crate::config::SPEED_STEPS
        .iter()
        .map(|s| schema::speed_step_label(*s))
        .collect();
    let speed_steps: Vec<&str> = speed_steps.iter().map(String::as_str).collect();
    let short_skip_labels = [
        i18n::tr1("{} s", 3),
        i18n::tr1("{} s", 5),
        i18n::tr1("{} s", 10),
        i18n::tr1("{} s", 15),
        i18n::tr1("{} s", 30),
    ];
    let short_skip_refs: Vec<&str> = short_skip_labels.iter().map(String::as_str).collect();
    let long_skip_labels = [
        i18n::tr1("{} s", 30),
        i18n::tr1("{} s", 60),
        i18n::tr1("{} s", 120),
        i18n::tr1("{} s", 300),
    ];
    let long_skip_refs: Vec<&str> = long_skip_labels.iter().map(String::as_str).collect();
    r.cat("Seeking & Steps")
        .header(i18n::tr_mark("Seeking"))
        .choice_labeled(
            "controls.short_skip",
            i18n::tr_mark("Short skip"),
            i18n::tr_mark("Seek step for ← and →."),
            &format!("{} s", c.controls.short_skip),
            &["3 s", "5 s", "10 s", "15 s", "30 s"],
            &short_skip_refs,
        )
        .choice_labeled(
            "controls.long_skip",
            i18n::tr_mark("Long skip"),
            i18n::tr_mark("Seek step for Shift + ← and →."),
            &format!("{} s", c.controls.long_skip),
            &["30 s", "60 s", "120 s", "300 s"],
            &long_skip_refs,
        )
        .toggle(
            "playback.precise_seek",
            i18n::tr_mark("Seek precisely"),
            i18n::tr_mark("Land on the exact frame instead of the nearest keyframe. Slower on some files."),
            c.playback.precise_seek,
        )
        .header(i18n::tr_mark("Volume and speed"))
        .choice(
            "audio.volume_step",
            i18n::tr_mark("Volume step"),
            i18n::tr_mark("Volume change for ↑ and ↓."),
            &format!("{} %", c.audio.volume_step),
            &["1 %", "2 %", "5 %", "10 %"],
        )
        .choice(
            "controls.speed_step",
            i18n::tr_mark("Speed step"),
            i18n::tr_mark("Speed change for < and >, the side panel's speed slider, and the scroll wheel when it is set to Speed (Mouse)."),
            &schema::get(c, "controls.speed_step"),
            &speed_steps,
        );

    r.cat("Keyboard Shortcuts").header(i18n::tr_mark("Player"));
    for (t, k) in crate::keymap::rows() {
        r.push("", t, "", "key", k.into());
    }
    let plug_keys = crate::plugins::plugin_shortcuts(c);
    if !plug_keys.is_empty() {
        r.cat("Keyboard Shortcuts")
            .header(i18n::tr_mark("Extensions"));
        for ps in plug_keys {
            let info = if ps.default_shortcut.is_empty() {
                String::new()
            } else {
                i18n::tr_fmt(
                    "Default: {key} (leave blank to disable)",
                    &[("key", &ps.default_shortcut)],
                )
            };
            r.text(
                &format!("shortcut.{}|{}", ps.plugin_id, ps.command),
                &ps.label,
                &info,
                &ps.shortcut,
                &ps.default_shortcut,
            );
        }
    }

    let action_keys: Vec<&str> = crate::mouse::ACTIONS.iter().map(|(id, _)| *id).collect();
    let action_labels: Vec<&str> = crate::mouse::ACTIONS
        .iter()
        .map(|(_, l)| i18n::tr(l))
        .collect();
    let wheel_keys: Vec<&str> = crate::mouse::WHEEL.iter().map(|(id, _)| *id).collect();
    let wheel_labels: Vec<&str> = crate::mouse::WHEEL
        .iter()
        .map(|(_, l)| i18n::tr(l))
        .collect();
    r.cat("Mouse").header(i18n::tr_mark("Buttons on the video"));
    for (_, id, title) in crate::mouse::BUTTONS {
        let info = match id {
            "controls.mouse_click" => i18n::tr_mark("A double-click also counts as two clicks."),
            "controls.mouse_back" | "controls.mouse_forward" => {
                i18n::tr_mark("The side buttons of mice that have them.")
            }
            _ => "",
        };
        r.choice_labeled(
            id,
            title,
            info,
            &schema::get(c, id),
            &action_keys,
            &action_labels,
        );
    }
    r.header(i18n::tr_mark("Scroll wheel"))
        .choice_labeled(
            "controls.wheel",
            i18n::tr_mark("Scroll wheel"),
            i18n::tr_mark("What turning the wheel over the video does: volume by the volume step, speed by the speed step, seeking by the short skip (Seeking & Steps)."),
            &schema::get(c, "controls.wheel"),
            &wheel_keys,
            &wheel_labels,
        )
        .toggle(
            "controls.wheel_reverse",
            i18n::tr_mark("Reverse scroll direction"),
            i18n::tr_mark("Scrolling down raises the volume or speed and seeks forward."),
            c.controls.wheel_reverse,
        )
        .depends(c.controls.wheel != "none")
        .header(i18n::tr_mark("Fixed actions"));
    for (t, k) in crate::keymap::MOUSE
        .iter()
        .filter(|(_, k)| !matches!(*k, "Click" | "Double-click"))
    {
        r.push("", t, "", "key", i18n::tr_dyn(k).into_owned());
    }

    // The phone remote is the Remote Control extension: a pointer with Install / Enable /
    // Settings, like the seek-bar hint for Chapter Thumbnails.
    let (rc_info, rc_label) = match remote_control_action(c) {
        Some(RemoteAction::Install) => (
            i18n::tr_mark("Control Vivi from a phone or tablet browser on the same network (QR pairing, PIN). Installs the Remote Control extension."),
            i18n::tr("Install"),
        ),
        Some(RemoteAction::Enable) => (
            i18n::tr_mark("Control Vivi from a phone or tablet browser on the same network (QR pairing, PIN). The Remote Control extension is installed but off."),
            i18n::tr("Enable"),
        ),
        None => (
            i18n::tr_mark("Remote Control is on: pair a phone, change the port or the PIN in its settings."),
            i18n::tr("Settings…"),
        ),
    };
    r.cat("Remotes")
        .header(i18n::tr_mark("Phone or tablet"))
        .action(
            REMOTE_CONTROL_ROW,
            i18n::tr_mark("Phone remote control"),
            rc_info,
            rc_label,
        )
        .header(i18n::tr_mark("AI agents and scripts"))
        .toggle(
            "general.remote_control",
            i18n::tr_mark("Allow AI agents and scripts"),
            i18n::tr_mark("Open a local control socket for vivi-mcp (MCP server for AI agents). Off: agents and scripts are refused at once."),
            schema::get(c, "general.remote_control") == "true",
        );
    let found = mcp_clients::detect_here();
    if found.is_empty() {
        r.push(
            "",
            i18n::tr_mark("Connect to…"),
            i18n::tr_mark("Claude Desktop, Cursor and VS Code were not found. Add vivi-mcp by hand from viviplayer.app/ai-agents.html, or with the Add to Cursor / Add to VS Code buttons there."),
            "info",
            String::new(),
        );
    } else {
        r.header(i18n::tr_mark("Connect to…"));
        for d in found {
            let path = d.config.display().to_string();
            let (info_en, info_loc, label) = if d.connected {
                (
                    format!("vivi-mcp is already in {path}."),
                    i18n::tr_fmt("vivi-mcp is already in {path}.", &[("path", &path)]),
                    i18n::tr("Connected"),
                )
            } else {
                (
                    format!("Add a vivi-mcp entry to {path} (a .bak backup is kept)."),
                    i18n::tr_fmt(
                        "Add a vivi-mcp entry to {path} (a .bak backup is kept).",
                        &[("path", &path)],
                    ),
                    i18n::tr("Connect"),
                )
            };
            r.push_localized(
                &format!("mcp.connect.{}", d.client.id()),
                d.client.name(),
                d.client.name(),
                &info_en,
                &info_loc,
                "action",
                label.into(),
            );
        }
    }

    // ---------- Playback ----------
    let speed_labels = ["0.25", "0.5", "0.75", "1", "1.25", "1.5", "1.75", "2"];
    let sleep_labels = [
        i18n::tr("Off").to_string(),
        i18n::tr1("{} s", 60),
        i18n::tr1("{} s", 120),
    ];
    let sleep_label_refs: Vec<&str> = sleep_labels.iter().map(String::as_str).collect();
    r.cat("Playback")
        .header(i18n::tr_mark("Startup"))
        .slider(
            "playback.speed",
            i18n::tr_mark("Default playback speed"),
            i18n::tr_mark("Speed of every file when it opens."),
            c.playback.speed,
            (0.25, 2.0, 0.05),
            &speed_labels,
        )
        .stub_toggle(
            config::AUTOPLAY.0,
            i18n::tr_mark("Start playing as soon as a file opens"),
            i18n::tr_mark("Off: files open paused, ready to play."),
            config::AUTOPLAY.1,
        )
        .header(i18n::tr_mark("Online video"))
        .choice_labeled(
            "playback.quality",
            i18n::tr_mark("Preferred video quality"),
            i18n::tr_mark("Quality picked for online videos (links and streams played with yt-dlp)."),
            &c.playback.quality,
            &["Best available", "2160p", "1080p", "720p", "480p", "Audio only"],
            &[
                i18n::tr("Best available"),
                "2160p",
                "1080p",
                "720p",
                "480p",
                i18n::tr("Audio only"),
            ],
        )
        .header(i18n::tr_mark("Order"))
        .seg_labeled(
            "playback.repeat",
            i18n::tr_mark("Repeat"),
            i18n::tr_mark("Off, repeat the current file, or repeat the whole queue."),
            &c.playback.repeat,
            &["Off", "One", "All"],
            &[
                i18n::tr("Off"),
                i18n::tr("One"),
                i18n::tr("All"),
            ],
        )
        .header(i18n::tr_mark("Sleep timer"))
        .slider(
            "playback.sleep_fade",
            i18n::tr_mark("Fade out before pausing"),
            i18n::tr_mark("The sleep timer (side panel → Playback) lowers the volume over this many seconds, then pauses and restores it. Off pauses at once."),
            c.playback.sleep_fade as f64,
            (0.0, 120.0, 5.0),
            &sleep_label_refs,
        )
        .header(i18n::tr_mark("Karaoke"))
        .choice_labeled(
            "karaoke.style",
            i18n::tr_mark("Karaoke text style"),
            i18n::tr_mark("Stage centres the current line and scrolls smoothly; Classic shows two lines with word or line fill; Neon pulses with the music."),
            config::normalize_karaoke_style(&c.karaoke.style),
            &config::KARAOKE_STYLES,
            &config::KARAOKE_STYLES.map(i18n::tr),
        )
        .choice_labeled(
            "karaoke.background",
            i18n::tr_mark("Karaoke background"),
            i18n::tr_mark("Behind the lyrics: None, blurred breathing Cover art, or any music visualizer mode dimmed under the text."),
            config::normalize_karaoke_background(&c.karaoke.background),
            &config::KARAOKE_BACKGROUNDS,
            &config::KARAOKE_BACKGROUNDS.map(i18n::tr),
        )
        .toggle(
            "karaoke.keep_pitch",
            i18n::tr_mark("Keep pitch shift across tracks"),
            i18n::tr_mark("Keep the current semitone pitch shift when opening the next track instead of resetting to 0 st."),
            c.karaoke.keep_pitch,
        )
        .section(
            i18n::tr_mark("Per-show presets"),
            i18n::tr_mark("Subtitle and audio adjustments saved for a show from the side panel → Subtitles."),
            &[],
        );
    if c.presets.is_empty() {
        r.push(
            "",
            i18n::tr_mark("No presets yet. Save one from the side panel → Subtitles."),
            "",
            "info",
            String::new(),
        );
    }
    for (k, p) in &c.presets {
        let sub_delay = format!("{:+.2}", p.sub_delay);
        let audio_delay = format!("{:+.2}", p.audio_delay);
        let sub_scale = format!("{:.1}", p.sub_scale);
        let sub_lang = if p.sub_lang.is_empty() {
            "-"
        } else {
            &p.sub_lang
        };
        let audio_lang = if p.audio_lang.is_empty() {
            "-"
        } else {
            &p.audio_lang
        };
        let info_en = format!(
            "Subtitle delay {sub_delay} s · audio delay {audio_delay} s · subtitle size {sub_scale} · subtitle position {} · subtitle language {sub_lang} · audio language {audio_lang}",
            p.sub_pos,
        );
        let info_loc = i18n::tr_fmt(
            "Subtitle delay {sub_delay} s · audio delay {audio_delay} s · subtitle size {sub_scale} · subtitle position {sub_pos} · subtitle language {sub_lang} · audio language {audio_lang}",
            &[
                ("sub_delay", &sub_delay),
                ("audio_delay", &audio_delay),
                ("sub_scale", &sub_scale),
                ("sub_pos", &p.sub_pos),
                ("sub_lang", &sub_lang),
                ("audio_lang", &audio_lang),
            ],
        );
        r.push_localized(
            &format!("preset.delete:{k}"),
            k,
            k,
            &info_en,
            &info_loc,
            "action",
            i18n::tr("Delete").into(),
        );
    }

    // ---------- Video ----------
    r.cat("Video")
        .header(i18n::tr_mark("Output"))
        .toggle(
            "video.enabled",
            i18n::tr_mark("Enable video"),
            i18n::tr_mark("Off plays only the sound of video files."),
            c.video.enabled,
        )
        .toggle(
            "video.stop_screensaver",
            i18n::tr_mark("Stop the screensaver during playback"),
            i18n::tr_mark("Keep the screen on while a video plays."),
            c.video.stop_screensaver,
        )
        .section(
            i18n::tr_mark("Picture"),
            i18n::tr_mark("Starting values for every video. 0 leaves the picture as it is."),
            &[("video.reset_picture", i18n::tr("Reset picture"))],
        )
        .slider(
            "video.hue",
            i18n::tr_mark("Hue"),
            i18n::tr_mark("Shifts all colors around the color wheel."),
            c.video.hue as f64,
            (-100.0, 100.0, 1.0),
            &pct,
        )
        .slider(
            "video.brightness",
            i18n::tr_mark("Brightness"),
            "",
            c.video.brightness as f64,
            (-100.0, 100.0, 1.0),
            &pct,
        )
        .slider(
            "video.contrast",
            i18n::tr_mark("Contrast"),
            "",
            c.video.contrast as f64,
            (-100.0, 100.0, 1.0),
            &pct,
        )
        .slider(
            "video.saturation",
            i18n::tr_mark("Saturation"),
            i18n::tr_mark("How strong the colors are; -100 is black and white."),
            c.video.saturation as f64,
            (-100.0, 100.0, 1.0),
            &pct,
        )
        .slider(
            "video.gamma",
            i18n::tr_mark("Gamma"),
            i18n::tr_mark("Brightens or darkens the mid-tones."),
            c.video.gamma as f64,
            (-100.0, 100.0, 1.0),
            &pct,
        )
        .header(i18n::tr_mark("Framing"))
        .choice_labeled(
            "video.aspect",
            i18n::tr_mark("Aspect ratio"),
            i18n::tr_mark("Show the picture in this shape. Automatic uses the video's own."),
            &aspect_label(&c.video.aspect),
            &["Automatic", "16:9", "4:3", "21:9", "2.35:1", "1:1"],
            &[
                i18n::tr("Automatic"),
                "16:9",
                "4:3",
                "21:9",
                "2.35:1",
                "1:1",
            ],
        )
        .choice_labeled(
            "video.deinterlace",
            i18n::tr_mark("Deinterlacing"),
            i18n::tr_mark("Remove the comb-like lines of interlaced video (TV recordings, DVDs). Automatic only does it for interlaced video."),
            &schema::get(c, "video.deinterlace"),
            &schema::keys(schema::AUTO_ALWAYS_OFF),
            &schema::labels(schema::AUTO_ALWAYS_OFF),
        )
        .header(i18n::tr_mark("Snapshots"))
        .path(
            "video.screenshot_dir",
            i18n::tr_mark("Save snapshots to"),
            i18n::tr_mark("Folder for snapshots of the video."),
            &c.video.screenshot_dir,
        )
        .seg_labeled(
            "video.screenshot_format",
            i18n::tr_mark("Format"),
            i18n::tr_mark("PNG keeps every pixel; JPG and WebP files are smaller."),
            &schema::get(c, "video.screenshot_format"),
            &schema::keys(schema::SNAPSHOT_FORMAT),
            &schema::labels(schema::SNAPSHOT_FORMAT),
        );

    // ---------- Audio ----------
    let mut dev_keys: Vec<&str> = vec!["auto"];
    dev_keys.extend(devices.iter().map(String::as_str).filter(|d| *d != "auto"));
    let mut dev_labels: Vec<&str> = vec![i18n::tr(schema::AUDIO_DEVICE[0].1)];
    dev_labels.extend(devices.iter().map(String::as_str).filter(|d| *d != "auto"));
    let rg_keys: Vec<&str> = config::REPLAYGAIN.iter().map(|(id, _)| *id).collect();
    let rg_labels: Vec<&str> = config::REPLAYGAIN
        .iter()
        .map(|(_, l)| i18n::tr(l))
        .collect();
    let rg_on = c.audio.replaygain != "off";
    let crossfade_labels = [
        i18n::tr("Off").to_string(),
        i18n::tr1("{} s", 6),
        i18n::tr1("{} s", 12),
    ];
    let crossfade_label_refs: Vec<&str> = crossfade_labels.iter().map(String::as_str).collect();
    r.cat("Audio")
        .header(i18n::tr_mark("Output"))
        .toggle(
            "audio.enabled",
            i18n::tr_mark("Enable audio"),
            i18n::tr_mark("Off plays video without sound."),
            c.audio.enabled,
        )
        .choice_labeled(
            "audio.device",
            i18n::tr_mark("Output device"),
            i18n::tr_mark("Where the sound plays. System default follows your desktop's choice."),
            &schema::get(c, "audio.device"),
            &dev_keys,
            &dev_labels,
        )
        .header(i18n::tr_mark("Volume"))
        .slider(
            "audio.volume_max",
            i18n::tr_mark("Maximum volume"),
            i18n::tr_mark("How far the volume goes. Above 100% makes quiet files louder but may distort."),
            c.audio.volume_max as f64,
            (100.0, 300.0, 10.0),
            &["100%", "200%", "300%"],
        )
        .slider(
            "audio.startup_volume",
            i18n::tr_mark("Startup volume"),
            i18n::tr_mark("Volume when Vivi starts."),
            c.audio.startup_volume as f64,
            (0.0, 100.0, 5.0),
            &["0%", "50%", "100%"],
        )
        .header(i18n::tr_mark("Volume leveling"))
        .choice_labeled(
            "audio.replaygain",
            i18n::tr_mark("ReplayGain"),
            i18n::tr_mark("Even out the volume between tracks with the ReplayGain tags in the files: per track, or per album so an album keeps its own dynamics. Album uses the track value where a file has no album value."),
            &schema::get(c, "audio.replaygain"),
            &rg_keys,
            &rg_labels,
        )
        .slider(
            "audio.preamp",
            i18n::tr_mark("Preamp (dB)"),
            i18n::tr_mark("Added to the ReplayGain value."),
            c.audio.preamp,
            (-15.0, 15.0, 0.5),
            &["−15 dB", "0 dB", "+15 dB"],
        )
        .depends(rg_on)
        .toggle(
            "audio.prevent_clipping",
            i18n::tr_mark("Prevent clipping"),
            i18n::tr_mark("Lower the gain where ReplayGain would push the peaks of a track past full scale."),
            c.audio.prevent_clipping,
        )
        .depends(rg_on)
        .slider(
            "audio.untagged_gain",
            i18n::tr_mark("Files without tags (dB)"),
            i18n::tr_mark("Gain for files that have no ReplayGain tags."),
            c.audio.untagged_gain,
            (-15.0, 15.0, 0.5),
            &["−15 dB", "0 dB", "+15 dB"],
        )
        .depends(rg_on)
        .toggle(
            "audio.normalize",
            i18n::tr_mark("Normalize loudness"),
            i18n::tr_mark("Make quiet and loud passages more even while playing (dynamic range compression)."),
            c.audio.normalize,
        )
        .header(i18n::tr_mark("Between tracks"))
        .toggle(
            "audio.gapless",
            i18n::tr_mark("Gapless playback"),
            i18n::tr_mark("Play music tracks back to back without a gap. Video and streams are not affected."),
            c.audio.gapless,
        )
        .slider(
            "audio.crossfade_secs",
            i18n::tr_mark("Crossfade (s)"),
            i18n::tr_mark("Fade the ending track out and the next one in, half of this time each (a short dip, not an overlap). Music only; skipped between tracks of the same album while gapless playback is on."),
            c.audio.crossfade_secs as f64,
            (0.0, config::CROSSFADE_MAX as f32, 1.0),
            &crossfade_label_refs,
        )
        .header(i18n::tr_mark("Tracks"))
        .text(
            "audio.language",
            i18n::tr_mark("Preferred audio language"),
            i18n::tr_mark("Language codes in order of preference, separated by commas, e.g. uk,en."),
            &c.audio.language,
            i18n::tr("e.g. uk,en"),
        )
        .advanced()
        .slider(
            "audio.delay",
            i18n::tr_mark("Default audio delay (s)"),
            i18n::tr_mark("Shift the sound of every file by this much; per-show presets can override it."),
            c.audio.delay,
            (-2.0, 2.0, 0.05),
            &[],
        );

    // ---------- Subtitles ----------
    let sub_on = c.subtitles.enabled;
    r.cat("Subtitles")
        .header(i18n::tr_mark("Tracks and languages"))
        .toggle(
            "subtitles.enabled",
            i18n::tr_mark("Enable subtitles"),
            i18n::tr_mark("Show subtitles when a file has them."),
            sub_on,
        )
        .text(
            "subtitles.language",
            i18n::tr_mark("Preferred language"),
            i18n::tr_mark("Language codes in order of preference, separated by commas, e.g. uk,en."),
            &c.subtitles.language,
            i18n::tr("e.g. uk,en"),
        )
        .choice_labeled(
            "subtitles.encoding",
            i18n::tr_mark("Text encoding"),
            i18n::tr_mark("Character set of text subtitles; Detect automatically suits most files. Change it when letters show up garbled."),
            &schema::get(c, "subtitles.encoding"),
            &schema::keys(schema::SUB_ENCODING),
            &schema::labels(schema::SUB_ENCODING),
        )
        .header(i18n::tr_mark("Loading subtitles"))
        .choice_labeled(
            "subtitles.auto_load",
            i18n::tr_mark("Load subtitle files automatically"),
            i18n::tr_mark("Load subtitle files (.srt, .ass, …) found next to the video."),
            &schema::get(c, "subtitles.auto_load"),
            &schema::keys(schema::SUB_AUTO),
            &schema::labels(schema::SUB_AUTO),
        )
        .section(
            i18n::tr_mark("Appearance"),
            i18n::tr_mark("Text subtitles only; styled (ASS) subtitles keep their own look."),
            &[],
        )
        .text(
            "subtitles.font",
            i18n::tr_mark("Font"),
            i18n::tr_mark("Font family name, e.g. Noto Sans."),
            &c.subtitles.font,
            "sans-serif",
        )
        .slider(
            "subtitles.scale",
            i18n::tr_mark("Font size"),
            i18n::tr_mark("1.0 is the normal size."),
            c.subtitles.scale,
            (0.5, 3.0, 0.1),
            &[],
        )
        .toggle("subtitles.bold", i18n::tr_mark("Bold"), "", c.subtitles.bold)
        .color(
            "subtitles.color",
            i18n::tr_mark("Text color"),
            i18n::tr_mark("Other colors can be set as #RRGGBB in config.toml."),
            &c.subtitles.color,
            &SUB_TEXT_COLORS,
        )
        .slider(
            "subtitles.opacity",
            i18n::tr_mark("Text opacity"),
            i18n::tr_mark("Opacity of the text color."),
            c.subtitles.opacity as f64,
            (0.0, 100.0, 5.0),
            &["0%", "50%", "100%"],
        )
        .choice_labeled(
            "subtitles.outline",
            i18n::tr_mark("Outline thickness"),
            i18n::tr_mark("Border around the letters."),
            outline_label(c.subtitles.outline),
            &["None", "Thin", "Normal", "Thick"],
            &[
                i18n::tr("None"),
                i18n::tr("Thin"),
                i18n::tr("Normal"),
                i18n::tr("Thick"),
            ],
        )
        .color(
            "subtitles.outline_color",
            i18n::tr_mark("Outline color"),
            i18n::tr_mark("Other colors can be set as #RRGGBB in config.toml."),
            &c.subtitles.outline_color,
            &SUB_OUTLINE_COLORS,
        )
        .toggle(
            "subtitles.shadow",
            i18n::tr_mark("Shadow"),
            i18n::tr_mark("Drop shadow under the text."),
            c.subtitles.shadow,
        )
        .advanced()
        .slider(
            "subtitles.position",
            i18n::tr_mark("Vertical position"),
            i18n::tr_mark("100 is the bottom edge of the picture; lower values move subtitles up."),
            c.subtitles.position as f64,
            (50.0, 150.0, 1.0),
            &[],
        );

    // ---------- Library ----------
    library_folders(&mut r);
    let (cache_info_en, cache_info_loc) = image_cache_info();
    r.header(i18n::tr_mark("Metadata and artwork"))
        .toggle(
            "library.thumbnails",
            i18n::tr_mark("Thumbnails"),
            i18n::tr_mark("Make video thumbnails and album covers with ffmpeg (if installed), cached in ~/.cache/vivi/thumbs."),
            c.library.thumbnails,
        )
        .advanced()
        .push_localized(
            "library.clear_thumbs",
            i18n::tr_mark("Clear image cache"),
            i18n::tr("Clear image cache"),
            &cache_info_en,
            &cache_info_loc,
            "action",
            i18n::tr("Clear").into(),
        )
        .stub_toggle(
            config::HIDDEN_FILES.0,
            i18n::tr_mark("Include hidden files"),
            i18n::tr_mark("Also add files whose names start with a dot."),
            config::HIDDEN_FILES.1,
        );

    // ---------- Network ----------
    r.cat("Network")
        .header(i18n::tr_mark("Buffering"))
        .choice_labeled(
            "network.buffering",
            i18n::tr_mark("Buffering"),
            i18n::tr_mark(
                "How much of a stream is loaded ahead: Low 32 MiB, Normal 150 MiB, High 512 MiB.",
            ),
            &c.network.buffering,
            &["Low", "Normal", "High"],
            &[i18n::tr("Low"), i18n::tr("Normal"), i18n::tr("High")],
        )
        .choice_labeled(
            "network.cache",
            i18n::tr_mark("Cache"),
            i18n::tr_mark("Keep a read-ahead cache. Automatic uses it for network streams only."),
            &schema::get(c, "network.cache"),
            &schema::keys(schema::AUTO_ALWAYS_OFF),
            &schema::labels(schema::AUTO_ALWAYS_OFF),
        )
        .slider(
            "network.cache_secs",
            i18n::tr_mark("Read ahead (s)"),
            i18n::tr_mark("Seconds of a stream to load ahead."),
            c.network.cache_secs as f64,
            (5.0, 600.0, 5.0),
            &[],
        )
        .header(i18n::tr_mark("Proxy"))
        .text(
            "network.http_proxy",
            i18n::tr_mark("HTTP proxy"),
            i18n::tr_mark("e.g. http://host:3128. Empty uses no proxy."),
            &c.network.http_proxy,
            i18n::tr("System proxy"),
        )
        .header(i18n::tr_mark("Security"))
        .toggle(
            "network.tls_verify",
            i18n::tr_mark("Verify certificates against the system trust store"),
            i18n::tr_mark("Refuse HTTPS streams whose certificate the system does not trust."),
            c.network.tls_verify,
        )
        .advanced()
        .text(
            "network.user_agent",
            i18n::tr_mark("User agent"),
            i18n::tr_mark("How Vivi introduces itself to web servers. Empty uses mpv's default."),
            &c.network.user_agent,
            "",
        );

    // ---------- Performance ----------
    r.cat("Performance")
        .header(i18n::tr_mark("Decoding"))
        .choice_labeled(
            "playback.hwdec",
            i18n::tr_mark("Hardware-accelerated decoding"),
            i18n::tr_mark("Decode video on the graphics card. Automatic (safe) uses it where it is known to work; Off decodes on the processor."),
            &schema::get(c, "playback.hwdec"),
            &schema::keys(schema::HWDEC),
            &schema::labels(schema::HWDEC),
        )
        .choice_labeled(
            "performance.skip_loop_filter",
            i18n::tr_mark("Skip the H.264 loop filter"),
            i18n::tr_mark("Faster decoding of H.264 video on slow systems, at some cost in picture quality."),
            &schema::get(c, "performance.skip_loop_filter"),
            &schema::keys(schema::LOOP_FILTER),
            &schema::labels(schema::LOOP_FILTER),
        )
        .slider(
            "performance.threads",
            i18n::tr_mark("Decoding threads"),
            i18n::tr_mark("0 picks the number automatically."),
            c.performance.threads as f64,
            (0.0, 16.0, 1.0),
            &[],
        )
        .header(i18n::tr_mark("Smooth playback"))
        .toggle(
            "performance.framedrop",
            i18n::tr_mark("Drop frames when the system can't keep up"),
            i18n::tr_mark("Keeps the picture in time with the sound on slow systems."),
            c.performance.framedrop,
        )
        .advanced()
        .choice_labeled(
            "performance.video_sync",
            i18n::tr_mark("Clock synchronisation"),
            i18n::tr_mark("What keeps the video in time: the sound, or the display's refresh rate."),
            &schema::get(c, "performance.video_sync"),
            &schema::keys(schema::VIDEO_SYNC),
            &schema::labels(schema::VIDEO_SYNC),
        );

    // ---------- Recording ----------
    r.cat("Recording").header(i18n::tr_mark("Recording")).path(
        "recording.dir",
        i18n::tr_mark("Save recordings to"),
        i18n::tr_mark("Where recordings of live streams (R) are saved. Empty: your Videos folder."),
        &c.recording.dir,
    );

    // ---------- Extensions ----------
    extensions_page(&mut r);

    r.v.into_iter()
        .zip(r.en)
        .map(|((row, adv), en)| (row, adv, en))
        .collect()
}

/// "10 s" / "5 %" → 10 / 5.
pub(crate) fn lead_num(v: &str) -> u32 {
    v.split_whitespace()
        .next()
        .and_then(|n| n.parse().ok())
        .unwrap_or(5)
}

pub(crate) fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// Label of `interface.theme` for the Settings segmented control.
/// "oled" is "OLED"; anything else is the stored word with a capital first letter.
pub(crate) fn theme_label(s: &str) -> String {
    match s.trim().to_ascii_lowercase().as_str() {
        "oled" => "OLED".into(),
        "dark" => "Dark".into(),
        "light" => "Light".into(),
        "system" => "System".into(),
        _ => cap(s.trim()),
    }
}

pub(crate) fn aspect_label(v: &str) -> String {
    if v == "no" || v.is_empty() {
        "Automatic".into()
    } else {
        v.into()
    }
}

pub(crate) fn outline_label(v: f64) -> &'static str {
    match v {
        x if x <= 0.0 => "None",
        x if x < 2.5 => "Thin",
        x if x < 4.5 => "Normal",
        _ => "Thick",
    }
}

pub(crate) fn filtered(
    c: &Config,
    devices: &[String],
    cat: i32,
    search: &str,
    advanced: bool,
) -> Vec<SettingRow> {
    filter_rows(all_rows_with_search(c, devices), cat, search, advanced)
}

fn filter_rows(
    all: Vec<(SettingRow, bool, SearchText)>,
    cat: i32,
    search: &str,
    advanced: bool,
) -> Vec<SettingRow> {
    let q = search.trim().to_lowercase();
    let (_, catname) = CATEGORIES
        .get(cat as usize)
        .copied()
        .unwrap_or(CATEGORIES[0]);
    if !q.is_empty() {
        // Matches grouped by page, one card each (the page name is the card's title).
        let mut out: Vec<SettingRow> = Vec::new();
        for (r, _, en) in all {
            let loc_cat = crate::i18n::tr_dyn(&r.category);
            let hit = !matches!(r.kind.as_str(), "header" | "info" | "empty")
                && (r.title.to_lowercase().contains(&q)
                    || r.info.to_lowercase().contains(&q)
                    || loc_cat.to_lowercase().contains(&q)
                    || en.title.to_lowercase().contains(&q)
                    || en.info.to_lowercase().contains(&q)
                    || en.category.to_lowercase().contains(&q));
            if !hit {
                continue;
            }
            if out.last().is_none_or(|l| l.category != r.category) {
                let mut h = r.clone();
                (h.id, h.title, h.info, h.kind) = (
                    "".into(),
                    loc_cat.as_ref().into(),
                    "".into(),
                    "header".into(),
                );
                h.options = ModelRc::default();
                h.labels = ModelRc::default();
                h.actions = ModelRc::default();
                out.push(h);
            }
            let mut r = r;
            r.nested = false; // shown on its own, not under its parent
            out.push(r);
        }
        return cards(out);
    }
    let rows: Vec<_> = all
        .into_iter()
        .filter(|(r, _, _)| r.category == catname && !(r.nested && !r.enabled))
        .collect();
    let mut out: Vec<SettingRow> = rows
        .iter()
        .filter(|(_, a, _)| !a)
        .map(|(r, _, _)| r.clone())
        .collect();
    if rows.iter().any(|(_, a, _)| *a) {
        let mut bar = rows[0].0.clone();
        bar.id = "".into();
        bar.title = crate::i18n::tr("Advanced Options").into();
        bar.info = "".into();
        bar.kind = "advanced".into();
        bar.options = ModelRc::default();
        bar.labels = ModelRc::default();
        bar.actions = ModelRc::default();
        out.push(bar);
        if advanced {
            out.extend(
                rows.iter()
                    .filter(|(_, a, _)| *a)
                    .map(|(r, _, _)| r.clone()),
            );
        }
    }
    cards(out)
}

/// Group rows into cards: a header opens one ("head"), the rows after it are its body
/// ("row"; a body without a header starts with "first"), and the last row before the
/// next header, the Advanced Options bar or the end closes it (`card_end`).
/// `ui/settings.slint` (`Row`) draws the card from these.
pub(crate) fn cards(mut rows: Vec<SettingRow>) -> Vec<SettingRow> {
    let mut open = false;
    for i in 0..rows.len() {
        let kind = rows[i].kind.clone();
        let (card, closes) = match kind.as_str() {
            "header" => ("head", true),
            "advanced" | "plugin" | "package" => ("", true),
            _ if open => ("row", false),
            _ => ("first", false),
        };
        if closes && open && i > 0 {
            rows[i - 1].card_end = true;
        }
        rows[i].card = card.into();
        rows[i].card_end = false;
        open = !card.is_empty();
    }
    if open {
        if let Some(l) = rows.last_mut() {
            l.card_end = true;
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_search_matches_both_english_and_localized_terms() {
        let _guard = crate::i18n::TestLocaleGuard::set("zh-CN");
        let c = Config::default();

        let en_hits = filtered(&c, &[], 0, "Language", false);
        assert!(
            en_hits.iter().any(|r| r.id.as_str() == "general.language"),
            "English query should find general.language under zh-CN"
        );

        let zh_hits = filtered(&c, &[], 0, "界面语言", false);
        assert!(
            zh_hits.iter().any(|r| r.id.as_str() == "general.language"),
            "Localized query should find general.language under zh-CN"
        );
    }

    #[test]
    fn i18n_settings_rows() {
        let _guard = crate::i18n::TestLocaleGuard::set("zh-CN");
        let c = Config::default();

        let rows = all_rows(&c, &[]);
        let lang = rows
            .iter()
            .find(|(r, _)| r.id.as_str() == "general.language")
            .map(|(r, _)| r)
            .expect("general.language row");
        assert_eq!(lang.id.as_str(), "general.language");
        assert_eq!(lang.title.as_str(), "界面语言");
        assert_eq!(
            lang.options
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            ["system", "en", "pt-BR", "ru", "tr", "uk", "vi", "zh-CN"]
        );
        assert_eq!(lang.labels.row_data(0).unwrap().as_str(), "跟随系统");

        let dev = rows
            .iter()
            .find(|(r, _)| r.id.as_str() == "audio.device")
            .map(|(r, _)| r)
            .expect("audio.device row");
        assert_eq!(dev.options.row_data(0).unwrap().as_str(), "auto");
        assert_eq!(dev.labels.row_data(0).unwrap().as_str(), "跟随系统");

        let en_hits = filtered(&c, &[], 0, "Interface language", false);
        assert!(en_hits.iter().any(|r| r.id.as_str() == "general.language"));
        let zh_hits = filtered(&c, &[], 0, "界面语言", false);
        assert!(zh_hits.iter().any(|r| r.id.as_str() == "general.language"));

        // ExtWin gear rows keep canonical action IDs on move buttons while allowing localized labels.
        let m = crate::plugins::Manifest::builtin("demo", "Demo", "Demo plugin", "plugins")
            .source("open")
            .contribute(crate::plugins::contrib::HOME_WIDGET, "Demo", "open");
        let mut er = Rows::new(&c, "Extensions");
        crate::extwin::gear_rows(&mut er, &m);
        let src_move =
            er.v.iter()
                .find(|(r, _)| r.id.as_str() == "src.demo")
                .map(|(r, _)| r)
                .expect("src.demo row");
        assert_eq!(
            src_move
                .actions
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            ["up", "down"]
        );
        let home_move =
            er.v.iter()
                .find(|(r, _)| r.id.as_str() == "src.demo.home")
                .map(|(r, _)| r)
                .expect("src.demo.home row");
        assert_eq!(
            home_move
                .actions
                .iter()
                .map(|s| s.to_string())
                .collect::<Vec<_>>(),
            ["up", "down"]
        );
    }
}
