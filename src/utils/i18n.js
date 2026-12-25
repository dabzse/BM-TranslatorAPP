/**
 * BM::TranslatorAPP — Internationalization (i18n) Module
 *
 * Provides multi-language UI support with runtime switching between:
 * - en (English)
 * - hu (Magyar / Hungarian)
 *
 * Features:
 * - Dotted key traversal (e.g. 'toolbar.open', 'welcome.title')
 * - Dynamic parameter interpolation (e.g. '{count} entries')
 * - Automatic DOM element translation using data-i18n attributes (.dataset)
 * - Persistence to localStorage
 * - Safe fallback to English for any missing keys
 * - Optional dynamic loading of .json files from locales/ directory
 */

/**
 * Storage key for persisting chosen UI language
 * @type {string}
 */
const STORAGE_KEY = "TranslatorAPP_ui_lang";

/**
 * Supported UI languages metadata
 * @type {Array<{ code: string, name: string, nativeName: string }>}
 */
export const SUPPORTED_LANGUAGES = [
    { code: "en", name: "English", nativeName: "English" },
    { code: "hu", name: "Hungarian", nativeName: "Magyar" },
];

/**
 * Default embedded English translation dictionary.
 * Mirrors src/locales/en.json to ensure robust offline / non-server operation.
 * @type {Record<string, any>}
 */
const enDictionary = {
    app: {
        name: "BM::TranslatorAPP",
        title: "BM::TranslatorAPP — Translation Editor",
        description: "Lightweight, cross-platform translation editor supporting JSON, PO, Markdown, RST, AsciiDoc, INI, RC, and RESX files",
    },
    titlebar: {
        noFile: "No file open",
        unsavedChanges: "Unsaved changes",
        returnHome: "Return to Start Screen",
    },
    menu: {
        app: "BM::TranslatorAPP",
        file: "File",
        settings: "Settings…",
        appearance: "Appearance…",
        welcome: "Welcome Screen",
        about: "About BM::TranslatorAPP…",
        open: "Open…",
        save: "Save",
        saveAs: "Save As…",
        compileMo: "Compile to .mo…",
        updateFromPot: "Update from POT…",
        findReplace: "Find & Replace…",
        export: "Export…",
        close: "Close File",
    },
    settings: {
        title: "Settings",
        general: "General",
        profile: "Translator Profile",
        ai: "AI & Models",
        appearance: "Appearance",
        language: "Interface Language",
        languageHelp: "Select the display language for the application",
        openLocalesDir: "📁 locales",
        openLocalesDirHelp: "To add another UI language, copy en.template.json in the locales folder to e.g. de.json, translate it, and reopen Settings.",
        translatorName: "Translator Name",
        translatorNamePlaceholder: "e.g. John Doe",
        translatorEmail: "Email Address",
        translatorEmailPlaceholder: "e.g. translator@example.com",
        organization: "Team / Organization",
        organizationPlaceholder: "e.g. Translation Community",
        windowBounds: "Window Geometry (Position & Size)",
        windowBoundsHelp: "Exact coordinates (x0, y0, x1, y1) saved to configuration file",
        captureBounds: "Capture Current Window",
        aiProvider: "AI Provider",
        aiApiKey: "API Key",
        aiApiKeyPlaceholder: "Paste your API key here…",
        aiEndpoint: "Custom API Endpoint (optional)",
        aiEndpointPlaceholder: "https://api.openai.com/v1 or custom URL",
        aiNotice: "The API key is securely stored in your local computer settings for model-assisted translations.",
        theme: "Theme",
        fontSize: "Font Size",
        spellcheck: "Spell-checker",
        assistance: "Translation Assistance",
        spellcheckEnabled: "Enable spell-checker",
        spellcheckEngine: "Spell-check engine",
        spellcheckEngineHelp: "Choose between system dictionaries (Hunspell, Aspell), cloud API (LanguageTool), or built-in browser engine",
        spellcheckLangMode: "Check language",
        spellcheckLangModeHelp: "Automatically follow target language of opened file or use a fixed language",
        spellcheckLangAuto: "Follow target language automatically (recommended)",
        spellcheckLangFixed: "Use fixed language",
        spellcheckFixedLang: "Selected language",
        spellcheckCustomDict: "Custom dictionary directory (.dic/.aff)",
        spellcheckCustomDictHelp: "Optional folder with supplementary Hunspell dictionaries",
        spellcheckCustomDictPlaceholder: "e.g. /usr/share/hunspell or custom folder path",
        spellcheckLtUrl: "LanguageTool Server API URL",
        spellcheckLtUrlHelp: "LanguageTool checking endpoint (default: https://api.languagetool.org/v2/check)",
        spellcheckLtUrlPlaceholder: "https://api.languagetool.org/v2/check",
        spellcheckUserDictTitle: "Personal User Dictionary (Exceptions)",
        spellcheckUserDictHelp: "Words and technical terms that should never be flagged as mistakes",
        spellcheckWordPlaceholder: "New word or technical phrase…",
        spellcheckAddWord: "Add Word",
        spellcheckNoUserWords: "No custom words registered in the dictionary yet.",
        save: "Save Settings",
        savedSuccess: "Settings saved successfully!",
        cancel: "Cancel",
    },
    about: {
        title: "About BM::TranslatorAPP",
        version: "Version {version}",
        description: "A modern, lightweight desktop translation editor built with Tauri and modern web standards.",
        supportedFormats: "Supported Formats",
        author: "Author",
        license: "License: AGPLv3+",
        close: "Close",
    },
    toolbar: {
        open: "Open",
        openTooltip: "Open File (Ctrl+O)",
        save: "Save",
        saveTooltip: "Save (Ctrl+S)",
        saveAs: "Save As",
        saveAsTooltip: "Save As (Ctrl+Shift+S)",
        closeFile: "Close",
        closeTooltip: "Close file and return to start (Ctrl+W)",
        appearance: "Appearance",
        appearanceTooltip: "Change theme and window appearance",
        toggleKnowledge: "Knowledge",
        toggleKnowledgeTooltip: "Toggle translation suggestions & memory panel (Ctrl+K)",
        searchPlaceholder: "Search entries…",
        searchAria: "Search entries",
        searchShortcut: "Ctrl+F",
        filterAll: "All",
        filterUntranslated: "Untranslated",
        filterTranslated: "Translated",
        filterFuzzy: "Fuzzy",
        filterReviewed: "Reviewed",
        layoutSideBySide: "Side-by-side editor",
        layoutCatalog: "Catalog view",
        layoutTabs: "Tab view",
        language: "Language",
        languageAria: "Select interface language",
    },
    welcome: {
        title: "Welcome to BM::TranslatorAPP",
        subtitle: "Lightweight, cross-platform translation editor",
        openFile: "Open Translation File",
        dropHint: "or drop a file anywhere",
    },
    editor: {
        entriesCount: "{count} entries",
        source: "Source",
        translation: "Translation",
        enterTranslation: "Enter translation…",
        translationAria: "Translation text",
        tabTranslationAria: "Tab translation text",
        copySource: "Copy source to target",
        markReviewed: "Mark as reviewed",
        markFuzzy: "Mark as fuzzy",
        prevEntry: "Previous entry",
        nextEntry: "Next entry",
        entryListAria: "Translation entries",
        entryContext: "Context",
        entryLocation: "Location",
        entryComment: "Comments",
    },
    knowledge: {
        title: "Translation Knowledge",
        subtitle: "Poedit-style translation memory & suggestions",
        noSuggestions: "No translation suggestions found for this string.",
        noSuggestionsHint: "Suggestions appear from other translated strings in this file or the built-in dictionary.",
        useSuggestion: "Use suggestion",
        exactMatch: "100% Exact Match",
        similarMatch: "{percent}% Similar",
        glossaryMatch: "Glossary",
        shortcut: "Ctrl+{num}",
        spellcheckHeading: "Spell Check",
        spellcheckOk: "No spelling errors in text",
        qaHeading: "Quality Checks (QA)",
        notesHeading: "Comments & Context",
        qaOk: "Placeholders and formatting look good",
        spellcheckErrors: "{count} spelling mistake(s) found",
        addToDict: "Add to Dictionary",
        ignoreWord: "Ignore",
        typoIn: "Typo:",
        engineActive: "Active Engine:",
    },
    appearance: {
        title: "Window Appearance",
        theme: "Color Theme",
        themeDark: "Dark Indigo",
        themeLight: "Crisp Light",
        themeMidnight: "Midnight OLED",
        themeSepia: "Warm Sepia",
        fontSize: "Editor Font Size",
        sizeSm: "Compact (12px)",
        sizeMd: "Standard (14px)",
        sizeLg: "Large (16px)",
        sizeXl: "Extra Large (18px)",
        close: "Close",
    },
    catalog: {
        status: "Status",
        key: "Key",
        source: "Source",
        translation: "Translation",
        ariaLabel: "Translation catalog",
    },
    statusbar: {
        keyPrefix: "Key: {key}",
        noKey: "No key selected",
        encoding: "UTF-8",
    },
    dialog: {
        allFiles: "All Files",
        translationFiles: "Translation Files",
        jsonFiles: "JSON (*.json)",
        poFiles: "PO/Gettext (*.po, *.pot, *.mo)",
        markdownFiles: "Markdown (*.md, *.markdown)",
        rstFiles: "reStructuredText (*.rst)",
        asciidocFiles: "AsciiDoc (*.adoc, *.asc)",
        iniFiles: "INI Configuration (*.ini, *.cfg, *.conf)",
        rcFiles: "Windows Resource Script (*.rc)",
        resxFiles: ".NET Resource (*.resx)",
        propertiesFiles: "Java Properties (*.properties)",
        tsFiles: "Qt Linguist (*.ts)",
        xmlFiles: "XML (*.xml)",
        dropTitle: "Drop to open",
        dropDesc: "Release to open translation file",
        confirmClose: "You have unsaved changes. Do you want to close without saving?",
    },
    replace: {
        findLabel: "Find text (in translations)",
        withLabel: "Replace with",
        caseSensitive: "Case sensitive",
        replaceCurrent: "Replace Current",
        replaceAll: "Replace All",
    },
    formats: {
        po: "PO/Gettext",
        json: "JSON",
        ini: "INI Configuration",
        markdown: "Markdown",
        rst: "reStructuredText",
        asciidoc: "AsciiDoc",
        rc: "Windows Resource (.rc)",
        resx: ".NET RESX",
        properties: "Java Properties",
        ts: "Qt Linguist (.ts)",
        xml: "XML",
    },
    huDict: {
        buttonLabel: "Dictionary",
        toggleTitle: "Hungarian dictionary & translation guidance",
        panelTitle: "Hungarian Dictionary",
        searchPlaceholder: "Search English, Hungarian, domain, or note…",
        showAll: "All",
        checkUpdatesNow: "Check for Updates Now",
        checkUpdatesShort: "Update",
        openFolder: "Open dictionaries folder",
        reload: "Reload dictionary",
        noFilesShort: "No CSV/TSV loaded",
        emptyDirectory: "No CSV/TSV dictionary files found in: {dir}",
        noAutoMatches: "No dictionary terms found in the current source text. Use the search box or click 'All'.",
        noSearchResults: "No matching entries found.",
        insertHint: "Click to insert into translation",
        colEn: "English",
        colPos: "POS",
        colHu: "Hungarian",
        colDomain: "Domain",
        colNote: "Note",
        updateSettingsTitle: "Hungarian Dictionary Updates",
        updateModeManual: "Manual",
        updateModeAuto: "Automatic (on startup)",
        updateUrlHelp: "Optional remote CSV/TSV URL. Downloaded file is saved as openscope-dict-eng-hun.csv in the dictionaries folder.",
        missingUpdateUrl: "Please enter a dictionary update URL first.",
        checkingUpdates: "Checking for dictionary updates…",
    },
    assistance: {
        installedAppsLabel: "Installed Applications (Linux PO/MO)",
        installedAppsHelp: "Reads .mo and .po files from system locale folders (e.g. /usr/share/locale/<lang>/LC_MESSAGES) for the active target language.",
        customDirLabel: "Custom Folder (PO/MO)",
        customDirHelp: "Recursively scans a selected folder (e.g. WORK_DIR/translations with per-project subfolders) for .po and .mo files matching the active target language.",
        customDirPlaceholder: "/path/to/translations",
        customDirImportantTip: "💡 Tip: If you definitely and always want to use specific applications' translations, copy their .po/.mo files into this folder and enable this option.",
        rebuildIndex: "Rebuild Local TM Index",
        indexing: "Indexing PO/MO files…",
        indexStats: "{files} files, {entries} entries indexed",
    },
};

/**
 * Default embedded Hungarian translation dictionary.
 * Mirrors src/locales/hu.json to ensure robust offline / non-server operation.
 * @type {Record<string, any>}
 */
const huDictionary = {
    app: {
        name: "BM::TranslatorAPP",
        title: "BM::TranslatorAPP — Fordításszerkesztő",
        description: "Könnyűsúlyú, keresztplatformos fordításszerkesztő JSON, PO, Markdown, RST, AsciiDoc, INI, RC és RESX fájlokhoz",
    },
    titlebar: {
        noFile: "Nincs megnyitott fájl",
        unsavedChanges: "Nem mentett módosítások",
        returnHome: "Visszatérés a kezdőképernyőre",
    },
    menu: {
        app: "BM::TranslatorAPP",
        file: "Fájl",
        settings: "Beállítások…",
        appearance: "Megjelenés…",
        welcome: "Kezdőképernyő",
        about: "A BM::TranslatorAPP névjegye…",
        open: "Megnyitás…",
        save: "Mentés",
        saveAs: "Mentés másként…",
        compileMo: "MO fájl fordítása…",
        updateFromPot: "Frissítés POT sablonból…",
        findReplace: "Keresés és csere…",
        export: "Exportálás…",
        close: "Fájl bezárása",
    },
    settings: {
        title: "Beállítások",
        general: "Általános",
        profile: "Fordító profilja",
        ai: "MI és nyelvi modellek",
        appearance: "Megjelenés",
        language: "Kezelőfelület nyelve",
        languageHelp: "Válassza ki az alkalmazás megjelenítési nyelvét",
        openLocalesDir: "📁 locales",
        openLocalesDirHelp: "Új felületi nyelv hozzáadásához másold le az en.template.json fájlt a locales mappában pl. de.json névre, fordítsd le, majd nyisd meg újra a Beállításokat.",
        translatorName: "Fordító neve",
        translatorNamePlaceholder: "pl. Kovács János",
        translatorEmail: "E-mail-cím",
        translatorEmailPlaceholder: "pl. fordito@pelda.hu",
        organization: "Csapat / Szervezet",
        organizationPlaceholder: "pl. Magyar Fordító Csapat",
        windowBounds: "Ablak mérete és pozíciója",
        windowBoundsHelp: "Pontos koordináták (x0, y0, x1, y1) a beállítások fájlban tárolva",
        captureBounds: "Jelenlegi ablakméret rögzítése",
        aiProvider: "MI Szolgáltató",
        aiApiKey: "API kulcs",
        aiApiKeyPlaceholder: "Illessze be az API kulcsot…",
        aiEndpoint: "Egyéni API végpont (opcionális)",
        aiEndpointPlaceholder: "https://api.openai.com/v1 vagy egyéni URL",
        aiNotice: "Az API kulcs biztonságosan a helyi számítógép beállításaiba kerül mentésre a későbbi modellalapú fordításokhoz.",
        theme: "Téma",
        fontSize: "Betűméret",
        spellcheck: "Helyesírás",
        assistance: "Fordítási segédlet",
        spellcheckEnabled: "Helyesírás-ellenőrzés engedélyezése",
        spellcheckEngine: "Helyesírás-ellenőrző motor",
        spellcheckEngineHelp: "Válasszon a rendszer szótárai (Hunspell, Aspell), felhőalapú API (LanguageTool) vagy a beépített böngészőmotor közül",
        spellcheckLangMode: "Ellenőrzés nyelve",
        spellcheckLangModeHelp: "A célfájl nyelvének automatikus követése vagy fix nyelv megadása",
        spellcheckLangAuto: "Célnyelv automatikus követése (ajánlott)",
        spellcheckLangFixed: "Rögzített nyelv használata",
        spellcheckFixedLang: "Kiválasztott nyelv",
        spellcheckCustomDict: "Egyéni szótármappa (.dic/.aff)",
        spellcheckCustomDictHelp: "Opcionális mappa a kiegészítő Hunspell szótárakhoz",
        spellcheckCustomDictPlaceholder: "pl. /usr/share/hunspell vagy saját mappa elérési útja",
        spellcheckLtUrl: "LanguageTool szerver API címe",
        spellcheckLtUrlHelp: "LanguageTool API végpont (alapértelmezett: https://api.languagetool.org/v2/check)",
        spellcheckLtUrlPlaceholder: "https://api.languagetool.org/v2/check",
        spellcheckUserDictTitle: "Saját egyéni szótár (kivételek)",
        spellcheckUserDictHelp: "Olyan szavak és szakszavak listája, amelyeket az ellenőrző nem jelöl hibának",
        spellcheckWordPlaceholder: "Új szó vagy kifejezés…",
        spellcheckAddWord: "Hozzáadás",
        spellcheckNoUserWords: "Még nincsenek egyéni szavak rögzítve a szótárban.",
        save: "Beállítások mentése",
        savedSuccess: "A beállítások sikeresen elmentve!",
        cancel: "Mégse",
    },
    about: {
        title: "A BM::TranslatorAPP névjegye",
        version: "{version} verzió",
        description: "Könnyűsúlyú, modern asztali fordításszerkesztő Tauri és modern webes technológiák segítségével.",
        supportedFormats: "Támogatott fájlformátumok",
        author: "Készítette",
        license: "Licenc: AGPLv3+",
        close: "Bezárás",
    },
    toolbar: {
        open: "Megnyitás",
        openTooltip: "Fájl megnyitása (Ctrl+O)",
        save: "Mentés",
        saveTooltip: "Mentés (Ctrl+S)",
        saveAs: "Mentés másként",
        saveAsTooltip: "Mentés másként (Ctrl+Shift+S)",
        closeFile: "Bezárás",
        closeTooltip: "Fájl bezárása és visszatérés a kezdőlapra (Ctrl+W)",
        appearance: "Megjelenés",
        appearanceTooltip: "Téma és ablak megjelenésének módosítása",
        toggleKnowledge: "Tudásbázis",
        toggleKnowledgeTooltip: "Fordítási javaslatok és memória panel (Ctrl+K)",
        searchPlaceholder: "Bejegyzések keresése…",
        searchAria: "Bejegyzések keresése",
        searchShortcut: "Ctrl+F",
        filterAll: "Összes",
        filterUntranslated: "Lefordítatlan",
        filterTranslated: "Lefordítva",
        filterFuzzy: "Bizonytalan",
        filterReviewed: "Ellenőrzött",
        layoutSideBySide: "Egymás melletti szerkesztő",
        layoutCatalog: "Katalógus nézet",
        layoutTabs: "Füles nézet",
        language: "Nyelv",
        languageAria: "Kezelőfelület nyelvének kiválasztása",
    },
    welcome: {
        title: "Üdvözli a BM::TranslatorAPP",
        subtitle: "Könnyűsúlyú, keresztplatformos fordításszerkesztő",
        openFile: "Fordítási fájl megnyitása",
        dropHint: "vagy húzzon ide egy fájlt bárhová",
    },
    editor: {
        entriesCount: "{count} bejegyzés",
        source: "Forrás",
        translation: "Fordítás",
        enterTranslation: "Írja be a fordítást…",
        translationAria: "Fordítás szövege",
        tabTranslationAria: "Fül fordítás szövege",
        copySource: "Forrás másolása a fordításba",
        markReviewed: "Megjelölés ellenőrzöttként",
        markFuzzy: "Megjelölés bizonytalanként",
        prevEntry: "Előző bejegyzés",
        nextEntry: "Következő bejegyzés",
        entryListAria: "Fordítási bejegyzések",
        entryContext: "Kontextus",
        entryLocation: "Hely",
        entryComment: "Megjegyzések",
    },
    knowledge: {
        title: "Fordítási tudásbázis",
        subtitle: "Poedit-stílusú fordítási memória és javaslatok",
        noSuggestions: "Nincs elérhető fordítási javaslat ehhez a kifejezéshez.",
        noSuggestionsHint: "A javaslatok a fájlban már lefordított szövegekből vagy a beépített szótárból származnak.",
        useSuggestion: "Javaslat használata",
        exactMatch: "100% Pontos egyezés",
        similarMatch: "{percent}%-os egyezés",
        glossaryMatch: "Szótár",
        shortcut: "Ctrl+{num}",
        spellcheckHeading: "Helyesírás",
        spellcheckOk: "Nincs helyesírási hiba a szövegben",
        qaHeading: "Minőségellenőrzés (QA)",
        notesHeading: "Megjegyzések és kontextus",
        qaOk: "Helyőrzők és formázás rendben",
        spellcheckErrors: "{count} elírás található",
        addToDict: "Szótárhoz adás",
        ignoreWord: "Mellőzés",
        typoIn: "Elírás:",
        engineActive: "Aktív motor:",
    },
    appearance: {
        title: "Ablak megjelenése",
        theme: "Színtéma",
        themeDark: "Sötét indigó",
        themeLight: "Tiszta világos",
        themeMidnight: "Éjfekete OLED",
        themeSepia: "Meleg szépia",
        fontSize: "Szerkesztő betűméret",
        sizeSm: "Kompakt (12px)",
        sizeMd: "Alapértelmezett (14px)",
        sizeLg: "Nagy (16px)",
        sizeXl: "Extra nagy (18px)",
        close: "Bezárás",
    },
    catalog: {
        status: "Állapot",
        key: "Kulcs",
        source: "Forrás",
        translation: "Fordítás",
        ariaLabel: "Fordítási katalógus"
    },
    statusbar: {
        keyPrefix: "Kulcs: {key}",
        noKey: "Nincs kiválasztott kulcs",
        encoding: "UTF-8",
    },
    dialog: {
        allFiles: "Minden fájl",
        translationFiles: "Fordítási fájlok",
        jsonFiles: "JSON (*.json)",
        poFiles: "PO/Gettext (*.po, *.pot, *.mo)",
        markdownFiles: "Markdown (*.md, *.markdown)",
        rstFiles: "reStructuredText (*.rst)",
        asciidocFiles: "AsciiDoc (*.adoc, *.asc)",
        iniFiles: "INI konfiguráció (*.ini, *.cfg, *.conf)",
        rcFiles: "Windows erőforrás (*.rc)",
        resxFiles: ".NET erőforrás (*.resx)",
        propertiesFiles: "Java tulajdonságok (*.properties)",
        tsFiles: "Qt Linguist (*.ts)",
        xmlFiles: "XML (*.xml)",
        dropTitle: "Húzza ide a megnyitáshoz",
        dropDesc: "Engedje fel a fordítási fájl megnyitásához",
        confirmClose: "Nem mentett módosításai vannak. Biztosan be akarja zárni mentés nélkül?",
    },
    replace: {
        findLabel: "Keresendő szöveg (a fordításokban)",
        withLabel: "Csere erre",
        caseSensitive: "Kis- és nagybetűk megkülönböztetése",
        replaceCurrent: "Csere az aktuálisban",
        replaceAll: "Összes cseréje",
    },
    formats: {
        json: "JSON",
        po: "PO/Gettext",
        markdown: "Markdown",
        rst: "reStructuredText",
        asciidoc: "AsciiDoc",
        ini: "INI konfiguráció",
        rc: "Windows erőforrás (.rc)",
        resx: ".NET RESX",
        properties: "Java tulajdonságok",
        ts: "Qt Linguist (.ts)",
        xml: "XML",
    },
    huDict: {
        buttonLabel: "Szótár",
        toggleTitle: "Magyar szótár és fordítási segédlet",
        panelTitle: "Magyar szótár",
        searchPlaceholder: "Keresés angol, magyar, terület vagy megjegyzés alapján…",
        showAll: "Összes",
        checkUpdatesNow: "Frissítések keresése most",
        checkUpdatesShort: "Frissítés",
        openFolder: "Szótár mappa megnyitása",
        reload: "Szótár újratöltése",
        noFilesShort: "Nincs betöltött CSV/TSV",
        emptyDirectory: "Nem található CSV/TSV szótárfájl itt: {dir}",
        noAutoMatches: "Nincs szótári egyezés az aktuális forrásszövegben. Használd a keresőt vagy az „Összes” gombot.",
        noSearchResults: "Nincs a keresésnek megfelelő találat.",
        insertHint: "Kattints a fordítás beszúrásához",
        colEn: "Angol",
        colPos: "Szófaj",
        colHu: "Magyar",
        colDomain: "Terület",
        colNote: "Megjegyzés",
        updateSettingsTitle: "Magyar szótár frissítése",
        updateModeManual: "Kézi",
        updateModeAuto: "Automatikus (indításkor)",
        updateUrlHelp: "Opcionális távoli CSV/TSV URL. A letöltött fájl openscope-dict-eng-hun.csv néven kerül a dictionaries mappába.",
        missingUpdateUrl: "Előbb adj meg egy szótárfrissítési URL-t.",
        checkingUpdates: "Szótárfrissítések keresése…",
    },
    assistance: {
        installedAppsLabel: "Telepített alkalmazások (Linux PO/MO)",
        installedAppsHelp: "Beolvassa a rendszer locale mappáiban (pl. /usr/share/locale/<nyelv>/LC_MESSAGES) található .mo és .po fájlokat az aktív célnyelvhez.",
        customDirLabel: "Megadott mappa (PO/MO)",
        customDirHelp: "Rekurzívan átvizsgálja a kiválasztott mappát (pl. WORK_DIR/translations projektenkénti almappákkal) az aktív célnyelvhez illeszkedő .po és .mo fájlok után.",
        customDirPlaceholder: "/utvonal/a/translations/mappahoz",
        customDirImportantTip: "💡 Tipp: Ha néhány alkalmazás nyelvi fordítását mindenképpen és mindig szeretnéd használni, másold a .po/.mo fájljaikat ebbe a mappába, és kapcsold be ezt az opciót.",
        rebuildIndex: "Helyi TM index újraépítése",
        indexing: "PO/MO fájlok indexelése…",
        indexStats: "{files} fájl, {entries} bejegyzés indexelve",
    },
};

/**
 * In-memory translation dictionary cache
 * @type {Record<string, Record<string, any>>}
 */
const translations = {
    en: enDictionary,
    hu: huDictionary,
};

/**
 * Current active language code ('en' | 'hu')
 * @type {string}
 */
let currentLanguage = "en";

/**
 * Listeners registered for language change events
 * @type {Array<(lang: string) => void>}
 */
const languageChangeListeners = [];

/**
 * Retrieves the currently active interface language code.
 *
 * @returns {string} The active language code (e.g. 'en' or 'hu')
 */
export function getCurrentLanguage() {
    return currentLanguage;
}

/**
 * Resolves a dotted path key inside a translation dictionary object.
 *
 * @param {Record<string, any>} dict - The translation dictionary
 * @param {string} path - Dotted key path, e.g. "toolbar.save"
 * @returns {string|undefined} The resolved translation string, or undefined if not found
 */
function resolvePath(dict, path) {
    if (!dict || !path) return undefined;
    const parts = path.split(".");
    let current = dict;
    for (const part of parts) {
        if (current == null || typeof current !== "object") {
            return undefined;
        }
        current = current[part];
    }
    return typeof current === "string" ? current : undefined;
}

/**
 * Translates a key for the currently active language with optional parameter substitution.
 *
 * @param {string} key - Dotted key path (e.g. 'toolbar.open', 'editor.entriesCount')
 * @param {Record<string, string|number>} [params] - Key-value map for replacing '{param}' placeholders
 * @returns {string} Translated and formatted string, or the key itself as fallback
 *
 * @example
 * t('toolbar.open'); // => "Open" or "Megnyitás"
 * t('editor.entriesCount', { count: 42 }); // => "42 entries" or "42 bejegyzés"
 */
export function t(key, params = {}) {
    // 1. Try currently active language
    let text = resolvePath(translations[currentLanguage], key);

    // 2. Fallback to English if translation is missing in active language
    if (text === undefined && currentLanguage !== "en") {
        text = resolvePath(translations.en, key);
    }

    // 3. Fallback to the raw key if not found in any dictionary
    if (text === undefined) {
        return key;
    }

    // 4. Substitute {parameter} placeholders
    if (params && typeof params === "object") {
        for (const [paramKey, paramVal] of Object.entries(params)) {
            text = text.replaceAll(`{${paramKey}}`, String(paramVal));
        }
    }

    return text;
}

/**
 * Translates all DOM elements containing data-i18n attributes:
 * - [data-i18n]: Replaces textContent
 * - [data-i18n-placeholder]: Replaces placeholder attribute
 * - [data-i18n-title]: Replaces title attribute
 * - [data-i18n-aria]: Replaces aria-label attribute
 *
 * Uses the modern element.dataset property.
 *
 * @param {HTMLElement|Document} [root=document] - Root element to query within
 */
export function translateDOM(root = document) {
    // Translate text content
    root.querySelectorAll("[data-i18n]").forEach((el) => {
        const key = el.dataset.i18n;
        if (key) {
            el.textContent = t(key);
        }
    });

    // Translate input / textarea placeholders
    root.querySelectorAll("[data-i18n-placeholder]").forEach((el) => {
        const key = el.dataset.i18nPlaceholder;
        if (key) {
            el.setAttribute("placeholder", t(key));
        }
    });

    // Translate tooltips / title attributes
    root.querySelectorAll("[data-i18n-title]").forEach((el) => {
        const key = el.dataset.i18nTitle;
        if (key) {
            el.setAttribute("title", t(key));
        }
    });

    // Translate accessibility aria-labels
    root.querySelectorAll("[data-i18n-aria]").forEach((el) => {
        const key = el.dataset.i18nAria;
        if (key) {
            el.setAttribute("aria-label", t(key));
        }
    });

    // Update document HTML lang attribute and title
    document.documentElement.lang = currentLanguage;
    document.title = t("app.title");
}

/**
 * Asynchronously loads a JSON locale file from Tauri backend or disk,
 * updating the dictionary dynamically.
 *
 * @param {string} lang - Language code to load (e.g. 'en', 'hu', 'de', etc.)
 * @returns {Promise<boolean>} Whether loading succeeded
 */
export async function loadLocaleJson(lang) {
    // 1. Try Tauri IPC backend if available
    if (window.__TAURI__?.core?.invoke) {
        try {
            const jsonStr = await window.__TAURI__.core.invoke("load_locale_json", { code: lang });
            if (jsonStr) {
                const data = typeof jsonStr === "string" ? JSON.parse(jsonStr) : jsonStr;
                translations[lang] = { ...translations[lang], ...data };
                if (lang === currentLanguage) {
                    translateDOM();
                }
                return true;
            }
        } catch (e) {
            console.warn(`Could not load locale ${lang} via Tauri:`, e);
        }
    }

    // 2. Fallback to fetch from static server
    try {
        const response = await fetch(`locales/${lang}.json`);
        if (response.ok) {
            const data = await response.json();
            translations[lang] = { ...translations[lang], ...data };
            if (lang === currentLanguage) {
                translateDOM();
            }
            return true;
        }
    } catch (err) {
        console.debug("Static locale fetch fallback skipped:", err);
    }
    return false;
}

/**
 * Discovers all available UI language files through Tauri backend.
 *
 * @returns {Promise<Array<{ code: string, name: string, nativeName: string }>>}
 */
export async function getAvailableLocales() {
    if (!window.__TAURI__?.core?.invoke) {
        return SUPPORTED_LANGUAGES;
    }
    try {
        const list = await window.__TAURI__.core.invoke("get_available_locales");
        if (Array.isArray(list) && list.length > 0) {
            mergeDiscoveredLocales(list);
        }
    } catch (e) {
        console.warn("Could not retrieve available locales via Tauri:", e);
    }
    return SUPPORTED_LANGUAGES;
}

function mergeDiscoveredLocales(list) {
    for (const item of list) {
        if (!SUPPORTED_LANGUAGES.some((l) => l.code === item.code)) {
            SUPPORTED_LANGUAGES.push({
                code: item.code,
                name: item.name,
                nativeName: item.name,
            });
        }
    }
}

/**
 * Changes the active UI language, loads dictionary if needed, translates DOM,
 * persists choice, and notifies registered listeners.
 *
 * @param {string} langCode - Language code to switch to (e.g. 'en', 'hu', etc.)
 */
export async function setLanguage(langCode) {
    if (!langCode) return;

    // Load locale data if not yet cached
    if (!translations[langCode] || Object.keys(translations[langCode]).length <= 2) {
        await loadLocaleJson(langCode);
    }

    currentLanguage = langCode;

    // Persist choice to localStorage
    try {
        localStorage.setItem(STORAGE_KEY, langCode);
    } catch (err) {
        console.debug("Could not persist language choice:", err);
    }

    // Update DOM
    translateDOM();

    // Trigger registered subscribers
    for (const listener of languageChangeListeners) {
        try {
            listener(langCode);
        } catch (err) {
            console.error("Error in language change listener:", err);
        }
    }
}

/**
 * Registers a callback invoked whenever the user changes the UI language.
 *
 * @param {(lang: string) => void} callback - Handler called with new language code
 * @returns {() => void} Unsubscribe function
 */
export function onLanguageChange(callback) {
    languageChangeListeners.push(callback);
    return () => {
        const index = languageChangeListeners.indexOf(callback);
        if (index >= 0) {
            languageChangeListeners.splice(index, 1);
        }
    };
}

/**
 * Initializes the internationalization system.
 * Reads user's stored preference from localStorage, or defaults to browser/Hungarian.
 *
 * @returns {string} The active language code after initialization
 */
export function initI18n() {
    let saved = "";
    try {
        saved = localStorage.getItem(STORAGE_KEY) || "";
    } catch (err) {
        console.debug("Could not read saved language:", err);
        saved = "";
    }

    // If no saved preference, try navigator.language
    if (!saved && globalThis.navigator?.language) {
        const navLang = navigator.language.slice(0, 2).toLowerCase();
        if (SUPPORTED_LANGUAGES.some((l) => l.code === navLang)) {
            saved = navLang;
        }
    }

    const initialLang = saved || "hu";

    void setLanguage(initialLang);

    // Discover any additional locales in the background
    void getAvailableLocales();
    void loadLocaleJson("en");
    void loadLocaleJson("hu");

    return initialLang;
}

