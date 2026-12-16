#!/usr/bin/env python3
"""Bump the distribution packaging to a release (run by the release workflow, job "packaging").

    scripts/bump-packaging.py <version> <dist-dir-with-SHA256SUMS> <commit>

Updates packaging/aur/*/PKGBUILD + .SRCINFO, packaging/arch/vivi-bin/PKGBUILD, packaging/flathub/ (git tag/commit,
cargo-sources.json, metainfo releases and screenshot URLs), packaging/winget/ (Inno setup, x64 and arm64) and
packaging/scoop/. The release itself is not touched; nothing is published.

Asset names (since v0.16.5): vivi-X.Y.Z-linux-x64.tar.gz (folder vivi-X.Y.Z-linux-x64 inside),
vivi-X.Y.Z-linux-arm64.tar.gz (folder vivi-X.Y.Z-linux-arm64), and
vivi-X.Y.Z-windows-x64-portable.zip (folder vivi-X.Y.Z-windows-x64-portable). Files still on
the old names (vivi-vX.Y.Z-linux-x86_64..., vivi-vX.Y.Z-windows-x86_64...) are renamed here
(x86_64 only; aarch64 already uses the arm64 name).
"""
import datetime, hashlib, os, pathlib, re, shutil, sys

ver, dist, commit = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
root = pathlib.Path(__file__).resolve().parent.parent
P = root / "packaging"
sums = {}
for line in (dist / "SHA256SUMS").read_text().splitlines():
    h, name = line.split(maxsplit=1)
    sums[name.lstrip("*")] = h
tar = sums[f"vivi-{ver}-linux-x64.tar.gz"]
tar_arm = sums.get(f"vivi-{ver}-linux-arm64.tar.gz")
win = sums[f"vivi-{ver}-windows-x64-portable.zip"]
meta_src = pathlib.Path(os.environ.get("META_SRC") or P / "flatpak/io.github.loafer19.vivi.metainfo.xml")
meta_sha = hashlib.sha256(meta_src.read_bytes()).hexdigest()


def rename_assets(s):
    """Old asset names -> new ones, and the version inside new names -> `ver`."""
    V = r"(\d+\.\d+\.\d+|\$\{pkgver\}|\$version)"
    s = re.sub(rf"vivi-v{V}-linux-(?:x86_64|\$\{{CARCH\}})", r"vivi-\1-linux-x64", s)
    s = re.sub(rf"vivi-v{V}-windows-x86_64", r"vivi-\1-windows-x64-portable", s)
    return re.sub(r"vivi-\d+\.\d+\.\d+-(linux-|windows-)", f"vivi-{ver}-\\1", s)


def sub(path, pairs):
    s = path.read_text()
    for pat, rep in pairs:
        s, n = re.subn(pat, rep, s, flags=re.M)
        if not n:
            sys.exit(f"{path}: no match for {pat}")
    path.write_text(s)


old = re.search(r"^pkgver=(.*)$", (P / "aur/vivi-bin/PKGBUILD").read_text(), re.M).group(1)
for f in ("PKGBUILD", ".SRCINFO"):
    p = P / "aur/vivi-bin" / f
    s = p.read_text().replace(f"v{old}", f"v{ver}").replace(f"vivi-v{old}-", f"vivi-v{ver}-")
    p.write_text(rename_assets(s))

def put_sha(s, name, digest):
    """Replace a sha256sums or sha256sums_<arch> value in a PKGBUILD or .SRCINFO."""
    s, n = re.subn(rf"^{name}=\('([0-9a-f]+)'\)", f"{name}=('{digest}')", s, flags=re.M)
    s, m = re.subn(rf"^\t{name} = [0-9a-f]+", f"\t{name} = {digest}", s, flags=re.M)
    if n + m == 0:
        sys.exit(f"no {name} checksum to replace")
    return s

for f in ("PKGBUILD", ".SRCINFO"):
    p = P / "aur/vivi-bin" / f
    s = put_sha(p.read_text(), "sha256sums", meta_sha)
    s = put_sha(s, "sha256sums_x86_64", tar)
    if tar_arm:
        s = put_sha(s, "sha256sums_aarch64", tar_arm)
    elif f == "PKGBUILD":
        print("warning: no arm64 tarball in SHA256SUMS; sha256sums_aarch64 left unchanged", file=sys.stderr)
    p.write_text(s)
sub(P / "aur/vivi-bin/PKGBUILD", [(r"^pkgver=.*", f"pkgver={ver}"), (r"^pkgrel=.*", "pkgrel=1")])
sub(P / "aur/vivi-bin/.SRCINFO", [(r"^\tpkgver = .*", f"\tpkgver = {ver}"), (r"^\tpkgrel = .*", "\tpkgrel = 1")])
ab = P / "arch/vivi-bin/PKGBUILD"
ab.write_text(rename_assets(ab.read_text()))
sub(ab, [(r"^pkgver=.*", f"pkgver={ver}"), (r"^pkgrel=.*", "pkgrel=1")])
gitver = f"{ver}.r0.g{commit[:7]}"
sub(P / "aur/vivi-git/PKGBUILD", [(r"^pkgver=.*", f"pkgver={gitver}")])
sub(P / "aur/vivi-git/.SRCINFO", [(r"^\tpkgver = .*", f"\tpkgver = {gitver}")])

fh = P / "flathub"
sub(fh / "io.github.loafer19.vivi.yml", [
    (r"(url: https://github.com/Loafer19/vivi.git\n\s+tag: )v[^\n]+(\n\s+commit: )[0-9a-f]+", f"\\g<1>v{ver}\\g<2>{commit}")])
shutil.copy(os.environ.get("CARGO_SOURCES") or P / "flatpak/cargo-sources.json", fh / "cargo-sources.json")
fm = fh / "io.github.loafer19.vivi.metainfo.xml"
s = fm.read_text()
s = re.sub(r"(raw\.githubusercontent\.com/Loafer19/vivi/)[^/]+/", f"\\g<1>v{ver}/", s)
if f'<release version="{ver}"' not in s:
    m = re.search(rf'<release version="{re.escape(ver)}"[^>]*?(/>|>.*?</release>)', meta_src.read_text(), re.S)
    rel = m.group(0) if m else f'<release version="{ver}"/>'
    s = s.replace("<releases>\n", f"<releases>\n    {rel}\n", 1)
fm.write_text(s)

def release_date():
    """Release date (YYYY-MM-DD, UTC) of v<ver>: VIVI_RELEASE_DATE, else the GitHub release's
    published_at, else today."""
    if os.environ.get("VIVI_RELEASE_DATE"):
        return os.environ["VIVI_RELEASE_DATE"]
    import json, urllib.request
    req = urllib.request.Request(f"https://api.github.com/repos/Loafer19/vivi/releases/tags/v{ver}",
                                 headers={"Accept": "application/vnd.github+json"})
    token = os.environ.get("GITHUB_TOKEN") or os.environ.get("GH_TOKEN")
    if token:
        req.add_header("Authorization", f"Bearer {token}")
    try:
        with urllib.request.urlopen(req, timeout=20) as r:
            published = json.load(r).get("published_at") or ""
        if re.fullmatch(r"\d{4}-\d{2}-\d{2}.*", published):
            return published[:10]
    except OSError as e:
        print(f"warning: release date of v{ver} not readable ({e}); using today", file=sys.stderr)
    return str(datetime.date.today())


# winget: the per-user Inno setup for x64 and arm64, as published in microsoft/winget-pkgs.
w = P / "winget"
setup = {a: sums.get(f"vivi-{ver}-windows-{a}-setup.exe") for a in ("x64", "arm64")}
missing = [a for a, h in setup.items() if not h]
if missing:
    sys.exit(f"SHA256SUMS has no Windows setup for {missing}")
date = release_date()


def winget_installer_sha(s):
    """Set each InstallerSha256 to the setup of the Architecture listed above it."""
    out, arch = [], None
    for line in s.splitlines(keepends=True):
        m = re.match(r"\s*- Architecture: (\S+)", line)
        if m:
            arch = m.group(1)
        if re.match(r"\s*InstallerSha256:", line):
            if arch not in setup:
                sys.exit(f"winget installer: unexpected architecture {arch!r}")
            line = re.sub(r"InstallerSha256: .*", f"InstallerSha256: {setup[arch].upper()}", line)
        out.append(line)
    return "".join(out)


for f in w.glob("*.yaml"):
    s = re.sub(r"^PackageVersion: .*", f"PackageVersion: {ver}", f.read_text(), flags=re.M)
    s = rename_assets(re.sub(r"v\d+\.\d+\.\d+", f"v{ver}", s))
    s = re.sub(r"^ReleaseDate: .*", f"ReleaseDate: {date}", s, flags=re.M)
    s = winget_installer_sha(s)
    f.write_text(s)
sc = P / "scoop/vivi.json"
s = sc.read_text()
s = re.sub(r'"version": "[^"]+"', f'"version": "{ver}"', s, count=1)
s = re.sub(r'"hash": "[0-9a-f]+"', f'"hash": "{win}"', s, count=1)
s = rename_assets(re.sub(r"v\d+\.\d+\.\d+", f"v{ver}", s))
sc.write_text(s)
print(f"packaging bumped to {ver} ({commit[:7]})")
