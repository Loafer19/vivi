# Install Vivi

## Linux one-liner

Linux (x86_64):

```sh
curl -fsSL https://viviplayer.app/install.sh | sh
```

- On Arch and derivatives it builds the `vivi-bin` package with `makepkg -si`.
- Elsewhere it puts `vivi`, `vivi-mcp`, the desktop file and icons into `~/.local` and tells you if `libmpv` is missing (e.g. `sudo apt install libmpv2`).
- Downloads are checked against the release `SHA256SUMS`.
- Update by running it again. Remove with `curl -fsSL https://viviplayer.app/install.sh | sh -s -- --uninstall` (settings and library stay).
- [Read the script](site/install.sh) first if you like.

## Packages

Downloads: [Releases](https://github.com/Loafer19/vivi/releases/latest) (each with `SHA256SUMS`).

| Platform | Package |
|---|---|
| Arch / Omarchy | `packaging/aur/vivi-bin` (prebuilt, checksum pinned) or `packaging/arch/vivi` (from source): `makepkg -si` |
| Any Linux | `vivi-<version>-linux-x64.AppImage` or `vivi-<version>-linux-arm64.AppImage` (slim libmpv bundled, ~45 MB): `chmod +x` and run; updates in place through zsync |
| Linux Flatpak | `vivi-<version>-linux-x64.flatpak`: `flatpak install --user vivi-<version>-linux-x64.flatpak` (runtime from Flathub). Build it yourself with `packaging/flatpak/` (see `packaging/README.md`) |
| Linux tarball | `vivi-<version>-linux-x64.tar.gz` / `-linux-arm64.tar.gz` (needs system `mpv`) with `.desktop` file and icons |
| NixOS / Nix | `nix run github:Loafer19/vivi` (Linux; or `nix build` / `nix develop` in a checkout) |
| Windows 10/11 | `vivi-<version>-windows-x64-setup.exe` / `-windows-arm64-setup.exe`: per-user installer (no admin) into `%LOCALAPPDATA%\Programs\Vivi`, Start menu shortcut, uninstall from Settings → Apps; VC++ runtime included |
| Windows portable | `vivi-<version>-windows-x64-portable.zip` / `-windows-arm64-portable.zip`: unzip, run `vivi.exe` (`libmpv-2.dll` included) |
| macOS (Apple Silicon, best effort) | `vivi-<version>-macos-arm64.zip`: ad-hoc signed `Vivi.app`; right-click → Open the first time |

The Nix flake wraps the GUI libraries Vivi loads at runtime. It does not bundle `ffmpeg` or `yt-dlp`; both are optional (see below).

## Build from source (Arch / Omarchy)

```sh
sudo pacman -S --needed mpv rust base-devel libxkbcommon wayland mesa xdg-desktop-portal
# optional: ffmpeg (library thumbnails), yt-dlp (YouTube & other sites)
git clone https://github.com/Loafer19/vivi && cd vivi
cargo build --release
./target/release/vivi ~/Videos/film.mkv
```

- Debian/Ubuntu: `sudo apt install libmpv-dev libxkbcommon-x11-0 libfontconfig1-dev`.
- A system `ffmpeg` on PATH is used for library thumbnails and album covers. The YouTube plugin can install a managed yt-dlp (and a small ffmpeg when a download needs to merge or convert). Local playback needs neither.
- Your own build has no built-in Jamendo and AcoustID keys: add yours in Settings, or set `VIVI_JAMENDO_CLIENT_ID` and `VIVI_ACOUSTID_KEY` when building.

Debugging: `VIVI_LOG=1` (position/track log), `VIVI_MPV_DEBUG=1` (verbose mpv log), `VIVI_X11=1` (force XWayland).

## Set Vivi as the default player (Linux)

`vivi.desktop` declares the common video/audio MIME types and is installed by the packages
(for the tarball: copy it to `~/.local/share/applications/`). Then:

```sh
# all types listed in the desktop file
grep '^MimeType=' /usr/share/applications/vivi.desktop | cut -d= -f2 | tr ';' '\n' \
  | xargs -r xdg-mime default vivi.desktop
# or a single type
xdg-mime default vivi.desktop video/mp4
xdg-mime query default video/x-matroska   # → vivi.desktop
```

## Drag & drop on Wayland

winit (the windowing library under Slint) does not support drag & drop on Wayland yet.
Until it does, run Vivi through XWayland when you want to drop files onto the window:
`VIVI_X11=1 vivi` (or add `VIVI_X11=1` to the `Exec=` line of a copy of `vivi.desktop`).
Opening files from the file manager, the command line or the library works natively.
