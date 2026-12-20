#!/usr/bin/env bash
# Assemble the AppImage from target/release/vivi and the slim libmpv built by
# build-libmpv.sh. Usage: build-appimage.sh <output.AppImage>
# Env: DEPS (prefix of build-libmpv.sh, default $PWD/deps), TOOLS (download dir).
set -euo pipefail

OUT=${1:?usage: build-appimage.sh <output.AppImage>}
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
DEPS=${DEPS:-$PWD/deps}
TOOLS=${TOOLS:-$PWD/.appimage-tools}
APPDIR=${APPDIR:-$PWD/AppDir}
export APPIMAGE_EXTRACT_AND_RUN=1

# Host architecture: x86_64 or aarch64 (the image is built for the machine it runs on).
M=$(uname -m)
case $M in
  x86_64) LDTAG=x86-64 ;;
  aarch64) LDTAG=AArch64 ;;
  *) echo "unsupported architecture $M" >&2; exit 1 ;;
esac
TOOLS=$TOOLS/$M
mkdir -p "$TOOLS"
fetch() { [ -x "$TOOLS/$1" ] || { curl -fsSLo "$TOOLS/$1" "$2"; chmod +x "$TOOLS/$1"; }; }
fetch linuxdeploy https://github.com/linuxdeploy/linuxdeploy/releases/download/continuous/linuxdeploy-$M.AppImage
fetch appimagetool https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$M.AppImage

rm -rf "$APPDIR"
# linuxdeploy resolves libraries (skipping the AppImage excludelist: glibc,
# GL/EGL, libX11/xcb core, fontconfig/freetype, ...) and strips everything.
# winit opens its X11 helpers with dlopen at run time, so linuxdeploy cannot see
# them: bundle the ones outside the excludelist explicitly (without
# libxkbcommon-x11 vivi panics on X11 hosts that lack it, as the catalog test did).
DLOPEN_LIBS=()
for lib in libxkbcommon-x11.so.0 libxkbcommon.so.0 libxcb-xkb.so.1 libXcursor.so.1 libXi.so.6 libXrandr.so.2; do
  path=$(/sbin/ldconfig -p | awk -v n="$lib" -v t="$LDTAG" '$1 == n && index($0, t) { print $NF; exit }')
  [ -n "$path" ] || { echo "$lib not found on the build host" >&2; exit 1; }
  DLOPEN_LIBS+=(--library "$path")
done
# Desktop id must match the AppStream component (io.github.loafer19.vivi).
# appimagetool looks for usr/share/metainfo/<desktop-id>.appdata.xml; the source
# packaging/vivi.desktop stays as-is for AUR and Nix, which install that name.
DESKTOP=$TOOLS/io.github.loafer19.vivi.desktop
cp "$ROOT/packaging/vivi.desktop" "$DESKTOP"
command -v desktop-file-validate >/dev/null && desktop-file-validate "$DESKTOP"
LD_LIBRARY_PATH="$DEPS/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}" \
  "$TOOLS/linuxdeploy" --appdir "$APPDIR" --executable "$ROOT/target/release/vivi" "${DLOPEN_LIBS[@]}" \
  --desktop-file "$DESKTOP" --icon-file "$ROOT/packaging/vivi.svg"

# A PNG icon in the AppDir root and as .DirIcon (the AppImage catalog and file
# managers need it; appimagetool does not accept the SVG for .DirIcon).
install -Dm644 "$ROOT/packaging/vivi.png" "$APPDIR/usr/share/icons/hicolor/256x256/apps/vivi.png"
rm -f "$APPDIR/vivi.svg" "$APPDIR/vivi.png" "$APPDIR/.DirIcon"
ln -s usr/share/icons/hicolor/256x256/apps/vivi.png "$APPDIR/vivi.png"
ln -s vivi.png "$APPDIR/.DirIcon"
[ -s "$APPDIR/.DirIcon" ] || { echo ".DirIcon missing in $APPDIR" >&2; exit 1; }

# AppStream metadata for software centres and the AppImage catalog: the Flatpak
# metainfo, launched through io.github.loafer19.vivi.desktop (same id as Flatpak).
install -d "$APPDIR/usr/share/metainfo"
# The catalog validates with Ubuntu 22.04's appstream 0.15, which predates
# <developer> and vcs-browser/contribute urls, so <developer> becomes the older form and the rest is dropped
# here, like <branding> (scheme_preference), which only Flathub uses.
# Keep the upstream launchable (io.github.loafer19.vivi.desktop) so it matches
# the desktop file and appimagetool finds this metainfo.
sed -e '/<url type="vcs-browser">/d' -e '/<url type="contribute">/d' \
  -e '/<branding>/,/<\/branding>/d' \
  -e '/<developer id=/,/<\/developer>/c\  <developer_name>Loafer19</developer_name>' \
  "$ROOT/packaging/flatpak/io.github.loafer19.vivi.metainfo.xml" \
  > "$APPDIR/usr/share/metainfo/io.github.loafer19.vivi.appdata.xml"
grep -q '<launchable type="desktop-id">io.github.loafer19.vivi.desktop</launchable>' \
  "$APPDIR/usr/share/metainfo/io.github.loafer19.vivi.appdata.xml"
test -f "$APPDIR/usr/share/applications/io.github.loafer19.vivi.desktop"

# Host-provided stacks that every desktop ships and that must match the user's
# session/drivers (per the AppImage excludelist spirit): Wayland, D-Bus,
# systemd/udev, PulseAudio/ALSA client libraries, libdrm, OpenCL ICD loader.
# libva/libvdpau/libvulkan loaders stay bundled: they are small and minimal
# systems may lack them, while the actual drivers still come from the host.
for lib in libOpenCL.so.1 libwayland-client.so.0 libwayland-cursor.so.0 \
           libwayland-egl.so.1 libdbus-1.so.3 libsystemd.so.0 libudev.so.1 \
           libpulse.so.0 libpulse-simple.so.0 libasound.so.2 libdrm.so.2; do
  rm -f "$APPDIR/usr/lib/$lib"
done
# libpulse's private dependencies are not needed once it comes from the host.
rm -f "$APPDIR"/usr/lib/libpulsecommon-*.so
for lib in libsndfile.so.1 libFLAC.so.* libmp3lame.so.0 libmpg123.so.0 libasyncns.so.0; do
  rm -f "$APPDIR"/usr/lib/$lib
done
# UI font (Inter), found through SLINT_FONT_PATH = <prefix>/share/vivi/fonts (set by vivi).
INTER_SHA=9883fdd4a49d4fb66bd8177ba6625ef9a64aa45899767dde3d36aa425756b11e
[ -f "$TOOLS/Inter-4.1.zip" ] || curl -fsSLo "$TOOLS/Inter-4.1.zip" https://github.com/rsms/inter/releases/download/v4.1/Inter-4.1.zip
echo "$INTER_SHA  $TOOLS/Inter-4.1.zip" | sha256sum -c -
mkdir -p "$APPDIR/usr/share/vivi/fonts" "$APPDIR/usr/share/licenses/vivi"
unzip -o -j -q "$TOOLS/Inter-4.1.zip" InterVariable.ttf -d "$APPDIR/usr/share/vivi/fonts"
unzip -o -j -q "$TOOLS/Inter-4.1.zip" LICENSE.txt -d "$TOOLS/inter-license"
cp "$TOOLS/inter-license/LICENSE.txt" "$APPDIR/usr/share/licenses/vivi/Inter-LICENSE.txt"

# Belt and braces: strip anything linuxdeploy left with symbols.
find "$APPDIR/usr" -type f \( -name '*.so*' -o -path '*/bin/*' \) -exec strip --strip-unneeded {} + 2>/dev/null || true

# The binary and every bundled library must still resolve (host provides the rest).
for f in "$APPDIR"/usr/bin/vivi "$APPDIR"/usr/lib/*.so*; do
  if LD_LIBRARY_PATH="$APPDIR/usr/lib" ldd "$f" | grep "not found"; then
    echo "unresolved libraries in $f" >&2; exit 1
  fi
done

du -sh "$APPDIR"
# UPDATE_INFO (e.g. gh-releases-zsync|owner|repo|latest|vivi-*-linux-x64.AppImage.zsync) embeds
# update information and makes appimagetool write <output>.zsync next to the image.
UPDATE_ARGS=()
[ -n "${UPDATE_INFO:-}" ] && UPDATE_ARGS=(-u "$UPDATE_INFO")
OUT_ABS=$(cd "$(dirname "$OUT")" && pwd)/$(basename "$OUT")
ARCH=$M "$TOOLS/appimagetool" --comp zstd --mksquashfs-opt -Xcompression-level --mksquashfs-opt 19 \
  --mksquashfs-opt -b --mksquashfs-opt 1M "${UPDATE_ARGS[@]}" "$APPDIR" "$OUT_ABS"
# appimagetool writes the .zsync into the current directory.
Z=$(basename "$OUT").zsync
if [ -n "${UPDATE_INFO:-}" ] && [ -f "$Z" ] && [ ! "$Z" -ef "$OUT_ABS.zsync" ]; then mv "$Z" "$OUT_ABS.zsync"; fi
ls -la "$OUT_ABS"*
