# Packaging

| Path | What |
|---|---|
| `vivi.desktop`, `vivi.svg`, `vivi.png` | Desktop entry and icons shared by all Linux packages |
| `arch/` | `vivi-bin` (prebuilt tarball) and `vivi` (from source) PKGBUILDs |
| `appimage/build-libmpv.sh` | Builds a slim libmpv into `./deps`: FFmpeg with decoders/demuxers only, mpv without CLI/JS/Blu-ray/DVD/CD/libarchive |
| `appimage/build-appimage.sh` | Bundles `target/release/vivi` + slim libmpv with linuxdeploy, drops host-provided libraries, packs with zstd -19 |
| `windows/` | Inno Setup installer (`vivi.iss`, `build-installer.ps1`), libmpv download + MSVC import library (`fetch-libmpv.ps1`), `vivi.ico` |
| `flatpak/` | Flatpak manifest (`io.github.loafer19.vivi`), AppStream metainfo, generated cargo sources |

## AppImage

```sh
packaging/appimage/build-libmpv.sh            # once; ~2 min on 8 cores
PKG_CONFIG_PATH=$PWD/deps/lib/pkgconfig LIBRARY_PATH=$PWD/deps/lib cargo build --release
packaging/appimage/build-appimage.sh vivi-dev-linux-x64.AppImage   # on x86_64; arm64 on aarch64
```

Size history: v0.8.0 was 105.7 MB (Ubuntu's libmpv pulled in x264/x265/SVT-AV1/aom/rav1e
encoders, codec2, flite voices, ICU data, LAPACK/Fortran, librsvg, SDL2, Blu-ray/DVD, ...).
With the slim libmpv it is about 44 MB (v0.9.0: 43.8 MB). Kept: Lua (yt-dlp hook), GnuTLS (https streams),
VA-API/VDPAU, libplacebo (Vulkan/OpenGL), png/mjpeg/webp encoders for screenshots.
Host-provided: glibc, GL/EGL, X11/xcb core, Wayland, D-Bus, systemd/udev, PulseAudio/ALSA, libdrm.

## Flatpak

```sh
flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo
flatpak-builder --user --install-deps-from=flathub --force-clean --repo=repo build-dir \
  packaging/flatpak/io.github.loafer19.vivi.yml
flatpak build-bundle repo vivi.flatpak io.github.loafer19.vivi
```

After changing `Cargo.lock`, regenerate the offline cargo sources with
[flatpak-cargo-generator](https://github.com/flatpak/flatpak-builder-tools/tree/master/cargo):
`python3 flatpak-cargo-generator.py Cargo.lock -o packaging/flatpak/cargo-sources.json`.
FFmpeg comes from the freedesktop runtime (H.264/HEVC via its `codecs-extra` extension);
yt-dlp is not bundled in the sandbox.

## Distribution packaging

- `aur/`: AUR packages `vivi-bin` (release tarball) and `vivi-git` (source), with `.SRCINFO`; see `aur/README.md`.
- `flathub/`: Flathub manifest, cargo sources and metainfo for the submission; see `flathub/README.md`.
- `winget/`: winget manifests for the per-user Inno setup installer (x64 and arm64), matching the package published in microsoft/winget-pkgs.
- `scoop/`: Scoop manifest (portable zip).

All four are bumped to each release by the release workflow (`scripts/bump-packaging.py`, job `packaging`) and checked by `.github/workflows/packaging.yml`. Nothing is published automatically.

## Nix / NixOS

The flake at the repository root (`flake.nix`, `flake.lock`) builds Vivi and a
dev shell. It is not under `packaging/` and is not bumped by
`scripts/bump-packaging.py` (the package version is read from `Cargo.toml`).

```sh
nix run github:Loafer19/vivi
nix build      # from a checkout
nix develop
```

`yt-dlp` and `ffmpeg` are optional and are not wrapped into the package. A
system `ffmpeg` on PATH is used for library thumbnails and album covers; the
YouTube plugin can install a managed yt-dlp and, on demand, a small ffmpeg for
download merge/convert. The Chapter Thumbnails plugin also uses ffmpeg for
scene detection. Playback of local files needs neither.

