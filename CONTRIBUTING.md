# Contributing to Vivi

Thanks for helping with Vivi. Issues, code, documentation and translations are all welcome. By participating, you agree to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

## Report a bug or request a feature

- Search [existing issues](https://github.com/Loafer19/vivi/issues) first.
- Use the [Bug report form](https://github.com/Loafer19/vivi/issues/new?template=bug.yml) for player bugs. Include your Vivi version (`vivi --version`), system details and steps to reproduce. Redact personal data from logs.
- Use the [Feature request form](https://github.com/Loafer19/vivi/issues/new?template=feature.yml) for new ideas. For a larger change, open an issue before starting work.
- Report security vulnerabilities privately, as described in [SECURITY.md](SECURITY.md).

## Plugins

Ideas for new plugins, and bugs or feature requests for downloadable marketplace plugins, go to [Loafer19/vivi-plugins](https://github.com/Loafer19/vivi-plugins):

- [Propose a plugin](https://github.com/Loafer19/vivi-plugins/issues/new?template=plugin-idea.yml)
- [Report a plugin bug or request a plugin feature](https://github.com/Loafer19/vivi-plugins/issues/new/choose)

Built-in extensions (such as Lyrics, Subtitle Search and Auto-tagger) and the plugin host belong in this repository. To write your own plugin, see the [plugin developer guide](https://plugins.viviplayer.app/dev/).

## Build

Install stable Rust with [rustup](https://rustup.rs/), then install the system dependencies. libmpv is required to build and run Vivi.

- **Debian/Ubuntu** (as used in CI): `sudo apt install libmpv-dev libxkbcommon-dev libfontconfig1-dev libgtk-3-dev`
- **Arch Linux**: `sudo pacman -S --needed mpv rust base-devel libxkbcommon wayland mesa xdg-desktop-portal`
- **macOS**: `brew install mpv`, and set `LIBRARY_PATH` to Homebrew's lib directory (for Apple Silicon, `/opt/homebrew/lib`).
- **Windows**: run `packaging\windows\fetch-libmpv.ps1 -Arch x64 -AddToPath` in PowerShell (or `-Arch arm64`).
- **Nix**: `nix develop`

Then build and run:

```sh
git clone https://github.com/Loafer19/vivi && cd vivi
cargo build
cargo run --bin vivi
```

For a release build, use `cargo build --release`. `ffmpeg` and `yt-dlp` are optional. See [docs/install.md](docs/install.md#build-from-source-arch--omarchy) for debugging variables and [docs/dev/architecture.md](docs/dev/architecture.md) for an overview of the code.

## Test and lint

Run these before opening a pull request:

```sh
cargo fmt
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
cargo run --bin vivi-i18n -- check
```

If a test build uses too much memory, limit parallel jobs with `cargo test -j 1`. [CI](.github/workflows/ci.yml) runs formatting, Clippy and tests on Linux, and tests on Windows and macOS.

## Translations

English is the source language. Translations are gettext `.po` catalogs in `locales/<lang>/LC_MESSAGES/vivi.po`, currently for Brazilian Portuguese (`pt_BR`), Russian (`ru`), Turkish (`tr`), Ukrainian (`uk`), Vietnamese (`vi`) and Simplified Chinese (`zh_CN`).

- Translate from the English `msgid`, and keep placeholders such as `{}` and `{n}` unchanged.
- When you add, change or remove UI strings in `src/` or `ui/`, run `cargo run --bin vivi-i18n -- update` to synchronize all catalogs, then fill in the new translations.
- Never commit `locales/vivi.pot`. It is generated on demand by `cargo run --bin vivi-i18n -- extract` and is git-ignored.
- Do not add `#: file:line` comments to `.po` files.
- Every catalog must be 100% translated. `vivi-i18n check` reports the coverage and fails on missing or stale entries and mismatched placeholders. Empty and fuzzy entries count as untranslated. To enforce full coverage, pass `--require <lang>:100` for each language:

```sh
cargo run --bin vivi-i18n -- check --require pt_BR:100 --require ru:100 --require tr:100 --require uk:100 --require vi:100 --require zh_CN:100
```

To add a language, create `locales/<lang>/LC_MESSAGES/vivi.po` from the generated template, set the `Language`, `Plural-Forms` and `X-Vivi-Autonym` headers (the language's own name). The build discovers catalogs automatically. Update the language tests in `src/settings/rows.rs` and `src/settings/schema.rs` to include the new language.

## Pull requests

- Keep each pull request small and focused on one change, and target `master`. Link the related issue.
- Add an entry under **[Unreleased]** in [CHANGELOG.md](CHANGELOG.md) for user-visible changes, and update any affected documentation.
- For UI changes, attach screenshots directly to the pull request. See the [conventions](docs/dev/architecture.md#conventions): for example, no color, radius or font size literals outside `ui/core/theme.slint`.
- If you change Rust dependencies, update `packaging/flatpak/cargo-sources.json` to match `Cargo.lock`: `python3 flatpak-cargo-generator.py Cargo.lock -o packaging/flatpak/cargo-sources.json`.
- All CI checks must pass before merging.

By contributing, you agree that your contributions are licensed under the [MIT License](LICENSE).
