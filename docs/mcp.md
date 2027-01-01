# Controlling Vivi from AI agents (MCP)

`vivi-mcp` is a small separate binary that speaks the
[Model Context Protocol](https://modelcontextprotocol.io) over **stdio** and forwards tool
calls to a running Vivi through a local control socket. The player itself only gains a
tiny socket listener (`src/ipc/`); the MCP server links nothing but `std` and
`serde_json`.

```
AI client (Claude Desktop, Cursor, …) ──stdio/JSON-RPC──▶ vivi-mcp ──Unix socket/JSON lines──▶ vivi
```

## 1. Enable remote control in Vivi

The socket is **off by default**. Turn on *Settings → Controls → Remotes → Allow AI
agents and scripts* (Settings → General → Remote control before 0.15) and restart Vivi, or start it once with `VIVI_IPC=1 vivi`.

The socket is `$XDG_RUNTIME_DIR/vivi.sock` (fallback `~/.cache/vivi/vivi.sock`, override
with `VIVI_SOCKET`), created with mode `0600`: only your user can connect. There is no
network listener.

## 2. Get `vivi-mcp`

It is built together with Vivi: `cargo build --release` produces `target/release/vivi-mcp`
next to `target/release/vivi`. The Arch package installs it to `/usr/bin/vivi-mcp`, the
Flatpak to `/app/bin/vivi-mcp`. `vivi-mcp --help` prints the socket path it will use.

## 3. Configure your client

The fastest ways, if you already have `vivi-mcp` on your `PATH` (or next to `vivi`):

- On [viviplayer.app/ai-agents.html](https://viviplayer.app/ai-agents.html), use **Add to Cursor** or **Add to VS Code** (official install deeplinks).
- In Vivi, *Settings → Controls → Remotes → Connect to…* lists Claude Desktop, Cursor and VS Code when their config or install is found. Connect writes a `vivi` stdio entry (a `.bak` backup is kept first); it is idempotent and leaves other servers alone.

**Claude Desktop** (`~/.config/Claude/claude_desktop_config.json`,
macOS `~/Library/Application Support/Claude/claude_desktop_config.json`):

```json
{
  "mcpServers": {
    "vivi": { "command": "/usr/bin/vivi-mcp" }
  }
}
```

**Cursor** (`~/.cursor/mcp.json`, or `.cursor/mcp.json` in a project):

```json
{
  "mcpServers": {
    "vivi": { "command": "vivi-mcp", "args": [] }
  }
}
```

**Claude Code**: `claude mcp add vivi -- vivi-mcp`

**VS Code / GitHub Copilot** (`.vscode/mcp.json`):

```json
{ "servers": { "vivi": { "type": "stdio", "command": "vivi-mcp" } } }
```

**Windsurf, Zed, Continue, Cline, …**: any client that launches stdio servers works with
`command: vivi-mcp`. If the client does not inherit `XDG_RUNTIME_DIR`, pass the socket
explicitly: `"env": { "VIVI_SOCKET": "/run/user/1000/vivi.sock" }`.

**Flatpak**: use `"command": "flatpak", "args": ["run", "--command=vivi-mcp", "io.github.loafer19.vivi"]`.

## Protocol

`vivi-mcp` is **dual-era**:

- Clients that open with `initialize` (the handshake revisions **2025-11-25**, 2025-06-18,
  2025-03-26, 2024-11-05) get the version they asked for (unknown versions get 2025-11-25).
  Capabilities: `tools` (`listChanged`), `resources` (`subscribe`), `prompts`.
- Requests that carry `io.modelcontextprotocol/protocolVersion` in `_meta` are served
  statelessly as **2026-07-28**: no handshake, `server/discover`, `resultType`,
  `ttlMs`/`cacheScope` on lists, `io.modelcontextprotocol/serverInfo` in result `_meta`,
  `UnsupportedProtocolVersionError` (-32022, with the supported list) for unknown versions,
  and `subscriptions/listen` for change notifications.

Every tool has a `title` and annotations (`readOnlyHint`, `destructiveHint`, `idempotentHint`,
`openWorldHint`); clients that honor them ask before destructive calls (replacing or clearing
the queue, removing entries, overwriting a playlist, running plugin commands). Arguments are
checked against the input schema before anything reaches Vivi (types, required, enums,
ranges, unknown keys); a bad call returns a tool error (`isError: true`) that says what to
fix. Results always carry `structuredContent`; list tools take `offset` / `limit` and return
`{total, offset, items, next_offset}` (declared as `outputSchema`, as is `get_status`).

## Tools

**Now playing and transport**

| Tool | Arguments | What it does |
|---|---|---|
| `get_status` | – | Title, artist, album, path, position, duration, volume, mute, speed, playing, subtitles and offset, audio/subtitle track, queue position, chapter, repeat, shuffle, EQ preset, `lyrics_available`, `is_stream`, `has_video` |
| `play`, `pause`, `toggle_pause`, `stop` | – | Transport (`stop` pauses and rewinds) |
| `seek` | `position` *or* `offset` (s) | Absolute or relative seek |
| `set_volume` | `level`, `muted` | Volume in % and/or mute |
| `set_speed` | `speed` (0.1–4) | Playback speed |
| `set_repeat` | `mode` (`off`/`one`/`all`) | Repeat the item or the whole queue |
| `set_shuffle` | `enabled` | Shuffle the queue or restore its order |

**Finding and opening media**

| Tool | Arguments | What it does |
|---|---|---|
| `open` | `target` | Play a file path or URL now, replacing the queue (yt-dlp sites work when yt-dlp is installed) |
| `search_library` | `query`, `kind`, `offset`, `limit` | Words matched in title/artist/album/genre/path of the scanned library |
| `list_recent` | `query`, `kind`, `offset`, `limit` | The Recent list from Home: files, folders, playlists, streams, radio, web video, Free Music, newest first |
| `open_network_stream` | `target`, `name`, `queue` | Play (or queue) a stream URL: Internet radio, IPTV `.m3u8`/HLS, DASH, RTMP/RTSP/UDP, Icecast. `name` is shown while it loads |
| `search_streams` | `query`, `kind` (`radio`/`tv`), `limit` | Search radio-browser.info, SomaFM, iptv-org TV, your Network Streams favorites and playlists; each item has `kind` (`radio` / `tv`) and a `url` for `open_network_stream` (network; may take a few seconds). `kind: radio` asks only the radio directories, `tv` only iptv-org; favorites and your playlists are split per entry. Fails while the Network Streams plugin is off |

**Queue and playlists**

| Tool | Arguments | What it does |
|---|---|---|
| `playlist_list` | `offset`, `limit` | Queue entries: `index`, `path`, `title`, `current` |
| `playlist_add` | `target` | Append to the queue |
| `playlist_play` | `index` | Jump to a queue entry |
| `playlist_move` | `from`, `to` | Move an entry (0-based final position) |
| `playlist_remove` | `index` | Remove one entry (destructive) |
| `playlist_clear` | `keep_current` (default true) | Empty the queue, keeping the playing item unless `false` (destructive) |
| `next`, `previous` | – | Queue navigation |
| `list_saved_playlists` | `offset`, `limit` | Library → Playlists: `name`, `path`, `entries` |
| `open_saved_playlist` | `name`, `queue` | Play a saved playlist, or append it |
| `save_queue_as_playlist` | `name`, `overwrite` | Save the queue as a playlist; an existing name needs `overwrite: true` |

**Tracks, subtitles, chapters**

| Tool | Arguments | What it does |
|---|---|---|
| `list_audio_tracks` / `set_audio_track` | `id` (integer, `auto` or `no`) | Audio tracks (`id`, `title` with language, `selected`) and switching |
| `list_subtitle_tracks` / `set_subtitle_track` | `id` (integer, `auto` or `no`) | Subtitle tracks (embedded and external); `no` turns them off |
| `set_subtitles` | `enabled` | Show/hide subtitles |
| `set_subtitle_offset` | `seconds` *or* `delta` *or* `reset` | Subtitle timing (positive = later), saved per file |
| `search_subtitles` | `query` (title, episode or IMDb id `tt…`), `languages` (`en,uk`), `limit` | OpenSubtitles results for the playing file: hash matches first (`hash_match`), then by name/IMDb (`Show S01E05` and `Movie (2020)` are searched by season / episode or year); `file_id`, `language`, `downloads`, `rating`, `hearing_impaired`, `fps`, `trusted`, `machine_translated`. Needs the API key in the Subtitle Search plugin |
| `load_subtitle` | `file_id`, `language` | Download (one from the daily quota; cached copies are free) and show it |
| `sync_subtitles` | – | Align the external subtitle to the audio (Subtitle Auto-Sync plugin, background) |
| `get_chapters` | – | `current` index and `chapters` (`index`, `title`, `start` s) |
| `seek_chapter` | `index` *or* `offset` (+1/-1) | Jump to a chapter |

**Bookmarks, A-B loop, sleep timer**

| Tool | Arguments | What it does |
|---|---|---|
| `list_bookmarks` | – | Bookmarks of the playing file (`time` s, `label`, `note`, `thumb`, `created`), sorted; the 0-based index is used below |
| `add_bookmark` | `label`, `note` (optional) | Bookmark the playing position; `added: false` when one is already within half a second; returns `index` and the list |
| `remove_bookmark` | `index` | Delete a bookmark and its saved frame (destructive) |
| `jump_to_bookmark` | `index` | Seek to a bookmark |
| `export_bookmarks_as_chapters` | `to` (`player`/`file`), `path` | `player`: add the bookmarks to the chapter list until the file closes (`added`, `chapters`); `file`: write an FFmpeg metadata chapters file (the file's chapters plus bookmarks; default `<video>.ffmetadata` next to a local video) for `mpv --chapters-file=` or `ffmpeg -i video -i file -map_metadata 1 -codec copy out` |
| `get_ab_loop` / `set_ab_loop` | `set` (`a`/`b`: at the playhead) *or* `a`, `b` (s, `null` clears) *or* `clear` | The A-B loop (`a`, `b`, `active`, `state`); the seek bar, side panel and top-bar chip follow |
| `get_sleep_timer` | – | `mode` (`off`, `min:<n>`, `eof`, `chapter`, `items:<n>`), `active`, `remaining` s, `items_left`, `fade` s |
| `set_sleep_timer` | `minutes` (1–1440) *or* `timer` | Pause after some minutes, at the end of the file (`eof`) or chapter (`chapter`), or after n queue items (`items:<n>`); fades the volume out first |
| `cancel_sleep_timer` | – | Turn the sleep timer off |

**Audio, lyrics, visualizer, screenshots**

| Tool | Arguments | What it does |
|---|---|---|
| `list_eq_presets` / `set_eq_preset` | `name` | Built-in and custom EQ presets; `Off` turns the equalizer off |
| `get_lyrics` | – | Lines shown by the Lyrics plugin, `synced`, `current_line`, `source`, `offset_seconds`, `karaoke` |
| `set_lyrics_offset` | `seconds` *or* `delta` *or* `reset` | Synced-lyrics timing (±30 s), saved per track |
| `set_karaoke` | `enabled` | Open or close the karaoke view |
| `set_visualizer` | `mode` (name, `next` or `prev`; optional), `style` (optional) | Music visualizer mode and style (remembered); returns `mode`, `modes`, `style`, `styles` and `showing` (music or radio without video is playing). Spectrum styles: Bars, LED, Mountain, Dots; Radial: Rays, Cover. Old names still work |
| `screenshot` | `mode` (`subtitles`/`video`/`window`), `path`, `overwrite`, `save`, `image` | Captures the frame and returns it as **image content** (≤ 4 MB) plus the saved path; `save: false` keeps no file. `path` must be an absolute `.png`/`.jpg`/`.webp` that does not exist (unless `overwrite`). Errors on audio-only items |

**Plugins**

| Tool | Arguments | What it does |
|---|---|---|
| `list_plugins` | – | Plugins: `id`, `name`, `version`, `kind`, `enabled` |
| `plugin_info` | `id` | Description, author, version and setting keys/titles (no values) |
| `list_plugin_commands` | `offset`, `limit` | Commands enabled plugins contribute to the command palette, player/item context menus, Subtitles/Audio/Video menus, tray, control bar and Sources: `plugin`, `command`, `label`, `points`, `where`, `takes_target` |
| `run_plugin_command` | `plugin`, `command`, `target` | Run one of them (only declared contributions can run; `target` is the item path for library-item actions) |
| `plugin_<id>_<command>` | `target` for item actions | **Every plugin contribution is also a tool of its own**, generated from the list above, so installing a plugin gives the agent its commands. The list is re-read on `tools/list`; subscribers get `notifications/tools/list_changed` when plugins change |

**Downloads**

| Tool | Arguments | What it does |
|---|---|---|
| `download_start` | `url`, `target`, `options` | Start a download and return `{id, state: "queued"}` immediately. `url` is an http(s) media URL, a `magnet:?xt=urn:btih:` link (40 hex or 32 base32 characters), or a `.torrent` path or http(s) URL. Optional `target` is a save-path hint (no `..`); optional `options` is a JSON object. Both are forwarded to the plugin after the URL. Routing is the same as Library → Downloads (`downloads.url`): magnet links and `.torrent` files go to the enabled torrent plugin. The transfer runs in the background; poll `download_status`. Errors: invalid url; a structured `plugin_missing` error (`error`, `plugin` = `torrent-streaming`, `message`) when a magnet or `.torrent` target has no enabled torrent plugin; no `downloads.url` plugin for other URLs |
| `download_status` | `id` | `id`, `url`, `state` (`queued`, `running`, `done`, `failed`, `cancelled`; a paused plugin job stays `running`), `progress` (percent, 0–100), `bytes`, `total` (0 if unknown), `speed` (bytes per second), `path` (output file, empty until known), `error` (set when failed or cancelled). Unknown id is an error |
| `download_cancel` | `id` | Cancel that download. Returns the same object as `download_status`. Unknown id is an error. A download that is already `done` or `failed` stays that way; cancelling twice is safe |
| `download_list` | – | Downloads started by `download_start` in this session, newest first, each with the same fields as `download_status` |

IPTV / radio: `open` also plays URLs, but `open_network_stream` validates the URL, can
queue instead of replacing, and shows a station name. A whole `.m3u` playlist URL can be
passed to `open` (mpv expands it into the queue).

## Resources and notifications

| URI | Content |
|---|---|
| `vivi://status` | `get_status` (an update is sent when anything but the position changes) |
| `vivi://playlist` | The queue |
| `vivi://recent` | The Recent list |
| `vivi://lyrics` | Lyrics of the current track (updates ignore the moving line index) |
| `vivi://plugin-commands` | Plugin contributions |

Subscribe with `resources/subscribe` (handshake clients) or `subscriptions/listen` with
`resourceSubscriptions` / `toolsListChanged` (2026-07-28; acknowledged with
`notifications/subscriptions/acknowledged`, notifications carry the subscription id).
`vivi-mcp` polls Vivi once a second while something is subscribed (`VIVI_MCP_POLL_MS`
overrides the interval) and sends `notifications/resources/updated` /
`notifications/tools/list_changed`.

## Prompts

`now_playing`, `play_radio` (`query`), `queue_from_library` (`query`, `count`) and
`fix_subtitles` (`language`): ready-made requests a client can offer in its prompt menu.

## Testing

- Automated: `cargo test --test mcp` runs the real `vivi-mcp` binary against a fake Vivi
  socket: handshake and stateless requests, every tool listed with annotations, argument
  validation, pagination, queue tools, plugin tools, screenshots as images, prompts, and
  change notifications in both eras. `cargo test --bin vivi-mcp` covers the helpers.
- MCP Inspector against a running Vivi:
  `VIVI_IPC=1 vivi &` then `npx @modelcontextprotocol/inspector target/release/vivi-mcp`.
- By hand:
  ```sh
  printf '%s\n' '{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"get_status","arguments":{}}}' | vivi-mcp
  ```
- The socket can also be scripted directly:
  `echo '{"cmd":"status"}' | socat - UNIX-CONNECT:$XDG_RUNTIME_DIR/vivi.sock`.
  Socket-only (no MCP tool): `{"cmd":"drawer","args":{"plugin":"<id>","open":true}}` opens
  (`false` closes, `"toggle"` toggles) the player side drawer on a plugin's tab for
  screenshots and tests; it answers `{open, tab, tabs, shown}`.

## Security

- Local only: a `0600` Unix socket, no network listener; nothing leaves the machine except
  the network searches you ask for (streams, subtitles).
- The OpenSubtitles API key never leaves Vivi: `search_subtitles` / `load_subtitle` run
  inside Vivi's socket thread and return results only.
- No file reading beyond media: tools return paths, and the only file `vivi-mcp` reads is
  the screenshot Vivi just wrote. Screenshots never overwrite a file unless asked;
  `save_queue_as_playlist` writes only into Vivi's playlist folder.
- Plugin commands are limited to what plugins declare as contributions; plugin settings
  cannot be read or changed.
- Downloads use the same `downloads.url` routing as Library → Downloads. The file is written
  where that plugin saves it; `target` is only a hint forwarded to the plugin.

## Limitations

- Linux and macOS only (Unix socket); on Windows `vivi-mcp` reports that it is unsupported.
- stdio transport only; no Streamable HTTP (it would need an authenticated local listener).
- The setting takes effect after a restart; one Vivi instance owns the socket.
- `search_library` covers the scanned library only (Settings → Library folders).
- Not exposed: plugin settings, enabling/disabling plugins, Free Music search (use its
  plugin commands), the Network Streams program guide, audio effects other than the EQ.
