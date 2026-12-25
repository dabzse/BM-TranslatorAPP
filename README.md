# BM::TranslatorAPP — Translation Editor

[English](README.md) • [Magyar](README_hu.md)

BM::TranslatorApp is a lightweight, cross-platform translation editor built with **Tauri v2**, **Rust**, and **Vanilla HTML/CSS/JavaScript**. It is designed for software developers, technical writers, and localizers who need a fast, distraction-free environment to translate software keys, documentation, and gettext catalogs.

---

## Features

- **11 Supported File Formats**:
  - **GNU gettext PO / POT / MO** (`.po`, `.pot`, `.mo`) — Standard gettext message catalogs with context (`msgctxt`), plural forms (`msgid_plural` / `msgstr[0..N]`), flags (`fuzzy`), auto-populated headers, native `.po ↔ .mo` compilation/decompilation, and POT template merging
  - **JSON** (`.json`) — Hierarchical or flat key-value pairs (i18next, Chrome extensions, web apps)
  - **INI Config** (`.ini`) — Section-based configuration and localization files
  - **Markdown** (`.md`, `.markdown`) — Section and block-level translation preserving structure
  - **reStructuredText** (`.rst`) — Paragraphs, headings, and directive blocks
  - **AsciiDoc** (`.adoc`, `.asc`, `.asciidoc`) — Headings, lists, and prose translation
  - **Windows RC** (`.rc`) — Win32 resource scripts and string tables
  - **.NET RESX** (`.resx`) — XML-based .NET localization resources
  - **Java Properties** (`.properties`) — Key-value properties files
  - **Qt Linguist** (`.ts`) — Bilingual Qt XML translation files with contexts, locations, comments, plurals (`numerusform`), and `unfinished` status handling
  - **XML** (`.xml`) — Android `strings.xml` (`<string>`, `<plurals>`, `<string-array>`, `translatable="false"`) and generic XML with CDATA and round-trip preservation
- **Crowdin & Weblate Integration**:
  - Dedicated multi-project **Crowdin** (API v2) and **Weblate** (REST API) tabs with `+` expandable slots and connection testing
  - Remote file/language listing, **Pull** (download & open), and **Push** (upload current file)
- **Spellchecking & AI/Model Settings**:
  - Offline **Hunspell** / **GNU Aspell** or **LanguageTool** API support with a personal user dictionary
  - **AI Provider** (DeepL, Google, OpenAI, Anthropic, Mistral, DeepSeek, Perplexity + 3 custom slots) and **Offline Model** (5 slots, e.g. Ollama, LM Studio) with per-entry enable toggles
- **Portable & Standard Modes (`settings.json`)**:
  - Switchable portable storage (next to executable) or standard system integration (`~/.config` + `.desktop` entry)
  - Persists theme (Dark, Light, Midnight, Sepia), font size, font family, window bounds, and individually removable recent files
- **Three Layout Modes**:
  - **Side-by-Side Editor** (`Alt+1`) — Split-pane interface with entry list, source text, and target editor
  - **Catalog View** (`Alt+2`) — Full-width table grid with inline spreadsheet-style editing
  - **Tab View** (`Alt+3`) — Focused card view with stepper navigation
- **Translation Workflow, QA & Poedit-Grade Tools**:
  - **Plural Forms Editor**: Displays `msgid_plural` and dedicated plural tabs (`[0] Singular`, `[1] Plural`, etc.) driven by the catalog's `Plural-Forms` header
  - **Update from POT (`File → Update from POT…`)**: Merges updated `.pot` templates into an open `.po` catalog while preserving existing translations and keeping removed translated strings as obsolete entries
  - **Live Quality Checks (QA)**: Real-time validation for missing placeholders (`%s`, `%d`, `%1$s`, `{0}`, `{name}`, `{{var}}`), HTML/XML tags, and leading/trailing newline (`\n`) mismatches in the Knowledge sidebar
  - **Comments, Context & Source Locations**: Displays translator/extracted comments, contexts (`msgctxt`, Qt `<context>`, INI sections), and source file/line references directly below the source text, in the Knowledge sidebar, and with `💬` indicators in the entry list
  - **External Hungarian CSV/TSV Dictionary (`dictionaries/`)**: Automatically activates for Hungarian target files (`hu*`) with a collapsible bottom drawer, automatic source-text term extraction (stripping mnemonic `&` accelerators), live search, one-click translation insertion, and manual/automatic remote updates
  - **Translation Assistance & Local PO/MO Translation Memory (*Settings → Translation Assistance*)**: Opt-in local Translation Memory indexing `.mo` and `.po` files for the active target language from installed Linux applications (`/usr/share/locale/...`) and/or a user-selected folder (e.g. `WORK_DIR/translations`), surfacing exact and fuzzy matches with source origin labels in the Knowledge sidebar
  - **Find & Replace in Translations (`Ctrl+H`)**: Replace text in the active entry or across all target strings (with case-sensitivity toggle)
  - Filter by **Untranslated**, **Translated**, **Fuzzy**, and **Reviewed**
  - Instant full-text search across keys, source strings, and translations (`Ctrl+F`)
  - Real-time progress bar and translation statistics
  - Resizable panels with draggable splitters
- **Interface Localization (i18n)**:
  - English (EN) and Hungarian (Magyar / HU) built-in
  - Switchable on the fly from the toolbar, persisted to local storage
  - External custom UI translations supported via the app-adjacent `locales/` folder (use **Settings → General → 📁 locales** to export an up-to-date `en.template.json` template)
- **Cross-Platform Desktop Native**:
  - Tiny binary size and minimal RAM footprint powered by Tauri v2 and system WebViews
  - Drag-and-drop file loading
  - Native file dialogs for Open, Save, and Save As

---

## Standalone Gettext (`.po`, `.mo`, `.pot`) Without Poedit or External Tools

BM::TranslatorApp ships with a **built-in, pure-Rust binary gettext compiler and decompiler** (`MoCompiler`), meaning **neither Poedit nor external GNU `gettext` CLI utilities** (`msgfmt`, `msgunfmt`, `msginit`, `msgmerge`) need to be installed:

1. **`.po → .mo` (Binary Compilation)**:
   - Saving a `.po` file (`Ctrl+S`) automatically compiles the companion `.mo` binary next to it (configurable under *Settings → General*), or you can compile on demand via **File → Compile to .mo…**.
   - Preserves header metadata, message contexts (`msgctxt`), and plural forms (`msgid_plural` / `msgstr[0..N]`).
2. **`.mo → .po` (Binary Decompilation)**:
   - Open any standard little-endian or big-endian `.mo` binary directly (`Ctrl+O` or drag & drop).
   - BM::TranslatorApp decompiles the binary catalog in memory (recovering headers, `msgctxt`, singular, and plural strings) and automatically targets a `.po` output path so you can edit and save it back as a standard `.po` file.
3. **`.pot → .po` (Template Initialization & Merging)**:
   - **Create `.po` from `.pot`**: Opening a `.pot` template keeps the source template read-only/protected, automatically derives the target `<lang>.po` file (e.g. `hu.po`, renameable from the toolbar), and populates standard PO headers (`Last-Translator`, `Language-Team`, `Language`, `PO-Revision-Date`, `X-Generator`) upon save.
   - **Update existing `.po` from `.pot`**: Use **File → Update from POT…** to merge new or changed template keys into an existing translation without `msgmerge`.

---

## Prerequisites

Before running or building BM::TranslatorAPP, ensure you have the following installed:

1. **Rust Toolchain** (1.78+):

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Node.js & pnpm**:
   - Node.js 18+ (tested on Node 20 / 22 / 24)
   - `pnpm` (`npm install -g pnpm`)

3. **Linux System Dependencies**

3.1. Fedora

```bash
sudo dnf update
sudo dnf install -y \
    pkg-config \
    gtk3-devel \
    webkit2gtk4-devel \
    libsoup3-devel
```

3.2. Debian / Linuxmint / Ubuntu

```bash
sudo apt update
sudo apt install -y \
    build-essential \
    pkg-config \
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libsoup-3.0-dev \
    libjavascriptcoregtk-4.1-dev
```

3.3. Arch Linux

```bash
sudo pacman -Syu --needed \
    base-devel \
    curl \
    wget \
    file \
    openssl \
    appmenu-gtk-module \
    libappindicator-gtk3 \
    librsvg \
    webkit2gtk-4.1
```

*(On macOS or Windows, standard Xcode Command Line Tools or Visual Studio C++ Build Tools and WebView2 are used automatically).*

> **Note (Linux / Wayland):** Under Wayland, the compositor intentionally hides global screen coordinates from applications. As a result, `x0` and `y0` in Settings always report `0`, and `x1` / `y1` effectively represent the window width and height (X11 and Windows support full screen-position coordinates).

---

## How to run

### Development mode

Run the desktop application with live reload:

```bash
pnpm dev
```

*(Alternatively: `pnpm tauri dev` or `cargo tauri dev`)*

Tauri's built-in static dev server will serve the frontend from `src/` and launch the native desktop window.

### Production build

To compile a production binary, installer, or archive (e.g., `.rpm`, `.deb`, `.tar.xz`, `AppImage`, `.exe`, `.msi`, or `.dmg` depending on platform):

```bash
pnpm build
```

The output artifacts will be placed in `src-tauri/target/release/bundle/`.

---

## Keyboard shortcuts

| Shortcut           | Action                                            |
| :----------------- | :------------------------------------------------ |
| `Ctrl + O`         | Open translation file                             |
| `Ctrl + S`         | Save current file                                 |
| `Ctrl + Shift + S` | Save As…                                          |
| `Ctrl + F`         | Focus search bar                                  |
| `Ctrl + H`         | Find & Replace in target translations             |
| `Escape`           | Clear search / close modal / blur input           |
| `Ctrl + Enter`     | Mark entry as **Reviewed** and jump to next entry |
| `Ctrl + M`         | Toggle **Fuzzy** status on current entry          |
| `Alt + Down`       | Navigate to next entry                            |
| `Alt + Up`         | Navigate to previous entry                        |
| `Alt + C`          | Copy source text to translation input             |
| `Alt + 1`          | Switch to **Side-by-Side** layout                 |
| `Alt + 2`          | Switch to **Catalog Grid** layout                 |
| `Alt + 3`          | Switch to **Tabbed** layout                       |

---

## Project structure

```text
BM-TranslatorAPP/
├── package.json               # Project manifest & npm scripts (pnpm)
├── README.md                  # Project documentation
├── app-icon.png               # High-res base icon
├── dictionaries/              # Optional external CSV/TSV dictionaries (not bundled; place files here)
├── src/                       # Frontend application
│   ├── index.html             # Application shell & layout markup
│   ├── components/
│   │   └── app.js             # Main controller (Tauri IPC bridge, state, UI rendering)
│   ├── utils/
│   │   ├── i18n.js            # Internationalization engine (EN / HU)
│   │   └── glossary.js        # Built-in glossary & translation memory suggestions
│   ├── locales/
│   │   ├── en.json            # English translations
│   │   └── hu.json            # Hungarian translations
│   ├── styles/
│   │   ├── main.css           # Design system, layout, dark theme & animations
│   │   └── fonts.css          # Local typography configurations
│   └── fonts/                 # Bundled offline fonts (Inter & JetBrains Mono)
└── src-tauri/                 # Rust backend (Tauri v2)
    ├── Cargo.toml             # Rust dependencies
    ├── tauri.conf.json        # Tauri configuration & window specs
    ├── capabilities/
    │   └── default.json       # Tauri v2 security capabilities & permissions
    ├── icons/                 # Platform icons generated by Tauri CLI
    └── src/
        ├── lib.rs             # Tauri command handlers, settings & state management
        ├── main.rs            # Desktop entrypoint
        ├── hu_dictionary.rs   # External Hungarian CSV/TSV dictionary loader & updater
        ├── local_tm.rs        # Local PO/MO translation memory indexer & query engine
        ├── integrations.rs    # Crowdin API v2 & Weblate REST API integration
        ├── spellcheck.rs      # Spellchecking support (Hunspell, Aspell, LanguageTool)
        ├── models/            # Core data structures (TranslationFile, AppSettings, etc.)
        └── parsers/           # File format parsers (PO/MO, JSON, INI, MD, RST, ASC, RC, RESX, Properties, TS, XML)
```

---

## License

**AGPLv3+** (`AGPL-3.0-or-later`, see [Cargo.toml](src-tauri/Cargo.toml) and [package.json](package.json)).
