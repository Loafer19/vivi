//! User settings persisted to `$XDG_CONFIG_HOME/vivi/config.toml` (atomic writes).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub interface: Interface,
    pub playback: Playback,
    pub audio: Audio,
    pub subtitles: Subtitles,
    pub library: Library,
    pub general: General,
    pub video: Video,
    pub controls: Controls,
    pub network: Network,
    pub performance: Performance,
    pub recording: Recording,
    pub karaoke: Karaoke,
    /// Home widgets: order, on / off, size.
    pub home: crate::home::Home,
    /// Values of settings that started as placeholders, keyed by their `stub.…` setting
    /// id. Some work now (window, autoplay, hidden files; read with [`Config::stub`]),
    /// the others are hidden in Settings; the ids stay so old configs keep their values.
    pub stubs: BTreeMap<String, String>,
    /// Per-show presets keyed by normalized show name (see [`show_key`]).
    pub presets: BTreeMap<String, Preset>,
    /// Plugin state keyed by plugin id (see `src/plugins`).
    pub plugins: BTreeMap<String, PluginState>,
}

/// Enable flag and settings of one plugin. `enabled = None` uses the plugin's default.
#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct PluginState {
    pub enabled: Option<bool>,
    pub settings: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Interface {
    /// "dark" | "light" | "system"
    pub theme: String,
    /// Accent color as `#RRGGBB`.
    pub accent: String,
    /// Seconds of mouse inactivity before controls hide (0.5–30; older configs hold a
    /// whole number, which still reads as the delay).
    pub autohide_secs: f64,
    /// When controls hide (#98): "delay" | "fullscreen" | "never".
    pub autohide_mode: String,
    /// What hides: the top bar, the bottom bar, the mouse pointer.
    pub autohide_top: bool,
    pub autohide_bottom: bool,
    pub autohide_cursor: bool,
    /// Keep the controls shown while paused / while a panel or menu is open / while the
    /// pointer is over a bar / while playing audio only.
    pub autohide_keep_paused: bool,
    pub autohide_keep_panel: bool,
    pub autohide_keep_hover: bool,
    pub autohide_keep_audio: bool,
    /// What brings hidden controls back with the mouse: "move" (any movement) |
    /// "nudge" (ignores small bumps) | "edge" (only near the top or bottom edge).
    pub autohide_wake: String,
    /// Keys that show hidden controls: "any" | "seek" (seek and volume keys, briefly) | "none".
    pub autohide_keys: String,
    /// How bars hide and show: "instant" | "fade" | "slide".
    pub autohide_anim: String,
    /// Side panels over the video (#95): "solid" | "slight" | "clear".
    pub panel_glass: String,
    /// Toolbar profile: "Minimal" | "Default" | "Power" | "Custom".
    pub profile: String,
    /// Bottom-bar items; `|` marks the play controls (left of it = left group).
    pub toolbar: Vec<String>,
    /// First-run onboarding completed or skipped.
    pub onboarded: bool,
    /// Miniplayer geometry `[x, y, width, height]` (height without the queue view).
    pub mini_window: Option<[i32; 4]>,
    /// Main window geometry `[x, y, width, height]` in logical pixels, saved on exit
    /// while *Remember window size and position* is on (see `src/winstate.rs`).
    pub window: Option<[i32; 4]>,
    /// Progress bar style: "Compact" | "Classic" | "Waveform" | "Plain" (see `BAR_STYLES`).
    pub bar_style: String,
    /// Volume control style: "Bar" (default) | "Cone" | "Popup" | "Percent" (see `VOLUME_STYLES`).
    pub volume_style: String,
    /// Player top and bottom bar icons: "Two-tone" | "Single-tone" (see `BAR_ICONS`).
    pub bar_icons: String,
    /// Offer the Chapter Thumbnails package (seek-bar frame previews) above the seek bar;
    /// "Don't show again" turns it off.
    pub hint_chapter_thumbnails: bool,
    /// 0.11.0 settings, read once and folded into `toolbar` / `bar_style` by `migrate`.
    #[serde(skip_serializing)]
    pub bar_layout: Option<String>,
    #[serde(skip_serializing)]
    pub skip_buttons: Option<bool>,
    #[serde(skip_serializing)]
    pub waveform: Option<bool>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Playback {
    pub resume: bool,
    pub hwdec: String,
    pub speed: f64,
    /// "Off" | "One" | "All" (mpv `loop-file` / `loop-playlist`).
    pub repeat: String,
    /// Precise seeking (mpv `hr-seek`).
    pub precise_seek: bool,
    /// Preferred stream quality for yt-dlp (mpv `ytdl-format`).
    pub quality: String,
    /// mpv `gpu-hwdec-interop`: "auto" lets vivi pick the one for the GPU it renders on
    /// (VA-API on Mesa, CUDA on NVIDIA); any other value is passed to mpv as is.
    pub hwdec_interop: String,
    /// Network read-ahead cache in MiB (mpv `demuxer-max-bytes`; mpv's own default is 150).
    pub cache_mib: i64,
    /// Already-played network data kept for seeking back, in MiB (`demuxer-max-back-bytes`).
    pub cache_back_mib: i64,
    /// Sleep timer fade-out before pausing, seconds (0 = pause at once; src/sleep.rs).
    pub sleep_fade: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Audio {
    /// Preferred languages, mpv `alang` syntax (e.g. "uk,en").
    pub language: String,
    pub volume_max: i64,
    pub enabled: bool,
    /// mpv `audio-device` name ("auto" = system default).
    pub device: String,
    /// Volume at startup (%).
    pub startup_volume: i64,
    /// Arrow-key volume step (%).
    pub volume_step: i64,
    /// Dynamic loudness normalization (lavfi dynaudnorm filter).
    pub normalize: bool,
    /// Default audio delay in seconds.
    pub delay: f64,
    /// ReplayGain (#88): "off" | "track" | "album" (mpv `replaygain`).
    pub replaygain: String,
    /// Gain added to the ReplayGain value, dB (mpv `replaygain-preamp`).
    pub preamp: f64,
    /// Lower the gain when ReplayGain would clip (mpv `replaygain-clip=no`).
    pub prevent_clipping: bool,
    /// Gain for files without ReplayGain tags while ReplayGain is on, dB
    /// (mpv `replaygain-fallback`).
    pub untagged_gain: f64,
    /// Gapless playback between music tracks (mpv `gapless-audio=yes`,
    /// `prefetch-playlist=yes`); see `transitions.rs`.
    pub gapless: bool,
    /// Crossfade between music tracks in seconds, 0 = off (see `transitions.rs`).
    pub crossfade_secs: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Subtitles {
    pub language: String,
    pub scale: f64,
    /// mpv `sub-auto`: "no" | "exact" | "fuzzy" | "all"
    pub auto_load: String,
    pub enabled: bool,
    /// mpv `sub-codepage` ("auto", "utf8", "cp1251", …).
    pub encoding: String,
    pub font: String,
    pub bold: bool,
    /// Text color `#RRGGBB`.
    pub color: String,
    /// Text opacity 0–100 %.
    pub opacity: i64,
    /// mpv `sub-border-size` (0 = none).
    pub outline: f64,
    pub outline_color: String,
    pub shadow: bool,
    /// Vertical position, mpv `sub-pos` (100 = bottom).
    pub position: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct General {
    /// Interface language (only English is available for now).
    pub language: String,
    /// Write an mpv log file.
    pub save_log: bool,
    pub log_file: String,
    /// "Errors only" | "Warnings" | "Everything"
    pub log_level: String,
    /// Local control socket for `vivi-mcp` and other tools (see `src/ipc.rs`).
    pub remote_control: bool,
    /// Settings → About: query GitHub for a newer release on startup (off by default).
    pub check_updates: bool,
    /// Window close button: "Minimize to tray" (keeps playing; only while a system tray
    /// is available, see `src/tray.rs`) or "Quit".
    pub close_button: String,
}

/// Choices of `general.close_button`.
pub const CLOSE_BUTTON: [&str; 2] = ["Minimize to tray", "Quit"];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Video {
    pub enabled: bool,
    pub stop_screensaver: bool,
    pub hue: i64,
    pub brightness: i64,
    pub contrast: i64,
    pub saturation: i64,
    pub gamma: i64,
    /// mpv `deinterlace`: "auto" | "yes" | "no"
    pub deinterlace: String,
    /// mpv `video-aspect-override` ("no" = automatic).
    pub aspect: String,
    pub screenshot_dir: String,
    /// mpv `screenshot-format`: "png" | "jpg" | "webp"
    pub screenshot_format: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Controls {
    /// Arrow-key seek step in seconds.
    pub short_skip: u32,
    /// Shift+arrow seek step in seconds.
    pub long_skip: u32,
    /// Playback speed step (one of [`SPEED_STEPS`]): the side panel's speed slider and the
    /// scroll wheel set to Speed.
    pub speed_step: f64,
    /// Mouse buttons on the video: action ids of [`crate::mouse::ACTIONS`].
    pub mouse_click: String,
    pub mouse_double_click: String,
    pub mouse_middle: String,
    /// Button 4 (back).
    pub mouse_back: String,
    /// Button 5 (forward).
    pub mouse_forward: String,
    /// Scroll wheel on the video: an id of [`crate::mouse::WHEEL`].
    pub wheel: String,
    /// Scrolling down raises the value instead.
    pub wheel_reverse: bool,
}

/// Choices of `controls.speed_step`.
pub const SPEED_STEPS: [f64; 3] = [0.05, 0.1, 0.25];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Network {
    /// "Low" | "Normal" | "High" (demuxer cache size).
    pub buffering: String,
    /// mpv `cache`: "auto" | "yes" | "no"
    pub cache: String,
    /// Seconds to read ahead (mpv `cache-secs`).
    pub cache_secs: i64,
    pub http_proxy: String,
    pub tls_verify: bool,
    pub user_agent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Performance {
    /// mpv `vd-lavc-threads` (0 = automatic).
    pub threads: i64,
    /// mpv `vd-lavc-skiploopfilter`.
    pub skip_loop_filter: String,
    /// mpv `framedrop` (vo) when true.
    pub framedrop: bool,
    /// mpv `video-sync`.
    pub video_sync: String,
}

pub const KARAOKE_STYLES: [&str; 3] = ["Stage", "Classic", "Neon"];
pub const KARAOKE_BACKGROUNDS: [&str; 10] = [
    "None",
    "Cover art",
    "Spectrometer",
    "Scope",
    "Spectrum",
    "Envelope",
    "Radial",
    "Particles",
    "Pitch",
    "VU Meter",
];

/// Default Karaoke text style for a config with no saved choice.
pub const KARAOKE_STYLE_DEFAULT: &str = "Classic";
/// Default Karaoke background for a config with no saved choice.
pub const KARAOKE_BACKGROUND_DEFAULT: &str = "Cover art";

pub fn normalize_karaoke_style(s: &str) -> &'static str {
    KARAOKE_STYLES
        .iter()
        .copied()
        .find(|k| k.eq_ignore_ascii_case(s.trim()))
        .unwrap_or(KARAOKE_STYLE_DEFAULT)
}

pub fn normalize_karaoke_background(s: &str) -> &'static str {
    KARAOKE_BACKGROUNDS
        .iter()
        .copied()
        .find(|k| k.eq_ignore_ascii_case(s.trim()))
        .unwrap_or(KARAOKE_BACKGROUND_DEFAULT)
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Karaoke {
    /// "Stage" | "Classic" | "Neon"
    pub style: String,
    /// "None" | "Cover art" | one of the 8 visualizer mode names.
    pub background: String,
    /// Keep per-session pitch shift across track changes.
    pub keep_pitch: bool,
}

impl Default for Karaoke {
    fn default() -> Self {
        Self {
            style: KARAOKE_STYLE_DEFAULT.into(),
            background: KARAOKE_BACKGROUND_DEFAULT.into(),
            keep_pitch: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Recording {
    pub dir: String,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: "English".into(),
            save_log: false,
            log_file: crate::store::cache_dir()
                .join("vivi.log")
                .to_string_lossy()
                .into_owned(),
            log_level: "Errors only".into(),
            remote_control: false,
            check_updates: false,
            close_button: CLOSE_BUTTON[0].into(),
        }
    }
}
impl Default for Video {
    fn default() -> Self {
        Self {
            enabled: true,
            stop_screensaver: true,
            hue: 0,
            brightness: 0,
            contrast: 0,
            saturation: 0,
            gamma: 0,
            deinterlace: "auto".into(),
            aspect: "no".into(),
            screenshot_dir: crate::store::home()
                .join("Pictures")
                .to_string_lossy()
                .into_owned(),
            screenshot_format: "png".into(),
        }
    }
}
impl Default for Controls {
    fn default() -> Self {
        Self {
            short_skip: 5,
            long_skip: 60,
            // The speed slider's step before it was a setting.
            speed_step: 0.05,
            // The mouse as it worked before it was a setting: click plays / pauses,
            // double-click toggles fullscreen, other buttons and the wheel do nothing.
            mouse_click: "play-pause".into(),
            mouse_double_click: "fullscreen".into(),
            mouse_middle: "none".into(),
            mouse_back: "none".into(),
            mouse_forward: "none".into(),
            wheel: "none".into(),
            wheel_reverse: false,
        }
    }
}
impl Default for Network {
    fn default() -> Self {
        Self {
            buffering: "Normal".into(),
            cache: "auto".into(),
            cache_secs: 60,
            http_proxy: String::new(),
            tls_verify: true,
            user_agent: String::new(),
        }
    }
}
impl Default for Performance {
    fn default() -> Self {
        Self {
            threads: 0,
            skip_loop_filter: "default".into(),
            framedrop: true,
            video_sync: "audio".into(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Library {
    /// Folders scanned for media.
    pub folders: Vec<String>,
    /// Files and folders pinned to Home.
    pub pinned: Vec<String>,
    /// "grid" | "list"
    pub view: String,
    /// "name" | "date" | "size" | "watched"
    pub sort: String,
    /// Generate thumbnails with ffmpeg (if installed).
    pub thumbnails: bool,
    /// Files marked as watched from the context menu.
    pub watched: Vec<String>,
    /// Record plays in the local play history (smart playlists, #87).
    pub history: bool,
}

impl Default for Library {
    fn default() -> Self {
        let home = crate::store::home().to_string_lossy().replace('\\', "/");
        let folders = ["Videos", "Music"]
            .iter()
            .map(|d| format!("{home}/{d}"))
            .filter(|p| std::path::Path::new(p).is_dir())
            .collect();
        Self {
            folders,
            pinned: Vec::new(),
            view: "grid".into(),
            sort: "name".into(),
            watched: Vec::new(),
            thumbnails: true,
            history: true,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Preset {
    pub sub_delay: f64,
    pub audio_delay: f64,
    pub sub_scale: f64,
    pub sub_pos: i64,
    pub sub_lang: String,
    pub audio_lang: String,
}

impl Default for Interface {
    fn default() -> Self {
        Self {
            theme: "system".into(),
            accent: "#D37918".into(),
            autohide_secs: 2.0,
            autohide_mode: "delay".into(),
            autohide_top: true,
            autohide_bottom: true,
            autohide_cursor: true,
            autohide_keep_paused: true,
            autohide_keep_panel: true,
            autohide_keep_hover: true,
            autohide_keep_audio: false,
            autohide_wake: "move".into(),
            autohide_keys: "any".into(),
            autohide_anim: "instant".into(),
            panel_glass: "slight".into(),
            profile: "Default".into(),
            toolbar: profile_toolbar("Default").unwrap_or_default(),
            onboarded: false,
            mini_window: None,
            window: None,
            bar_style: "Compact".into(),
            volume_style: "Bar".into(),
            bar_icons: "Two-tone".into(),
            hint_chapter_thumbnails: true,
            bar_layout: None,
            skip_buttons: None,
            waveform: None,
        }
    }
}
impl Default for Playback {
    fn default() -> Self {
        Self {
            resume: true,
            hwdec: "auto-safe".into(),
            speed: 1.0,
            repeat: "Off".into(),
            precise_seek: false,
            quality: "Best available".into(),
            hwdec_interop: "auto".into(),
            cache_mib: 48,
            cache_back_mib: 16,
            sleep_fade: 30,
        }
    }
}
impl Default for Audio {
    fn default() -> Self {
        Self {
            language: String::new(),
            volume_max: 150,
            enabled: true,
            device: "auto".into(),
            startup_volume: 100,
            volume_step: 5,
            normalize: false,
            delay: 0.0,
            replaygain: "off".into(),
            preamp: 0.0,
            prevent_clipping: true,
            untagged_gain: 0.0,
            gapless: true,
            crossfade_secs: 0,
        }
    }
}
impl Default for Subtitles {
    fn default() -> Self {
        Self {
            language: String::new(),
            scale: 1.0,
            auto_load: "fuzzy".into(),
            enabled: true,
            encoding: "auto".into(),
            font: "sans-serif".into(),
            bold: false,
            color: "#FFFFFF".into(),
            opacity: 100,
            outline: 3.0,
            outline_color: "#000000".into(),
            shadow: false,
            position: 100,
        }
    }
}

/// Directory with mpv user scripts loaded as external plugins (`~/.config/vivi/scripts`).
pub fn scripts_dir() -> PathBuf {
    path().with_file_name("scripts")
}

pub fn path() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| crate::store::home().join(".config"))
        .join("vivi")
        .join("config.toml")
}

/// The `[stubs]` settings that work, with their defaults (shown in Settings).
pub const REMEMBER_WINDOW: (&str, bool) = ("stub.interface.remember_window", true);
pub const ON_TOP: (&str, bool) = ("stub.interface.ontop", false);
pub const AUTOPLAY: (&str, bool) = ("stub.playback.autoplay", true);
pub const HIDDEN_FILES: (&str, bool) = ("stub.library.hidden", false);
/// `stub.interface.fit`: resize the window to the video (first choice is the default).
pub const FIT: &str = "stub.interface.fit";
pub const FIT_CHOICES: [&str; 3] = ["Never", "Always", "First video only"];

impl Config {
    /// A toggle kept in `[stubs]` ([`REMEMBER_WINDOW`], [`ON_TOP`], …).
    pub fn stub(&self, (id, default): (&str, bool)) -> bool {
        self.stubs.get(id).map_or(default, |v| v == "true")
    }

    /// *Resize window to fit video*: one of [`FIT_CHOICES`].
    pub fn fit(&self) -> &str {
        self.stubs
            .get(FIT)
            .map(String::as_str)
            .filter(|v| FIT_CHOICES.contains(v))
            .unwrap_or(FIT_CHOICES[0])
    }

    /// Load the config; a missing file gives defaults, a broken one is kept as `.bak`.
    pub fn load() -> Self {
        let p = path();
        match std::fs::read_to_string(&p) {
            Ok(s) => toml::from_str::<Self>(&s)
                .map(Self::migrated)
                .unwrap_or_else(|e| {
                    eprintln!("vivi: invalid {}: {e}; using defaults", p.display());
                    let _ = std::fs::copy(&p, p.with_extension("toml.bak"));
                    Self::default()
                }),
            Err(_) => Self::default(),
        }
    }

    /// Fold older bottom-bar settings into the item list and bar style.
    fn migrated(mut self) -> Self {
        let i = &mut self.interface;
        migrate_toolbar(i);
        migrate_controls(&mut self.controls, &mut self.stubs);
        migrate_audio(&mut self.audio);
        self
    }

    /// Write config.toml owner-only (0600 on Unix): package settings in it can be API keys,
    /// tokens or session keys. Atomic (temp file + rename).
    pub fn save(&self) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_private(&path(), text.as_bytes())
    }
}

/// Normalized show name from a file name: "The_Wand_S01E05.mp4" → "the wand".
pub fn show_key(path: &str) -> String {
    let name = std::path::Path::new(path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    // Release tags in square brackets ("[SubGroup]", "[1080p]", yt-dlp's "[video id]") and
    // an episode number after " - " ("Show - 05", "Show - 12v2") are not the show's name.
    let normalize = |s: &str| -> String {
        s.chars()
            .map(|c| {
                if c.is_alphanumeric() {
                    c.to_ascii_lowercase()
                } else {
                    ' '
                }
            })
            .collect()
    };
    let mut short = strip_square_tags(&name);
    if let Some(i) = dash_episode(&short) {
        short.truncate(i);
    }
    let mut norm = normalize(&short);
    if norm.trim().is_empty() {
        norm = normalize(&name);
    }
    let words: Vec<&str> = norm.split_whitespace().collect();
    // Cut at the first episode marker like s01e05, s01, e05, 1x05.
    let digits = |w: &str| !w.is_empty() && w.chars().all(|c| c.is_ascii_digit());
    let is_marker = |i: usize, w: &str| {
        let b = w.as_bytes();
        // "Episode 5", "Ep 5", "Ep05".
        ((w == "episode" || w == "ep") && words.get(i + 1).is_some_and(|n| digits(n)))
            || w.strip_prefix("ep").is_some_and(digits)
            || (b.len() >= 2 && (b[0] == b's' || b[0] == b'e') && b[1].is_ascii_digit())
            || (w.contains('x')
                && w.split('x')
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit())))
    };
    let end = words
        .iter()
        .enumerate()
        .position(|(i, w)| is_marker(i, w))
        .unwrap_or(words.len());
    let key = words[..end].join(" ");
    if key.is_empty() {
        norm.trim().to_owned()
    } else {
        key
    }
}

/// `name` without `[...]` parts (unbalanced brackets are kept).
fn strip_square_tags(name: &str) -> String {
    let mut out = String::new();
    let mut rest = name;
    while let Some(a) = rest.find('[') {
        let Some(b) = rest[a..].find(']') else { break };
        out.push_str(&rest[..a]);
        out.push(' ');
        rest = &rest[a + b + 1..];
    }
    out.push_str(rest);
    out
}

/// Byte index of " - <1-4 digits>" (optionally "v2") followed by nothing alphanumeric.
fn dash_episode(name: &str) -> Option<usize> {
    name.match_indices(" - ").find_map(|(i, _)| {
        let after = &name[i + 3..];
        let n = after.chars().take_while(|c| c.is_ascii_digit()).count();
        let tail = &after[n..];
        let tail = tail
            .strip_prefix('v')
            .map(|t| t.trim_start_matches(|c: char| c.is_ascii_digit()))
            .unwrap_or(tail);
        ((1..=4).contains(&n) && !tail.starts_with(char::is_alphanumeric)).then_some(i)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn show_keys() {
        assert_eq!(
            show_key("[SubsPlease] Frieren - 05 (1080p) [ABCD1234].mkv"),
            "frieren"
        );
        assert_eq!(show_key("Frieren - 12v2.mkv"), "frieren");
        assert_eq!(show_key("Show Episode 5.mkv"), "show");
        assert_eq!(show_key("Show Ep05.mkv"), "show");
        assert_eq!(
            show_key("Big Buck Bunny (chapters) [aqz-KE-bpKQ].mkv"),
            "big buck bunny chapters"
        );
        assert_eq!(show_key("The Wand - Pilot.mkv"), "the wand pilot");
        assert_eq!(show_key("[Only Tags].mkv"), "only tags");
        assert_eq!(show_key("Epic Movie.mkv"), "epic movie");
        assert_eq!(
            show_key("Spider-Man - Homecoming.mkv"),
            "spider man homecoming"
        );
        assert_eq!(show_key("/v/The_Wand_S01E05.mp4"), "the wand");
        assert_eq!(show_key("The.Wand.s02e11.1080p.mkv"), "the wand");
        assert_eq!(show_key("Show 1x05.mkv"), "show");
        assert_eq!(show_key("movie.mkv"), "movie");
    }
    #[test]
    fn karaoke_defaults() {
        let k = Karaoke::default();
        assert_eq!(k.style, "Classic");
        assert_eq!(k.background, "Cover art");
        assert!(!k.keep_pitch);
        assert_eq!(normalize_karaoke_style(""), "Classic");
        assert_eq!(normalize_karaoke_style("stage"), "Stage");
        assert_eq!(normalize_karaoke_background(""), "Cover art");
        assert_eq!(normalize_karaoke_background("none"), "None");
        let c: Config = toml::from_str("").unwrap();
        assert_eq!(c.karaoke, k);
        let c: Config =
            toml::from_str("[karaoke]\nstyle = \"Stage\"\nbackground = \"None\"\n").unwrap();
        assert_eq!(c.karaoke.style, "Stage");
        assert_eq!(c.karaoke.background, "None");
        assert!(!c.karaoke.keep_pitch);
    }
    #[test]
    fn roundtrip() {
        let mut c = Config::default();
        c.presets.insert(
            "x".into(),
            Preset {
                sub_delay: 0.5,
                ..Default::default()
            },
        );
        let s = toml::to_string_pretty(&c).unwrap();
        assert_eq!(toml::from_str::<Config>(&s).unwrap(), c);
    }
}

/// Every item that can be placed in the bottom bar.
pub const TOOL_ITEMS: [&str; 23] = [
    "prev",
    "back10",
    "play",
    "fwd10",
    "next",
    "time",
    "seek",
    "duration",
    "spacer",
    "queue",
    "subtitles",
    "audio",
    "volume",
    "video",
    "speed",
    "chapters",
    "bookmark",
    "stop",
    "snapshot",
    "repeat",
    "shuffle",
    "settings",
    "fullscreen",
];

/// Items that never fold into the "⋯" menu on narrow windows.
pub const CORE_ITEMS: [&str; 7] = ["prev", "play", "next", "time", "seek", "duration", "spacer"];

pub const BAR_STYLES: [&str; 4] = ["Compact", "Classic", "Waveform", "Plain"];

/// The canonical [`BAR_STYLES`] name for a config value, ignoring case
/// ("classic" → "Classic"); unknown values fall back to "Compact".
pub fn bar_style_name(s: &str) -> &'static str {
    BAR_STYLES
        .into_iter()
        .find(|b| b.eq_ignore_ascii_case(s.trim()))
        .unwrap_or("Compact")
}

/// Volume control styles: the cone wedge, a flat slider like the seek track, an icon
/// with a pop-up vertical slider, and an icon with the percentage.
pub const VOLUME_STYLES: [&str; 4] = ["Cone", "Bar", "Popup", "Percent"];

/// The canonical [`VOLUME_STYLES`] name, ignoring case; unknown values fall back to "Bar".
pub fn volume_style_name(s: &str) -> &'static str {
    VOLUME_STYLES
        .into_iter()
        .find(|b| b.eq_ignore_ascii_case(s.trim()))
        .unwrap_or("Bar")
}

/// Icon styles of the player's top and bottom bars (other icons are always two-tone).
pub const BAR_ICONS: [&str; 2] = ["Two-tone", "Single-tone"];

/// Settings → Controls (#92): the old placeholder wheel rows (`stub.controls.wheel`,
/// `stub.controls.reverse`) become `controls.wheel` / `controls.wheel_reverse`, and
/// unknown mouse actions, wheel modes or speed steps fall back to the defaults.
pub fn migrate_controls(c: &mut Controls, stubs: &mut BTreeMap<String, String>) {
    use crate::mouse::{id_of, ACTIONS, WHEEL};
    if let Some(w) = stubs.remove("stub.controls.wheel") {
        c.wheel = w;
    }
    if let Some(r) = stubs.remove("stub.controls.reverse") {
        c.wheel_reverse = r == "true";
    }
    let d = Controls::default();
    for (v, def) in [
        (&mut c.mouse_click, &d.mouse_click),
        (&mut c.mouse_double_click, &d.mouse_double_click),
        (&mut c.mouse_middle, &d.mouse_middle),
        (&mut c.mouse_back, &d.mouse_back),
        (&mut c.mouse_forward, &d.mouse_forward),
    ] {
        *v = id_of(&ACTIONS, v.as_str()).unwrap_or(def.as_str()).into();
    }
    c.wheel = id_of(&WHEEL, &c.wheel).unwrap_or(d.wheel.as_str()).into();
    if !SPEED_STEPS.iter().any(|s| (s - c.speed_step).abs() < 1e-9) {
        c.speed_step = d.speed_step;
    }
}

/// ReplayGain modes (`audio.replaygain`), as (config id, label).
pub const REPLAYGAIN: [(&str, &str); 3] = [("off", "Off"), ("track", "Track"), ("album", "Album")];
/// Longest crossfade, seconds.
pub const CROSSFADE_MAX: i64 = 12;

/// The `audio.replaygain` id for an id or label ("Album" → "album"), if known.
pub fn replaygain_id(v: &str) -> Option<&'static str> {
    let v = v.trim();
    REPLAYGAIN
        .iter()
        .find(|(id, l)| id.eq_ignore_ascii_case(v) || l.eq_ignore_ascii_case(v))
        .map(|(id, _)| *id)
}

/// Volume leveling and transitions (#88): unknown ReplayGain modes become "off", and
/// out-of-range gains or crossfade lengths are clamped.
pub fn migrate_audio(a: &mut Audio) {
    a.replaygain = replaygain_id(&a.replaygain).unwrap_or("off").into();
    let db = |v: f64| {
        if v.is_finite() {
            v.clamp(-15.0, 15.0)
        } else {
            0.0
        }
    };
    a.preamp = db(a.preamp);
    a.untagged_gain = db(a.untagged_gain);
    a.crossfade_secs = a.crossfade_secs.clamp(0, CROSSFADE_MAX);
}

/// The canonical [`BAR_ICONS`] name, ignoring case; unknown values fall back to "Two-tone".
pub fn bar_icons_name(s: &str) -> &'static str {
    BAR_ICONS
        .into_iter()
        .find(|b| b.eq_ignore_ascii_case(s.trim()))
        .unwrap_or("Two-tone")
}

/// Volume style that goes with a built-in profile (all use the flat bar, the default).
pub fn profile_volume(_name: &str) -> &'static str {
    "Bar"
}

pub const PROFILES: [&str; 3] = ["Minimal", "Default", "Power"];

/// Built-in toolbar layouts.
pub fn profile_toolbar(name: &str) -> Option<Vec<String>> {
    let v: &[&str] = match name {
        "Minimal" => &["play", "time", "seek", "duration", "volume", "fullscreen"],
        // The compact reference layout.
        "Default" => &[
            "prev",
            "play",
            "next",
            "time",
            "seek",
            "duration",
            "volume",
            "audio",
            "subtitles",
            "settings",
            "queue",
            "fullscreen",
        ],
        "Power" => &[
            "queue",
            "prev",
            "back10",
            "play",
            "fwd10",
            "next",
            "time",
            "seek",
            "duration",
            "chapters",
            "bookmark",
            "snapshot",
            "repeat",
            "shuffle",
            "speed",
            "subtitles",
            "audio",
            "video",
            "volume",
            "settings",
            "fullscreen",
        ],
        _ => return None,
    };
    Some(v.iter().map(|s| s.to_string()).collect())
}

/// Bar style that goes with a built-in profile.
pub fn profile_style(name: &str) -> &'static str {
    match name {
        "Minimal" => "Plain",
        "Power" => "Waveform",
        _ => "Compact",
    }
}

/// Prefix of a plugin's bottom-bar button (`plug:<plugin id>|<command>`, `controlbar.button`).
pub const PLUGIN_ITEM: &str = "plug:";

/// Known items (and plugin buttons) in order, no duplicates (except spacers).
pub fn sanitize_toolbar(v: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for s in v {
        let ok = TOOL_ITEMS.contains(&s.as_str())
            || s.strip_prefix(PLUGIN_ITEM).is_some_and(|r| r.contains('|'));
        if ok && (s == "spacer" || !out.contains(s)) {
            out.push(s.clone());
        }
    }
    out
}

/// 0.11.0 and older: `|` stood for the fixed centre transport, and the bar layout,
/// skip buttons and waveform were separate settings.
pub fn migrate_toolbar(i: &mut Interface) {
    if i.toolbar.iter().any(|s| s == "|") {
        let skip = i.skip_buttons.unwrap_or(true);
        let had = |id: &str| i.toolbar.iter().any(|s| s == id);
        let (b10, f10) = (skip || had("back10"), skip || had("fwd10"));
        let mut core: Vec<String> = vec!["prev".into()];
        if b10 {
            core.push("back10".into());
        }
        core.push("play".into());
        if f10 {
            core.push("fwd10".into());
        }
        core.extend(["next", "time", "seek", "duration"].map(String::from));
        let mut t: Vec<String> = Vec::new();
        for s in &i.toolbar {
            if s == "|" {
                t.extend(core.iter().cloned());
            } else if !(s == "back10" || s == "fwd10") {
                t.push(s.clone());
            }
        }
        i.toolbar = sanitize_toolbar(&t);
        if i.profile != "Custom" {
            if let Some(p) = profile_toolbar(&i.profile) {
                i.toolbar = p;
            }
        }
    }
    if let Some(l) = i.bar_layout.take() {
        i.bar_style = if l == "Classic" {
            "Classic".into()
        } else if i.waveform == Some(false) {
            "Compact".into()
        } else {
            "Waveform".into()
        };
    }
    i.skip_buttons = None;
    i.waveform = None;
    i.bar_style = bar_style_name(&i.bar_style).into();
    i.volume_style = volume_style_name(&i.volume_style).into();
    i.bar_icons = bar_icons_name(&i.bar_icons).into();
}

#[cfg(test)]
mod toolbar_tests {
    use super::*;
    #[test]
    fn profiles_are_valid() {
        for p in PROFILES {
            let t = profile_toolbar(p).unwrap();
            assert_eq!(sanitize_toolbar(&t), t, "{p}");
        }
        let bad = vec!["nope".to_string(), "volume".into(), "volume".into()];
        assert_eq!(sanitize_toolbar(&bad), vec!["volume".to_string()]);
        // Plugin buttons (`controlbar.button`) are kept once; a malformed one is dropped.
        let plug = vec![
            "plug:lyrics|karaoke".to_string(),
            "plug:lyrics|karaoke".into(),
            "plug:broken".into(),
        ];
        assert_eq!(
            sanitize_toolbar(&plug),
            vec!["plug:lyrics|karaoke".to_string()]
        );
    }
    #[test]
    fn old_autohide_seconds_still_read() {
        // Before #98 the delay was whole seconds; it is now a float (0.5 s steps).
        let c: Config = toml::from_str("[interface]\nautohide_secs = 5\n").unwrap();
        assert_eq!(c.interface.autohide_secs, 5.0);
        assert_eq!(c.interface.autohide_mode, "delay");
        assert!(c.interface.autohide_keep_paused && c.interface.autohide_cursor);
        assert_eq!(c.interface.panel_glass, "slight");
    }
    #[test]
    fn controls_defaults_and_old_configs() {
        // A config written before #92 keeps the old mouse: click plays / pauses,
        // double-click is fullscreen, the wheel does nothing.
        let c: Config = toml::from_str("[controls]\nshort_skip = 10\nlong_skip = 30\n").unwrap();
        let c = c.migrated();
        assert_eq!((c.controls.short_skip, c.controls.long_skip), (10, 30));
        assert_eq!(c.controls.mouse_click, "play-pause");
        assert_eq!(c.controls.mouse_double_click, "fullscreen");
        for b in [
            &c.controls.mouse_middle,
            &c.controls.mouse_back,
            &c.controls.mouse_forward,
        ] {
            assert_eq!(b, "none");
        }
        assert_eq!(c.controls.wheel, "none");
        assert!(!c.controls.wheel_reverse);
        assert_eq!(c.controls.speed_step, 0.05);
        assert_eq!(
            c.controls,
            Controls {
                short_skip: 10,
                long_skip: 30,
                ..Default::default()
            }
        );
    }
    #[test]
    fn audio_leveling_defaults_and_old_configs() {
        // A config from before #88: ReplayGain and crossfade off, gapless on (music only).
        let c: Config = toml::from_str("[audio]\nnormalize = true\nvolume_step = 10\n").unwrap();
        let c = c.migrated();
        assert!(c.audio.normalize);
        assert_eq!(c.audio.replaygain, "off");
        assert_eq!((c.audio.preamp, c.audio.untagged_gain), (0.0, 0.0));
        assert!(c.audio.prevent_clipping && c.audio.gapless);
        assert_eq!(c.audio.crossfade_secs, 0);
        assert_eq!(
            c.audio,
            Audio {
                normalize: true,
                volume_step: 10,
                ..Default::default()
            }
        );
    }
    #[test]
    fn migrates_bad_leveling_values() {
        let c: Config = toml::from_str(
            "[audio]\nreplaygain = \"Album\"\npreamp = 40.0\nuntagged_gain = -99.0\n\
             crossfade_secs = 30\n",
        )
        .unwrap();
        let a = c.migrated().audio;
        assert_eq!(a.replaygain, "album");
        assert_eq!((a.preamp, a.untagged_gain), (15.0, -15.0));
        assert_eq!(a.crossfade_secs, CROSSFADE_MAX);
        let c: Config =
            toml::from_str("[audio]\nreplaygain = \"loud\"\ncrossfade_secs = -2\n").unwrap();
        let a = c.migrated().audio;
        assert_eq!((a.replaygain.as_str(), a.crossfade_secs), ("off", 0));
    }
    #[test]
    fn stub_settings_keep_their_ids() {
        // Configs written while these rows were placeholders keep their values.
        let c: Config = toml::from_str(
            "[stubs]\n\"stub.interface.ontop\" = \"true\"\n\"stub.playback.autoplay\" = \"false\"\n\
             \"stub.interface.fit\" = \"First video only\"\n",
        )
        .unwrap();
        assert!(c.stub(ON_TOP) && !c.stub(AUTOPLAY));
        assert!(c.stub(REMEMBER_WINDOW) && !c.stub(HIDDEN_FILES)); // defaults
        assert_eq!(c.fit(), "First video only");
        let mut d = Config::default();
        assert_eq!(d.fit(), "Never");
        d.stubs.insert(FIT.into(), "Sometimes".into());
        assert_eq!(d.fit(), "Never");
    }
    #[test]
    fn migrates_wheel_stubs_and_bad_values() {
        let c: Config = toml::from_str(
            "[controls]\nmouse_middle = \"Mute\"\nmouse_back = \"bogus\"\nspeed_step = 0.3\n\
             [stubs]\n\"stub.controls.wheel\" = \"Seek\"\n\"stub.controls.reverse\" = \"true\"\n\
             \"stub.general.devmode\" = \"true\"\n",
        )
        .unwrap();
        let c = c.migrated();
        assert_eq!(c.controls.wheel, "seek");
        assert!(c.controls.wheel_reverse);
        assert_eq!(c.controls.mouse_middle, "mute"); // a label is accepted
        assert_eq!(c.controls.mouse_back, "none"); // unknown → default
        assert_eq!(c.controls.speed_step, 0.05);
        assert!(!c.stubs.contains_key("stub.controls.wheel"));
        assert!(!c.stubs.contains_key("stub.controls.reverse"));
        assert_eq!(
            c.stubs.get("stub.general.devmode").map(String::as_str),
            Some("true")
        );
        // Saved and loaded again it stays the same.
        let again: Config = toml::from_str(&toml::to_string_pretty(&c).unwrap()).unwrap();
        assert_eq!(again.migrated().controls, c.controls);
    }
    #[test]
    fn migrates_old_bar() {
        let mut i = Interface {
            profile: "Custom".into(),
            toolbar: ["queue", "|", "volume"].map(String::from).to_vec(),
            bar_layout: Some("Classic".into()),
            skip_buttons: Some(false),
            ..Default::default()
        };
        migrate_toolbar(&mut i);
        assert_eq!(
            i.toolbar,
            ["queue", "prev", "play", "next", "time", "seek", "duration", "volume"]
                .map(String::from)
                .to_vec()
        );
        assert_eq!(i.bar_style, "Classic");
        let mut d = Interface {
            toolbar: vec!["|".into()],
            bar_layout: Some("Compact".into()),
            ..Default::default()
        };
        migrate_toolbar(&mut d);
        assert_eq!(d.toolbar, profile_toolbar("Default").unwrap());
        assert_eq!(d.bar_style, "Waveform");
    }

    #[test]
    fn volume_style_names_are_case_insensitive() {
        assert_eq!(volume_style_name("popup"), "Popup");
        assert_eq!(volume_style_name(" PERCENT "), "Percent");
        assert_eq!(volume_style_name("cone"), "Cone");
        assert_eq!(volume_style_name("bogus"), "Bar");
        assert_eq!(volume_style_name(""), "Bar");
        let mut i = Interface {
            volume_style: "cone".into(),
            ..Default::default()
        };
        migrate_toolbar(&mut i);
        assert_eq!(i.volume_style, "Cone");
        // A config without volume_style (written before the setting existed): serde default → Bar.
        let i: Interface = toml::from_str("bar_style = \"Plain\"").unwrap();
        assert_eq!(i.volume_style, "Bar");
    }

    #[test]
    fn new_installs_default_to_system_theme() {
        assert_eq!(Interface::default().theme, "system");
        let i: Interface = toml::from_str("theme = \"dark\"").unwrap();
        assert_eq!(i.theme, "dark");
    }

    #[test]
    fn chapter_thumbnails_hint_defaults_on() {
        // Older configs have no key: the hint is offered.
        let i: Interface = toml::from_str("theme = \"dark\"").unwrap();
        assert!(i.hint_chapter_thumbnails);
        let i: Interface = toml::from_str("hint_chapter_thumbnails = false").unwrap();
        assert!(!i.hint_chapter_thumbnails);
    }

    #[test]
    fn bar_icons_default_and_names() {
        assert_eq!(Interface::default().bar_icons, "Two-tone");
        assert_eq!(bar_icons_name("single-tone"), "Single-tone");
        assert_eq!(bar_icons_name("bogus"), "Two-tone");
        // Older configs have no bar_icons: serde default → Two-tone.
        let i: Interface = toml::from_str("bar_style = \"Plain\"").unwrap();
        assert_eq!(i.bar_icons, "Two-tone");
        let mut i = Interface {
            bar_icons: "SINGLE-TONE".into(),
            ..Interface::default()
        };
        migrate_toolbar(&mut i);
        assert_eq!(i.bar_icons, "Single-tone");
    }
    #[test]
    fn bar_style_names_are_case_insensitive() {
        assert_eq!(bar_style_name("classic"), "Classic");
        assert_eq!(bar_style_name(" PLAIN "), "Plain");
        assert_eq!(bar_style_name("Waveform"), "Waveform");
        assert_eq!(bar_style_name("bogus"), "Compact");
        let mut i = Interface {
            bar_style: "plain".into(),
            ..Default::default()
        };
        migrate_toolbar(&mut i);
        assert_eq!(i.bar_style, "Plain");
    }
}
