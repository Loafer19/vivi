# Vivi features

A fast, lightweight media player written in Rust (Slint + libmpv), inspired by
[Juxtopposed's VLC redesign](https://www.youtube.com/watch?v=ERFeOgqk324).
Short overview: [README](../README.md) · Install: [install.md](install.md) · Shortcuts: [shortcuts.md](shortcuts.md) · Step-by-step [guides](https://viviplayer.app/guides/).

![Vivi](screenshots/player.png)

## Playback & video

- Plays nearly any format through libmpv, with hardware decoding (`hwdec=auto-safe`).
- Queue (add, reorder, remove), saved `.m3u` playlists, resume where you left off, recent files.
- Open files from the file dialog, the command line (several files are queued) or by drag & drop.
- Side panel with **Subtitles / Audio / Video / Playback** tabs: tracks, delays, aspect ratio, rotation, zoom, colour adjustments, speed, chapters.
- Bookmarks (`Ctrl+B`) with frame thumbnails, shown as pins on the seek bar; use them as chapters or export them as an FFmpeg chapters file.
- A-B loop and frame stepping; the loop shows on the seek bar and its edges can be dragged.
- Sleep timer: minutes, end of file, end of chapter or after N queue items, with a fade-out.
- Status chips in the top bar for the sleep timer, loudness normalization, A-B loop, speed and remote control.
- Seek-bar hover preview with frame thumbnails (Chapter Thumbnails extension).
- Skip Intro & Credits: one Skip button for intro/credits chapters, your own per-show ranges and SponsorBlock segments.
- Per-show presets for delays, subtitle size/position and track languages.
- Recording of live streams (`R`).

## Interface

- UI based on the Figma "VLC Redesign": thick seek bar with hover time, Figma icons, System, Light, Dark and OLED (pure black) themes, accent colour.
- Controls and cursor auto-hide; what hides, when and how is configurable (Settings → Interface → Auto-hide).
- Figma-matched menus, dropdowns and cone volume control.
- Responsive layout down to 480×320.
- Miniplayer (`P`): compact always-on-top window with an optional queue view.
- Customizable bottom bar (16 items) with Minimal / Default / Power profiles.
- Settings (`Ctrl+,`) with search and Basic/Advanced mode; command palette (`Ctrl+K`).
- First-run onboarding: theme, accent colour, hotkeys intro.
- Interface language in Settings → General → Language.

| Library | Side panel |
|---|---|
| <img src="screenshots/library-home.png" width="420"> | <img src="screenshots/panel-subtitles.png" width="420"> |

## Library

- Sidebar with an icon rail: home screen (Continue Watching, Listen Again, Favorites, Recently Added/Played), video folders with breadcrumbs, Streams, Music and playlists.
- Music by songs, albums, artists and genres; grid or list view, sorting, right-click menus, thumbnails via ffmpeg.
- Search (`Ctrl+F`): ranked, forgives typos, ignores case and diacritics, and reads keyboard-layout slips and transliteration.
- Bookmarks across all files under Library → Playlists → Bookmarks.
- Auto-tagger: identifies songs by audio fingerprint (AcoustID) or tags (MusicBrainz), merges several sources, previews every change and can undo it.

## Streams & web video

- **Streams hub** (Library → Streams): paste a URL (http, rtmp, rtsp, m3u, YouTube and other yt-dlp sites) or search radio stations from one bar.
- Tabs for Recent, Favorites, Radio, TV and Music; a now-playing card with ★, lyrics, record and download.
- **Network Streams**: internet radio (radio-browser.info), iptv-org TV, M3U/IPTV playlists, SomaFM and an XMLTV program guide.
- **Free Music**: Creative Commons and public-domain music from Jamendo, the Internet Archive and the Free Music Archive, with downloads for Internet Archive / FMA tracks.
- **YouTube & yt-dlp** (downloadable plugin): search YouTube, play, queue and download video or audio, with a Downloads panel.
- Music services such as YouTube Music come as marketplace plugins.

<img src="screenshots/streams.png" width="640" alt="Streams hub">

## Subtitles

- Subtitle tracks, external subtitle files and delays from the side panel.
- **Add Subtitles → From computer**: attach a subtitle to this file, or pair every video of a folder with its subtitle.
- Per-file subtitle offset (`Z` / `X`), saved and restored when the file opens again.
- **Subtitle Search** (OpenSubtitles): hash-first search, language chips, preview, one-click load, optional auto-load of exact matches.
- **Subtitle Auto-Sync** (downloadable plugin): `Alt+Y` aligns an external subtitle to the audio.

<img src="screenshots/add-subtitles.png" width="640" alt="Add Subtitles">

## Audio

- Audio output device, volume boost up to 150%.
- 10-band equalizer with VLC presets and custom presets (`Alt+E` cycles presets, `Alt+Shift+E` turns it on or off).
- Audio effects (compressor, reverb, delay) and video filters (adjust, crop, colour effects).
- Volume leveling: ReplayGain (track or album) and loudness normalization.
- Gapless playback and an optional soft crossfade between local music tracks.
- Pitch shift in semitones without changing tempo (`-` / `=` / `0`).
- Music visualizer for audio-only files and streams: Spectrometer, Scope, Spectrum, Envelope, Radial, Particles, Pitch and VU Meter.
- **Lyrics**: synced karaoke overlay or full-screen Karaoke view (`L` cycles Off / Text / Karaoke), from `.lrc` files, embedded tags or LRCLIB; click a line to jump there.

| Equalizer | Karaoke lyrics |
|---|---|
| <img src="screenshots/equalizer-presets.png" width="420"> | <img src="screenshots/lyrics-karaoke.png" width="420"> |

## Plugins

- Turn plugins on or off and change their settings in the **Extensions** window (`Ctrl+E`).
- Built-in: Music Visualizer, Skip Intro & Credits, Lyrics, Subtitle Search, Auto-tagger, Free Music, Network Streams.
- **Marketplace** (Settings → Extensions → Browse): install, update, roll back and uninstall plugins such as Discord Rich Presence, Remote Control, YouTube & yt-dlp, Night Mode, Playback Statistics, ListenBrainz Scrobbler, Subtitle Auto-Sync, SponsorBlock and Chapters & Previews. Catalog: [plugins.viviplayer.app](https://plugins.viviplayer.app).
- Any mpv Lua or JavaScript script in `~/.config/vivi/scripts/` shows up as an external plugin with its own toggle.
- Write your own: [plugin developer guide](https://plugins.viviplayer.app/dev/) · design notes: [dev/plugins-architecture.md](dev/plugins-architecture.md).

<img src="screenshots/extensions.png" width="420" alt="Extensions">

## AI agents / MCP

- `vivi-mcp` is a stdio [MCP](https://modelcontextprotocol.io) server that lets Claude Desktop, Cursor and other agents control a running player and start downloads in the background.
- Turn it on in Settings → Controls → Remotes → *Allow AI agents and scripts*, or run `VIVI_IPC=1 vivi`. *Connect to…* writes the client config for you.
- Setup and tool reference: [dev/mcp.md](dev/mcp.md) · [viviplayer.app/ai-agents.html](https://viviplayer.app/ai-agents.html).

## Platforms

- Linux (Wayland and X11), Windows 10/11 and macOS (Apple Silicon).
- MPRIS2 on Linux: media keys, `playerctl`, desktop widgets.
- Install options for every platform: [install.md](install.md).

All screenshots are in [docs/screenshots](screenshots). Code layout: [dev/architecture.md](dev/architecture.md).
