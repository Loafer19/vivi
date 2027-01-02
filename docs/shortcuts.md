# Keyboard shortcuts and controls

Press `?` in Vivi to see this list. Shortcuts can be changed in Settings → Controls → Keyboard Shortcuts.

## Keyboard shortcuts

## Keyboard shortcuts
| Key | Action |
|---|---|
| Ctrl+K | Command palette |
| Ctrl+F | Search the library |
| Space / K | Play / pause |
| → | Seek forward (Shift: long skip) |
| ← | Seek back (Shift: long skip) |
| ↑ | Volume up |
| ↓ | Volume down |
| < / > | Playback speed down / up |
| Backspace | Reset playback speed (1×) |
| F | Fullscreen |
| P | Miniplayer on / off |
| M | Mute |
| S | Stop |
| Ctrl+W | Close media |
| N / Shift+N | Next / previous in queue |
| Shift+L | A-B loop: set A / set B / clear |
| Alt+A | A-B loop: set A here |
| Alt+B | A-B loop: set B here |
| Alt+C | A-B loop: clear |
| Alt+← / Alt+→ | A-B loop: nudge the last set point by one frame |
| , / . | One frame back / forward (paused; 1 s while playing) |
| L | Lyrics display: Off / Text / Karaoke |
| Ctrl+L | Find lyrics |
| [ / ] | Lyrics timing offset ±0.1 s (Shift: 0.5 s) |
| - | Pitch −1 semitone (tempo unchanged) |
| = / + | Pitch +1 semitone (tempo unchanged) |
| 0 | Reset pitch to 0 st |
| Alt+Z / Alt+X | Subtitle offset ±0.1 s (Alt+Shift: 1 s), per file |
| Z / X | Subtitle offset ±0.1 s (Shift: 1 s), per file |
| V / Shift+V | Next / previous visualizer mode (music and radio) |
| R | Start / stop recording |
| Ctrl+\\ | Hide / show the interface |
| Ctrl+Q | Quit |
| Ctrl+O | Open file |
| Ctrl+, | Settings |
| Ctrl+E | Extensions |
| Ctrl+B | Add bookmark |
| ? | Keyboard shortcuts |
| Alt+E | Next equalizer preset (turns it on) |
| Alt+Shift+E | Equalizer on / off |
| Alt+K | Skip intro, credits or segment (the Skip button) |
| Alt+Shift+K | Undo the last skip or mute |
| Esc | Close the top dialog or panel, then leave miniplayer / fullscreen |
| Double-click | Fullscreen (default, Settings → Controls → Mouse) |
| Click | Play / pause (default, Settings → Controls → Mouse) |
| Right-click | Context menu |
| Drop files | Open files or add them to the queue |


Keys that match no shortcut go to mpv, so mpv's own defaults and the key bindings of plugin packages keep working. Plugin shortcuts are listed in the same Settings page and can be rebound or cleared there.

## Controls settings

Settings → **Controls** has four pages:

- **Seeking & Steps**: short skip (`←` / `→`), long skip (`Shift` + `←` / `→`), *Seek precisely*, the volume step (`↑` / `↓`) and the **Speed step** (0.05, 0.1 or 0.25; default 0.05). The speed step applies to the `<` / `>` shortcuts, the side panel's speed slider and the scroll wheel set to *Speed*.
- **Keyboard Shortcuts**: the table above, plus plugin shortcuts.
- **Mouse**: what each button does on the video. *Left click*, *Left double-click*, *Middle click*, *Back button (4)* and *Forward button (5)* each pick Play / pause, Mute, Fullscreen, Next or Previous in queue, a short or long skip, or Nothing. By default a click plays / pauses and a double-click toggles fullscreen. **Scroll wheel** over the video picks Volume, Speed, Seek or Nothing (the default), with *Reverse scroll direction*. Right-click (context menu) and dropping files are fixed.
- **Remotes**: *Phone remote control* (the Remote Control extension) and *Allow AI agents and scripts* (the local control socket for vivi-mcp). *Connect to…* writes a `vivi-mcp` entry into Claude Desktop, Cursor or VS Code when they are found. See [dev/mcp.md](dev/mcp.md).

See also: [features.md](features.md) · [install.md](install.md).
