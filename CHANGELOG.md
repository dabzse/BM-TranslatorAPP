# Changelog

All notable changes to **BM::TranslatorApp** will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.0.2] - 2026-12-25

### Added

- **Qt Linguist (`.ts`) format support**: Bilingual parser/serializer supporting `<context>`, `<location>`, `<comment>`, `<extracomment>`, `<translatorcomment>`, plurals (`<numerusform>`), and `unfinished` status handling.
- **XML (`.xml`) format support**: Supports Android `strings.xml` (`<string>`, `<plurals>`, `<string-array>`, `translatable="false"`) and generic XML files with CDATA and round-trip preservation.
- **Comments, context, and source locations in UI**: Displays entry metadata below the source text in side-by-side and tabbed views, in a dedicated Knowledge sidebar card, and with `💬` badges in the entry list.
- **External Hungarian CSV/TSV dictionary (`dictionaries/`)**: Collapsible bottom drawer activated for Hungarian target files (`hu*`), featuring automatic source-text term matching (stripping mnemonic `&` accelerators), live search across all columns, one-click translation insertion, and manual/automatic remote updates.
- **Local PO/MO Translation Memory & Translation Assistance tab**: New opt-in Settings tab indexing `.mo` and `.po` files for the active target language from installed Linux locale directories (`/usr/share/locale/...`) and/or a user-selected folder, merging exact and fuzzy matches with origin labels into the Knowledge sidebar.
- **App-adjacent `locales/` & template export**: Load external UI translation JSON files from the portable `locales/` directory and export/refresh `en.template.json` via **Settings → General → 📁 locales**.
- **Locale validation & parity tests**: Added JSON validation in `load_locale_json`, Rust unit tests (`test_locale_json_key_parity`, `test_validate_locale_json`), and CI key-parity checks.

### Changed

- Expanded `locale_display_name` mapping to 32 common languages with native names.
- Updated `README.md` and `README_hu.md` with new formats (11 total), comments/context display, external dictionary, Translation Assistance tab, external `locales/` support, and project structure.
- Tracked empty `dictionaries/` directory via `.gitkeep` (ignoring `openscope-dict-eng-hun.csv`) and included `dictionaries/`, `locales/en.template.json`, and `CHANGELOG.md` in Linux and Windows portable release archives.

### Fixed

- Synchronized `src/locales/en.json` and `src/locales/hu.json` to exact key parity (273 keys each).
- Deduplicated discovered custom locales in `get_available_locales` and ignored `*.template.json` files.
- Replaced production `unwrap()` calls in `ts_parser.rs` with safe pattern matching.
- Fixed `.editorconfig` brace glob syntax for TOML and YAML files.

## [0.0.1] - 2026-12-20

### Added

- Initial public release of **BM::TranslatorApp** (Tauri v2, Rust, Vanilla HTML/CSS/JavaScript).
- Built-in support for 9 translation formats (PO/POT/MO, JSON, INI, Markdown, RST, AsciiDoc, Windows RC, .NET RESX, Java Properties) with standalone Rust `.po ↔ .mo` compilation/decompilation and POT merging.
- Three layout modes (Side-by-Side, Catalog Grid, Tab View), live QA checks, plural forms editor, spellchecking (Hunspell/Aspell/LanguageTool), Crowdin/Weblate integration, and EN/HU interface localization.
- GitHub Actions CI and multi-platform release workflows (Linux, Windows, macOS).
