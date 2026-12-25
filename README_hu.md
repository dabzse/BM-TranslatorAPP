# BM::TranslatorAPP — Fordításszerkesztő

[English](README.md) • [Magyar](README_hu.md)

A BM::TranslatorAPP egy pehelysúlyú, platformfüggetlen asztali fordításszerkesztő alkalmazás, amely **Tauri v2**, **Rust** és **natív webes technológiák** (HTML5, CSS3, JavaScript ES modulok) alapjaira épül. Kifejezetten szoftverfejlesztők, technikai írók és lokalizációs szakemberek számára készült, akik gyors, zavaró tényezőktől mentes felületet keresnek szoftveres kulcsok, dokumentációk és gettext katalógusok fordításához.

---

## Főbb funkciók

- **11 fájlformátum támogatása**:
  - **GNU gettext PO / POT / MO** (`.po`, `.pot`, `.mo`) — Szabványos gettext üzenetkatalógusok kontextus (`msgctxt`), többes számú alakok (`msgid_plural` / `msgstr[0..N]`), állapotjelzők (`fuzzy`), automatikus fejléc-kitöltés, valamint natív `.po ↔ .mo` fordítás/visszafejtés és POT sablon-összefésülés támogatásával
  - **JSON** (`.json`) — Hierarchikus és lapos kulcs-érték párok (i18next, Chrome kiegészítők, webes alkalmazások)
  - **INI Config** (`.ini`) — Szekció-alapú konfigurációs és lokalizációs fájlok
  - **Markdown** (`.md`, `.markdown`) — Szakaszonkénti és bekezdésszintű fordítás a dokumentumstruktúra megtartásával
  - **reStructuredText** (`.rst`) — Bekezdések, címsorok és direktíva-blokkok fordítása
  - **AsciiDoc** (`.adoc`, `.asc`, `.asciidoc`) — Címsorok, listaelemek és folyószövegek feldolgozása
  - **Windows RC** (`.rc`) — Win32 erőforrás-szkriptek és string táblák
  - **.NET RESX** (`.resx`) — XML-alapú .NET lokalizációs erőforrások
  - **Java Properties** (`.properties`) — Kulcs-érték tulajdonságfájlok
  - **Qt Linguist** (`.ts`) — Kétnyelvű Qt XML fordítási fájlok kontextussal, helyhivatkozásokkal, kommentekkel, többes számú alakokkal (`numerusform`) és `unfinished` állapotkezeléssel
  - **XML** (`.xml`) — Android `strings.xml` (`<string>`, `<plurals>`, `<string-array>`, `translatable="false"`) és általános XML-fájlok CDATA- és szerkezetmegőrzéssel
- **Crowdin és Weblate integráció**:
  - Külön többprojektes **Crowdin** (API v2) és **Weblate** (REST API) fülek, `+` gombbal bővíthető listával és kapcsolat-teszteléssel
  - Távoli fájlok/nyelvek listázása, letöltése és megnyitása (**Pull**), illetve feltöltése (**Push**)
- **Helyesírás-ellenőrzés és AI/Modell beállítások**:
  - Offline **Hunspell** / **GNU Aspell** vagy **LanguageTool** API támogatás, egyéni felhasználói szótárral
  - **AI Provider** (DeepL, Google, OpenAI, Anthropic, Mistral, DeepSeek, Perplexity + 3 egyedi hely, pl.: LLaMa, Muse, OpenRouter, HuggingFace használatához) és **offline modell** (5 hely, pl. llama-cpp, Ollama, LM Studio) konfiguráció aktív kapcsolókkal
- **Portable és hagyományos mód (`settings.json`)**:
  - Választható portable tárolás (az alkalmazás mellett) vagy hagyományos rendszerintegráció (`~/.config` + `.desktop` ikon)
  - Téma (sötét, világos, éjfél, szépia), betűméret, betűstílus, ablakméret és egyenként törölhető előzmények mentése
- **Három elrendezési mód**:
  - **Egymás melletti szerkesztő** (`Alt+1`) — Osztott paneles felület bejegyzéslistával, forrásszöveggel és célnyelvi szerkesztővel
  - **Katalógus nézet** (`Alt+2`) — Teljes szélességű táblázatos nézet táblázatkezelő-jellegű helyszíni (inline) szerkesztéssel
  - **Füles nézet** (`Alt+3`) — Fókuszált kártyanézet léptető navigációval
- **Fordítási munkafolyamat, QA és Poedit-szintű eszközök**:
  - **Többes számú alakok szerkesztője**: `msgid_plural` megjelenítése és külön fülek (`[0] Egyes szám`, `[1] Többes szám`, stb.) a `msgstr[0..N]` alakokhoz a `Plural-Forms` fejléc alapján
  - **Frissítés POT sablonból (`Fájl → Frissítés POT sablonból…`)**: Meglévő `.po` fordítások összefésülése új `.pot` sablonnal az elkészült fordítások megtartásával (a törölt, de már lefordított sorokat elavultként megőrzi)
  - **Élő minőségellenőrzés (QA)**: Valós idejű ellenőrzés hiányzó helyőrzőkre (`%s`, `%d`, `%1$s`, `{0}`, `{name}`, `{{var}}`), HTML/XML címkékre és kezdő/záró sortörés (`\n`) eltérésekre a Tudásbázis panelen
  - **Kommentek, kontextus és forráshelyek**: A fordítói és kinyert megjegyzések, kontextusok (`msgctxt`, Qt `<context>`, INI szekciók), valamint forrásfájl-/sorszámhivatkozások megjelenítése a forrásszöveg alatt, a Tudásbázis oldalsávban és `💬` jelölővel a bejegyzéslistában
  - **Külső magyar CSV/TSV szótár (`dictionaries/`)**: Magyar célnyelvű fájloknál (`hu*`) automatikusan aktiválódó, összecsukható alsó panel automatikus kifejezéskinyeréssel (gyorsbillentyűs `&` jelek figyelmen kívül hagyásával), élő keresővel, egykattintásos beszúrással és kézi/automatikus távoli frissítéssel
  - **Fordítási segédlet és helyi PO/MO fordítási memória (*Beállítások → Fordítási segédlet*)**: Külön engedélyezhető helyi fordítási memória, amely az aktív célnyelvhez indexeli a telepített Linux alkalmazások (`/usr/share/locale/...`) és/vagy egy megadott mappa (pl. `WORK_DIR/translations`) `.mo` és `.po` fájljait, pontos és hasonló találatokat kínálva a forrásfájl nevével a Tudásbázis oldalsávban
  - **Keresés és csere a fordításokban (`Ctrl+H`)**: Cserélés az aktuális bejegyzésben vagy az egész fájl összes célnyelvi szövegében (kis- és nagybetű-érzékenységgel)
  - Szűrés állapot szerint: **Lefordítatlan**, **Lefordított**, **Bizonytalan (Fuzzy)** és **Ellenőrzött**
  - Azonnali teljes szöveges keresés kulcsok, forrásszövegek és fordítások között (`Ctrl+F`)
  - Valós idejű állapotjelző sáv és fordítási statisztikák
  - Átméretezhető panelek húzható elválasztósávokkal
- **Többnyelvű felhasználói felület (i18n)**:
  - Beépített angol (EN) és magyar (HU) felület
  - Menet közben váltható az eszköztárról, automatikusan mentve a helyi tárhelybe (`localStorage`)
  - Külső felületi fordítások támogatása az alkalmazás melletti `locales/` mappából (a *Beállítások → Általános → 📁 locales* gomb létrehozza/frissíti az `en.template.json` sablont)
- **Natív asztali élmény**:
  - Minimális memóriahasználat és villámgyors indulás a Tauri v2-nek és a rendszer Webview-jának köszönhetően
  - Fájlok megnyitása egyszerű fogd-és-vidd (drag & drop) módszerrel
  - Natív rendszerablakok a megnyitáshoz, mentéshez és másként mentéshez

---

## Gettext (`.po`, `.mo`, `.pot`) működés Poedit és külső eszközök nélkül

A BM::TranslatorAPP **saját, tiszta Rust nyelven megírt bináris gettext fordítót és visszafejtőt** (`MoCompiler`) tartalmaz, így **nincs szükség** sem a Poeditre, sem külső GNU `gettext` parancssori programokra (`msgfmt`, `msgunfmt`, `msginit`, `msgmerge`):

1. **`.po → .mo` (Bináris fordítás)**:
   - Mentéskor (`Ctrl+S`) automatikusan elkészül a `.po` fájl mellett az azonos nevű bináris `.mo` katalógus (a *Beállítások → Általános* fülön ki/bekapcsolható), vagy bármikor kézileg is futtatható a **Fájl → MO fájl fordítása…** menüponttal.
   - Támogatja a fejléc-metaadatokat, a kontextust (`msgctxt`) és a többes számú alakokat (`msgid_plural` / `msgstr[0..N]`).
2. **`.mo → .po` (Bináris visszafejtés / dekompilálás)**:
   - Bármely szabványos (little-endian és big-endian) bináris `.mo` fájl közvetlenül megnyitható (`Ctrl+O` vagy behúzással).
   - Az alkalmazás memóriában visszafejti a teljes katalógust (fejlécet, kontextusokat, egyes és többes számú szövegeket), a kimeneti célfájlt pedig automatikusan `.po` kiterjesztésre állítja, így szerkesztés után azonnal szabványos `.po` forrásként menthető.
3. **`.pot → .po` (Sablonból új fordítás és meglévő frissítése)**:
   - **Új fordítás indítása `.pot` sablonból**: `.pot` fájl megnyitásakor az eredeti sablon védett marad, a BM::TranslatorAPP pedig automatikusan felajánlja a kiválasztott célnyelvű `.po` célfájlt (pl. `hu.po`, amely az eszköztáron át is nevezhető), és mentéskor kitölti a szabványos PO fejlécet (`Last-Translator`, `Language-Team`, `Language`, `PO-Revision-Date`, `X-Generator`).
   - **Meglévő `.po` frissítése új `.pot` sablonból**: A **Fájl → Frissítés POT sablonból…** menüponttal külső `msgmerge` nélkül összefésülhető az új sablon a megnyitott fordítással.

---

## Előfeltételek

A BM::TranslatorAPP futtatásához és fordításához a következő eszközökre van szükség:

1. **Rust eszközkészlet** (1.78 vagy újabb):

   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **Node.js és pnpm**:
   - Node.js 18+ (Node 20, 22 vagy 24 ajánlott)
   - `pnpm` csomagkezelő (`npm install -g pnpm`)

3. **Linux rendszerfüggőségek**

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

*(macOS vagy Windows rendszereken a szükséges Xcode Command Line Tools, illetve Visual Studio C++ Build Tools és WebView2 komponensek automatikusan használatba kerülnek).*

> **Megjegyzés (Linux / Wayland):** Wayland grafikus környezetben a kompozitor biztonsági okokból nem adja át az alkalmazásoknak a globális képernyő-pozíciót. Emiatt a Beállításokban az `x0` és `y0` értékek `0`-ként jelennek meg, és az `x1` / `y1` gyakorlatilag az ablak szélességét és magasságát jelenti (X11-en és Windowson a valós képernyő-koordináták is működnek).

---

## Futtatás és fejlesztés

### Fejlesztői mód

Az alkalmazás futtatása fejlesztői módban automatikus újratöltéssel:

```bash
pnpm dev
```

*(Alternatívaként használható: `pnpm tauri dev` vagy `cargo tauri dev`)*

A Tauri beépített statikus fejlesztői kiszolgálója automatikusan kiszolgálja az `src/` könyvtár fájljait, és elindítja a natív asztali ablakot.

### Végleges (Release) kiadás készítése

Telepíthető csomagok és hordozható archívumok (pl. `.rpm`, `.deb`, `.tar.xz`, `AppImage`, `.exe`, `.msi`, `.dmg` az aktuális rendszertől függően) fordítása:

```bash
pnpm build
```

Az elkészült futtatható állományok és csomagok a `src-tauri/target/release/bundle/` könyvtárban találhatók meg.

---

## Gyorsbillentyűk

| Gyorsbillentyű     | Művelet                                                          |
| :----------------- | :--------------------------------------------------------------- |
| `Ctrl + O`         | Fordítási fájl megnyitása                                        |
| `Ctrl + S`         | Jelenlegi fájl mentése                                           |
| `Ctrl + Shift + S` | Mentés másként…                                                  |
| `Ctrl + F`         | Ugrás a keresőmezőbe                                             |
| `Ctrl + H`         | Keresés és csere a fordításokban                                 |
| `Escape`           | Keresőmező törlése / ablak bezárása / fókusz elhagyása           |
| `Ctrl + Enter`     | Bejegyzés megjelölése **Ellenőrzöttként** és ugrás a következőre |
| `Ctrl + M`         | **Bizonytalan (Fuzzy)** állapot be/kikapcsolása                  |
| `Alt + Le`         | Ugrás a következő bejegyzésre                                    |
| `Alt + Fel`        | Ugrás az előző bejegyzésre                                       |
| `Alt + C`          | Forrásszöveg másolása a fordítás mezőbe                          |
| `Alt + 1`          | Váltás **Egymás melletti szerkesztő** nézetre                    |
| `Alt + 2`          | Váltás **Katalógus** nézetre                                     |
| `Alt + 3`          | Váltás **Füles** nézetre                                         |

---

## Projekt felépítése

```text
BM-TranslatorAPP/
├── package.json               # Projektleíró és npm scriptek (pnpm)
├── README.md                  # Angol nyelvű dokumentáció
├── README_hu.md               # Magyar nyelvű dokumentáció
├── app-icon.png               # Nagy felbontású alap ikon
├── dictionaries/              # Opcionális külső CSV/TSV szótárak (nem beépített; ide másolhatók)
├── src/                       # Frontend forráskód
│   ├── index.html             # Alkalmazás váza és HTML struktúrája
│   ├── components/
│   │   └── app.js             # Fő vezérlő (Tauri IPC híd, állapotkezelés, nézetek)
│   ├── utils/
│   │   ├── i18n.js            # Többnyelvűségi motor (EN / HU)
│   │   └── glossary.js        # Beépített szószedet és fordítási javaslatok
│   ├── locales/
│   │   ├── en.json            # Angol felületi fordítások
│   │   └── hu.json            # Magyar felületi fordítások
│   ├── styles/
│   │   ├── main.css           # Design rendszer, elrendezés, sötét téma és animációk
│   │   └── fonts.css          # Helyi betűtípus-beállítások
│   └── fonts/                 # Beágyazott betűkészletek (Inter és JetBrains Mono)
└── src-tauri/                 # Rust háttérrendszer (Tauri v2)
    ├── Cargo.toml             # Rust függőségek
    ├── tauri.conf.json        # Tauri konfiguráció és ablakbeállítások
    ├── capabilities/
    │   └── default.json       # Tauri v2 jogosultságok és biztonsági szabályok
    ├── icons/                 # Platformspecifikus ikonok
    └── src/
        ├── lib.rs             # Tauri parancskezelők, beállítások és állapotkezelés
        ├── main.rs            # Asztali belépési pont
        ├── hu_dictionary.rs   # Külső magyar CSV/TSV szótár betöltő és frissítő
        ├── local_tm.rs        # Helyi PO/MO fordítási memória indexelő és kereső
        ├── integrations.rs    # Crowdin API v2 és Weblate REST API integráció
        ├── spellcheck.rs      # Helyesírás-ellenőrzés (Hunspell, Aspell, LanguageTool)
        ├── models/            # Adatmodellek (TranslationFile, AppSettings, stb.)
        └── parsers/           # Formátum-feldolgozók (PO/MO, JSON, INI, MD, RST, ASC, RC, RESX, Properties, TS, XML)
```

---

## Licenc

**AGPLv3+** (`AGPL-3.0-or-later`, lásd: [Cargo.toml](src-tauri/Cargo.toml) és [package.json](package.json)).
