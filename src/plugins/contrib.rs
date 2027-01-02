//! Contribution points: where a plugin shows up outside the Extensions window.
//!
//! A plugin declares a [`Role`] and a list of [`Contribution`]s (point, label, command).
//! The host reads them and fills its surfaces: the sidebar's Sources, the Subtitles /
//! Audio / Video menus, the item and player context menus, the command palette, the
//! player's side drawer, Home widgets, control-bar buttons, the tray and notifications.
//! Choosing an entry runs its `command`: [`super::Plugin::command`] for built-in plugins,
//! `script-message-to <script> <command>` for packages (the key of an `action` setting).
//! An empty command opens the plugin's tab in the Extensions window.
//!
//! Packages declare them in `manifest.toml` (`role = "source"`, `[[contributes]]` with
//! `point`, `label`, `command`, optional `icon`). Packages that predate the fields get
//! the defaults from [`known_defaults`], everything else is a feature with no entries
//! (Extensions window only), so old manifests keep working. Unknown points are ignored.
//! See `docs/dev/plugins-architecture.md` ("Contribution points").
//!
//! Entries in the player menus can carry conditions (#93): `when` (what is playing:
//! `local` / `stream`, `video` / `audio`), `when_source` (where a stream is from:
//! `youtube`, `youtube-music`, … or a host name) and `hidden` (shown only after the
//! plugin sends `vivi-menu <id> <command> show`). See [`When`].

use crate::i18n;
use std::borrow::Cow;

/// Sidebar → Sources: a content browser (`command` opens it).
pub const SIDEBAR_SOURCE: &str = "sidebar.source";
/// Subtitles menu (bottom bar / right-click → Subtitle).
pub const MENU_SUBTITLES: &str = "menu.subtitles";
/// Audio menu.
pub const MENU_AUDIO: &str = "menu.audio";
/// Video menu.
pub const MENU_VIDEO: &str = "menu.video";
/// Right-click on a library / playlist item; `command` gets the item path as its argument.
pub const CONTEXT_ITEM: &str = "context.item";
/// Right-click on the video / player.
pub const CONTEXT_PLAYER: &str = "context.player";
/// Command palette (Ctrl+K).
pub const PALETTE_COMMAND: &str = "palette.command";
/// A panel in the player's right drawer (`command` is sent when it opens).
pub const DRAWER_PANEL: &str = "drawer.panel";
/// A block on Home.
pub const HOME_WIDGET: &str = "home.widget";
/// A button the control-bar customizer offers (off until the user adds it).
pub const CONTROLBAR_BUTTON: &str = "controlbar.button";
/// An entry in the tray menu.
pub const TRAY_ITEM: &str = "tray.item";
/// The plugin may send desktop notifications (`label` describes them).
pub const NOTIFY: &str = "notify";
/// The plugin reports downloads to the shared Downloads panel (`src/downloads.rs`).
pub const DOWNLOADS: &str = "downloads";
/// A button in the Downloads panel's header (e.g. "Record stream").
pub const DOWNLOADS_ACTION: &str = "downloads.action";
/// The Downloads panel's "paste a link" field; `command` gets the URL as its argument.
pub const DOWNLOADS_URL: &str = "downloads.url";
/// A service on the Streams hub's Music tab (`command` opens its dialog, shown there as
/// a page; the same command as its `sidebar.source` when it has one).
pub const STREAMS_MUSIC: &str = "streams.music";

/// Every known point, in documentation order.
pub const POINTS: [&str; 16] = [
    SIDEBAR_SOURCE,
    MENU_SUBTITLES,
    MENU_AUDIO,
    MENU_VIDEO,
    CONTEXT_ITEM,
    CONTEXT_PLAYER,
    PALETTE_COMMAND,
    DRAWER_PANEL,
    HOME_WIDGET,
    CONTROLBAR_BUTTON,
    TRAY_ITEM,
    NOTIFY,
    DOWNLOADS,
    DOWNLOADS_ACTION,
    DOWNLOADS_URL,
    STREAMS_MUSIC,
];

/// What a plugin is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Role {
    /// Provides a browsable catalog (Network Streams, Free Music, YouTube, …).
    Source,
    /// Adds to existing UI (subtitle search, lyrics, tagger, …). The default.
    #[default]
    Feature,
}

impl Role {
    /// `role` value of a manifest ("source" | anything else = feature).
    pub fn parse(s: &str) -> Self {
        if s.eq_ignore_ascii_case("source") {
            Role::Source
        } else {
            Role::Feature
        }
    }
}

/// One entry a plugin adds at a contribution point.
#[derive(Debug, Clone, PartialEq, Eq, Default, serde::Deserialize)]
pub struct Contribution {
    pub point: String,
    #[serde(default)]
    pub label: String,
    /// Plugin command (built-in) or action setting key (package); "" = open its tab.
    #[serde(default)]
    pub command: String,
    /// Icon key (`ui/core/icons.slint` `Icons.plugin`); "" = the plugin's icon.
    #[serde(default)]
    pub icon: String,
    /// Shown only while the playing item is all of these (`local` or `stream`, `video`
    /// or `audio`); a string or a list. Empty = always (player menus, see [`When`]).
    #[serde(default, deserialize_with = "one_or_many")]
    pub when: Vec<String>,
    /// Shown only while the playing stream is from one of these sources (a string or a
    /// list): a name of [`source_hosts`] or a host name (`example.com`, sub-domains too).
    #[serde(default, deserialize_with = "one_or_many")]
    pub when_source: Vec<String>,
    /// Hidden until the plugin shows it with `vivi-menu <id> <command> show` (state that
    /// only the plugin knows, e.g. "Undo skip" right after a skip). Reset per file.
    #[serde(default)]
    pub hidden: bool,
    /// Home widgets (`home.widget`): the widget's own id (more than one per plugin;
    /// default: `command`), allowed sizes (`s`, `m`, `l`; default all three), default
    /// size (`s` / `m` / `l`, default `l`; S is ⅓, M is ⅔, L is full width) and
    /// template (`card`, `tiles` or `list`). Deprecated `span` (1–3) is the default
    /// size when `size` is omitted (1=S, 2=M, 3=L).
    #[serde(default, rename = "id")]
    pub widget: String,
    #[serde(default)]
    pub sizes: Vec<String>,
    #[serde(default)]
    pub size: String,
    #[serde(default)]
    pub span: u8,
    #[serde(default)]
    pub template: String,
    /// `downloads.url`: URI schemes this entry handles, lower-case, without `:`
    /// (`schemes = ["magnet"]`, or `schemes = "magnet"`). A pasted input whose scheme
    /// is listed goes to this plugin instead of the catch-all (the first `downloads.url`
    /// entry without `schemes` / `extensions`). Empty = catch-all.
    #[serde(default, deserialize_with = "one_or_many")]
    pub schemes: Vec<String>,
    /// `downloads.url`: file extensions this entry handles, lower-case, without the dot
    /// (`extensions = ["torrent"]`): a local path, `file://` URL, or `http(s)://` URL
    /// ending in one of them (or served as `application/x-bittorrent` for `torrent`)
    /// goes to this plugin. Empty = none.
    #[serde(default, deserialize_with = "one_or_many")]
    pub extensions: Vec<String>,
    /// `palette.command`: optional default app-wide keyboard shortcut, e.g. `"Alt+T"`
    /// or `"Alt+Shift+T"` (#147). Requires Alt or Ctrl; users can rebind or clear it in
    /// Settings → Controls → Keyboard Shortcuts.
    #[serde(default)]
    pub shortcut: String,
}

/// How a plugin's Home widget may be laid out (from its `home.widget` entry).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HomeSpec {
    pub widget: String,
    pub sizes: Vec<String>,
    pub size: String,
    pub span: u8,
    pub template: String,
}

impl Contribution {
    /// The Home layout fields of this entry.
    pub fn home_spec(&self) -> HomeSpec {
        HomeSpec {
            widget: if self.widget.is_empty() {
                self.command.clone()
            } else {
                self.widget.clone()
            },
            sizes: self.sizes.clone(),
            size: self.size.clone(),
            span: self.span,
            template: self.template.clone(),
        }
    }

    pub fn new(point: &str, label: &str, command: &str) -> Self {
        Self {
            point: point.into(),
            label: label.into(),
            command: command.into(),
            ..Default::default()
        }
    }

    /// The same entry shown only while the playing item matches every tag of `tags`.
    pub fn when(mut self, tags: &[&str]) -> Self {
        self.when = tags.iter().map(|t| t.to_string()).collect();
        self
    }

    /// The same entry shown only for streams from `sources`.
    pub fn when_source(mut self, sources: &[&str]) -> Self {
        self.when_source = sources.iter().map(|t| t.to_string()).collect();
        self
    }

    /// The conditions of this entry.
    pub fn conditions(&self) -> When {
        When {
            kinds: self.when.clone(),
            sources: self.when_source.clone(),
            hidden: self.hidden,
        }
    }

    /// Localized label for a built-in contribution (or `fallback_name` when `label` is empty).
    pub fn display_label<'a>(&'a self, fallback_name: &'a str) -> Cow<'a, str> {
        let raw = if self.label.is_empty() {
            fallback_name
        } else {
            &self.label
        };
        i18n::tr_dyn(raw)
    }
}

/// A string or a list of strings (`when = "stream"` or `when = ["stream", "audio"]`),
/// trimmed, lower-cased, empty entries dropped.
fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum V {
        One(String),
        Many(Vec<String>),
    }
    let v = match <V as serde::Deserialize>::deserialize(d)? {
        V::One(s) => vec![s],
        V::Many(v) => v,
    };
    Ok(v.into_iter()
        .map(|s| s.trim().to_ascii_lowercase())
        .filter(|s| !s.is_empty())
        .collect())
}

/// What is playing, for the conditions of menu entries ([`When::applies`]).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Playing {
    /// Something is open.
    pub loaded: bool,
    /// A URL (http, rtmp, …) rather than a local file.
    pub stream: bool,
    /// No video track (album art does not count).
    pub audio: bool,
    /// Lower-case host of a stream URL, without `www.` and the port ("" for files).
    pub host: String,
}

impl Playing {
    /// `path` as mpv reports it; `audio`: it has no video track.
    pub fn of(path: &str, audio: bool) -> Self {
        let path = path.trim();
        let stream = path.contains("://") && !path.starts_with("file://");
        Self {
            loaded: !path.is_empty(),
            stream,
            audio,
            host: if stream { host_of(path) } else { String::new() },
        }
    }
}

/// Lower-case host of `url` without `www.`, user info and port.
pub fn host_of(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let auth = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = auth.rsplit_once('@').map_or(auth, |(_, h)| h);
    let host = match host.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    let host = host.to_ascii_lowercase();
    host.strip_prefix("www.")
        .map(str::to_string)
        .unwrap_or(host)
}

/// The hosts of a source name for `when_source` (sub-domains match too).
pub fn source_hosts(name: &str) -> &'static [&'static str] {
    match name {
        "youtube" => &["youtube.com", "youtu.be", "youtube-nocookie.com"],
        "youtube-music" => &["music.youtube.com"],
        "soundcloud" => &["soundcloud.com"],
        "bandcamp" => &["bandcamp.com"],
        "twitch" => &["twitch.tv"],
        "vimeo" => &["vimeo.com"],
        "dailymotion" => &["dailymotion.com"],
        "jamendo" => &["jamendo.com"],
        "archive" => &["archive.org"],
        _ => &[],
    }
}

fn host_in(host: &str, domain: &str) -> bool {
    host == domain || host.strip_suffix(domain).is_some_and(|h| h.ends_with('.'))
}

/// Conditions of one menu entry (see [`Contribution::when`]).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct When {
    pub kinds: Vec<String>,
    pub sources: Vec<String>,
    pub hidden: bool,
}

impl When {
    /// No conditions: shown as before #93.
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty() && self.sources.is_empty() && !self.hidden
    }

    /// Whether the static conditions hold for `now` (`hidden` is the plugin's to lift,
    /// see `plugins::menu_shown`). Unknown tags are ignored, so a newer plugin's
    /// conditions do not hide its entry on an older player.
    pub fn applies(&self, now: &Playing) -> bool {
        if self.kinds.is_empty() && self.sources.is_empty() {
            return true;
        }
        if !now.loaded {
            return false;
        }
        let kinds = self.kinds.iter().all(|k| match k.as_str() {
            "local" | "file" => !now.stream,
            "stream" => now.stream,
            "video" => !now.audio,
            "audio" => now.audio,
            _ => true,
        });
        let source = self.sources.is_empty()
            || (now.stream
                && self.sources.iter().any(|s| {
                    let hosts = source_hosts(s);
                    if hosts.is_empty() {
                        s.contains('.') && host_in(&now.host, s)
                    } else {
                        hosts.iter().any(|h| host_in(&now.host, h))
                    }
                }));
        kinds && source
    }

    /// Short canonical English description ("streams, audio, YouTube").
    #[cfg(test)]
    pub fn describe(&self) -> String {
        let mut v: Vec<String> = self
            .kinds
            .iter()
            .map(|k| match k.as_str() {
                "local" | "file" => i18n::tr_mark("local files").to_string(),
                "stream" => i18n::tr_mark("streams").to_string(),
                "video" => i18n::tr_mark("video").to_string(),
                "audio" => i18n::tr_mark("audio").to_string(),
                k => k.to_string(),
            })
            .collect();
        v.extend(self.sources.iter().map(|s| match s.as_str() {
            "youtube" => "YouTube".to_string(),
            "youtube-music" => "YouTube Music".to_string(),
            "soundcloud" => "SoundCloud".to_string(),
            "bandcamp" => "Bandcamp".to_string(),
            "twitch" => "Twitch".to_string(),
            "vimeo" => "Vimeo".to_string(),
            "dailymotion" => "Dailymotion".to_string(),
            "jamendo" => "Jamendo".to_string(),
            "archive" => "Internet Archive".to_string(),
            s => s.to_string(),
        }));
        if self.hidden {
            v.push(i18n::tr_mark("when the plugin offers it").into());
        }
        v.join(", ")
    }

    /// Localized short description for the Extensions window.
    pub fn display_describe(&self) -> String {
        let mut v: Vec<String> = self
            .kinds
            .iter()
            .map(|k| match k.as_str() {
                "local" | "file" => i18n::tr("local files").to_string(),
                "stream" => i18n::tr("streams").to_string(),
                "video" => i18n::tr("video").to_string(),
                "audio" => i18n::tr("audio").to_string(),
                k => k.to_string(),
            })
            .collect();
        v.extend(self.sources.iter().map(|s| match s.as_str() {
            "youtube" => "YouTube".to_string(),
            "youtube-music" => "YouTube Music".to_string(),
            "soundcloud" => "SoundCloud".to_string(),
            "bandcamp" => "Bandcamp".to_string(),
            "twitch" => "Twitch".to_string(),
            "vimeo" => "Vimeo".to_string(),
            "dailymotion" => "Dailymotion".to_string(),
            "jamendo" => "Jamendo".to_string(),
            "archive" => "Internet Archive".to_string(),
            s => s.to_string(),
        }));
        if self.hidden {
            v.push(i18n::tr("when the plugin offers it").into());
        }
        v.join(", ")
    }
}

/// Human description of a point, for the Extensions window ("Where it shows up").
/// Stays canonical English for IPC callers; use [`describe_localized`] for UI.
pub fn describe(point: &str) -> &'static str {
    match point {
        SIDEBAR_SOURCE => i18n::tr_mark("Sidebar → Sources"),
        MENU_SUBTITLES => i18n::tr_mark("Subtitles menu"),
        MENU_AUDIO => i18n::tr_mark("Audio menu"),
        MENU_VIDEO => i18n::tr_mark("Video menu"),
        CONTEXT_ITEM => i18n::tr_mark("Right-click on a library item"),
        CONTEXT_PLAYER => i18n::tr_mark("Right-click on the player"),
        PALETTE_COMMAND => i18n::tr_mark("Command palette (Ctrl+K)"),
        DRAWER_PANEL => i18n::tr_mark("Player side drawer"),
        HOME_WIDGET => i18n::tr_mark("Home"),
        CONTROLBAR_BUTTON => i18n::tr_mark("Control bar (Customize Player)"),
        TRAY_ITEM => i18n::tr_mark("Tray menu"),
        NOTIFY => i18n::tr_mark("Desktop notifications"),
        DOWNLOADS => i18n::tr_mark("Downloads panel"),
        DOWNLOADS_ACTION => i18n::tr_mark("Downloads panel button"),
        DOWNLOADS_URL => i18n::tr_mark("Downloads panel: paste a link"),
        STREAMS_MUSIC => i18n::tr_mark("Streams hub → Music"),
        _ => "",
    }
}

/// Localized description of a contribution point for the Extensions window.
pub fn describe_localized(point: &str) -> Cow<'static, str> {
    i18n::tr_dyn(describe(point))
}

/// Keep known points, drop the rest (newer manifests on an older Vivi).
pub fn known(v: Vec<Contribution>) -> Vec<Contribution> {
    v.into_iter()
        .filter(|c| {
            let ok = POINTS.contains(&c.point.as_str());
            if !ok {
                eprintln!("vivi: unknown contribution point {:?} ignored", c.point);
            }
            ok
        })
        .collect()
}

/// Entries that moved to another plugin: (old plugin, its command, new plugin, new command).
/// Scene detection moved from Scene Chapters into Chapters & Previews (chapter-thumbnails
/// 1.2.0, `scenes-detect`); the old package keeps its "Detect scene chapters" entries for
/// Vivi with only it installed, and they are hidden while the new one offers the same.
pub const MOVED: [(&str, &str, &str, &str); 1] = [(
    "scene-chapters",
    "detect",
    "chapter-thumbnails",
    "scenes-detect",
)];

/// Indices of `entries` (plugin id, command) at one point to leave out: old entries whose
/// replacement (see [`MOVED`]) is there too.
pub fn superseded(entries: &[(&str, &str)]) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, (id, cmd))| {
            MOVED.iter().any(|(oid, ocmd, nid, ncmd)| {
                id == oid && cmd == ocmd && entries.iter().any(|(i, c)| i == nid && c == ncmd)
            })
        })
        .map(|(i, _)| i)
        .collect()
}

/// Role and entries for catalog packages released before manifests had them.
pub fn known_defaults(id: &str) -> (Role, Vec<Contribution>) {
    let c = Contribution::new;
    match id {
        "youtube" => (
            Role::Source,
            vec![
                c(SIDEBAR_SOURCE, "YouTube", ""),
                c(PALETTE_COMMAND, "YouTube: list the playlist URL", "add"),
            ],
        ),
        "offline-downloads" => (
            Role::Feature,
            vec![
                c(
                    PALETTE_COMMAND,
                    "Downloads: add the playing stream",
                    "add-current",
                ),
                c(PALETTE_COMMAND, "Downloads: show the queue", "show"),
                c(CONTEXT_PLAYER, "Download for offline", "add-current").when(&["stream"]),
                c(TRAY_ITEM, "Show downloads", "show"),
                c(NOTIFY, "Download finished or failed", ""),
            ],
        ),
        "equalizer" => (
            Role::Feature,
            vec![c(MENU_AUDIO, "Show equalizer preset", "show")],
        ),
        "night-mode" => (Role::Feature, vec![]),
        "subtitle-sync" => (
            Role::Feature,
            vec![
                c(MENU_SUBTITLES, "Auto-sync subtitles", "sync"),
                c(PALETTE_COMMAND, "Auto-sync subtitles", "sync"),
            ],
        ),
        "chapter-thumbnails" => (
            Role::Feature,
            vec![c(
                PALETTE_COMMAND,
                "Generate chapter thumbnails",
                "generate",
            )],
        ),
        "scene-chapters" => (
            Role::Feature,
            vec![
                c(MENU_VIDEO, "Detect scene chapters", "detect"),
                c(PALETTE_COMMAND, "Detect scene chapters", "detect"),
            ],
        ),
        "ab-loop" => (
            Role::Feature,
            vec![c(CONTEXT_PLAYER, "Clear A-B loop", "clear")],
        ),
        "cut-export" => (
            Role::Feature,
            vec![
                c(CONTEXT_PLAYER, "Set clip start here", "set-in"),
                c(CONTEXT_PLAYER, "Set clip end here", "set-out"),
                c(PALETTE_COMMAND, "Export clip", "export"),
            ],
        ),
        "playback-stats" => (
            Role::Feature,
            vec![c(PALETTE_COMMAND, "Show playback statistics", "show")],
        ),
        "acoustid" => (
            Role::Feature,
            vec![c(CONTEXT_PLAYER, "Identify with AcoustID", "identify").when(&["local", "audio"])],
        ),
        "sponsorblock" => (
            Role::Feature,
            vec![c(CONTEXT_PLAYER, "Undo SponsorBlock skip", "undo").when_source(&["youtube"])],
        ),
        "scrobbler" => (
            Role::Feature,
            vec![c(TRAY_ITEM, "Scrobbler status", "status")],
        ),
        _ => (Role::Feature, vec![]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conditions_follow_what_is_playing() {
        let yt_song = Playing::of("https://music.youtube.com/watch?v=abc", true);
        let yt_video = Playing::of("https://www.youtube.com/watch?v=abc", false);
        let radio = Playing::of("http://ice.example.org:8000/jazz", true);
        let song = Playing::of("/music/a.flac", true);
        let film = Playing::of("/films/b.mkv", false);
        let nothing = Playing::default();
        assert_eq!(yt_song.host, "music.youtube.com");
        assert_eq!(yt_video.host, "youtube.com");
        assert_eq!(radio.host, "ice.example.org");
        let w = |kinds: &[&str], sources: &[&str]| {
            Contribution::new(CONTEXT_PLAYER, "x", "x")
                .when(kinds)
                .when_source(sources)
                .conditions()
        };
        let all = [&yt_song, &yt_video, &radio, &song, &film];
        let shown = |c: &When| all.iter().map(|p| c.applies(p)).collect::<Vec<_>>();
        // No conditions: always, even with nothing playing (as before #93).
        assert_eq!(shown(&w(&[], &[])), [true; 5]);
        assert!(w(&[], &[]).applies(&nothing));
        assert!(!w(&["stream"], &[]).applies(&nothing));
        assert_eq!(
            shown(&w(&["stream"], &[])),
            [true, true, true, false, false]
        );
        assert_eq!(
            shown(&w(&["local", "audio"], &[])),
            [false, false, false, true, false]
        );
        assert_eq!(
            shown(&w(&["video"], &[])),
            [false, true, false, false, true]
        );
        assert_eq!(
            shown(&w(&[], &["youtube"])),
            [true, true, false, false, false]
        );
        assert_eq!(
            shown(&w(&[], &["youtube-music"])),
            [true, false, false, false, false]
        );
        assert_eq!(
            shown(&w(&["video"], &["youtube"])),
            [false, true, false, false, false]
        );
        assert_eq!(
            shown(&w(&[], &["example.org"])),
            [false, false, true, false, false]
        );
        // "notexample.org" is not a sub-domain of example.org.
        assert!(!w(&[], &["example.org"]).applies(&Playing::of("http://notexample.org/s", true)));
        // Unknown tags and names are ignored / never match.
        assert_eq!(shown(&w(&["podcast"], &[])), [true; 5]);
        assert_eq!(shown(&w(&[], &["nosuchsource"])), [false; 5]);
        assert_eq!(
            w(&["stream", "audio"], &["youtube-music"]).describe(),
            "streams, audio, YouTube Music"
        );
    }

    #[test]
    fn conditions_in_manifests() {
        #[derive(serde::Deserialize)]
        struct M {
            contributes: Vec<Contribution>,
        }
        let m: M = toml::from_str(
            "[[contributes]]\npoint = \"context.player\"\nlabel = \"A\"\ncommand = \"a\"\n\
             when = \"Stream\"\nwhen_source = [\"youtube\", \" \"]\n\
             [[contributes]]\npoint = \"context.player\"\ncommand = \"undo\"\nhidden = true\n\
             [[contributes]]\npoint = \"context.player\"\ncommand = \"b\"\n",
        )
        .unwrap();
        let c = &m.contributes;
        assert_eq!(c[0].when, ["stream"]);
        assert_eq!(c[0].when_source, ["youtube"]);
        assert!(!c[0].hidden && c[1].hidden);
        assert!(c[2].conditions().is_empty());
        assert_eq!(c[1].conditions().describe(), "when the plugin offers it");
    }

    #[test]
    fn moved_entries_hidden_only_with_the_replacement() {
        let both = [
            ("scene-chapters", "detect"),
            ("chapter-thumbnails", "generate"),
            ("chapter-thumbnails", "scenes-detect"),
        ];
        assert_eq!(superseded(&both), vec![0]);
        // Chapter Thumbnails before 1.2 has no scenes-detect: the old entry stays.
        assert!(superseded(&[
            ("scene-chapters", "detect"),
            ("chapter-thumbnails", "generate")
        ])
        .is_empty());
        assert!(superseded(&[("chapter-thumbnails", "scenes-detect")]).is_empty());
    }

    #[test]
    fn points_are_described_and_defaults_known() {
        for p in POINTS {
            assert!(!describe(p).is_empty(), "{p}");
        }
        for id in ["youtube", "offline-downloads", "cut-export", "x"] {
            let (_, v) = known_defaults(id);
            assert_eq!(known(v.clone()), v, "{id}");
        }
        assert_eq!(Role::parse("Source"), Role::Source);
        assert_eq!(Role::parse(""), Role::Feature);
        let v = known(vec![Contribution::new("menu.future", "x", "y")]);
        assert!(v.is_empty());
    }
}
