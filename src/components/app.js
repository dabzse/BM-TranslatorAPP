/**
 * TranslatorAPP — Translation Editor
 * Main application module
 *
 * Handles:
 * - Tauri IPC communication (file I/O, entry updates, statistics)
 * - UI state management (entries, active filters, search queries, active layouts)
 * - Multi-language interface localization (EN / HU via i18n module)
 * - Multi-layout switching (Side-by-Side, Catalog Grid, and Tabbed View)
 * - Window appearance and theme switching (Dark, Light, Midnight, Sepia)
 * - Poedit-style translation suggestions and knowledge memory base
 * - Entry navigation, search, and status filtering
 * - Global and contextual keyboard shortcuts (Ctrl+O, Ctrl+S, Ctrl+W, Ctrl+K, Ctrl+1..5, etc.)
 * - Return to welcome/start screen
 * - Interactive panel resizing (splitter handles)
 * - Drag and drop file loading
 */

// Imports
import {
    initI18n,
    setLanguage,
    t,
    onLanguageChange,
    getAvailableLocales,
} from "../utils/i18n.js";
import { BUILTIN_GLOSSARY } from "../utils/glossary.js";

// Tauri API Bridge
// Extract Tauri core and dialog APIs from global window object
const { invoke } = window.__TAURI__.core;
const { open: openDialog, save: saveDialog } = window.__TAURI__.dialog;

// State

/**
 * Centralized application reactive state
 */
const state = {
    /** @type {any|null} Currently opened translation file */
    currentFile: null,

    /** @type {any[]} All entries in current file (unfiltered) */
    allEntries: [],

    /** @type {any[]} Entries currently visible matching filter and search */
    visibleEntries: [],

    /** @type {string|null} ID of currently active/focused translation entry */
    selectedEntryId: null,

    /** @type {'sidebyside'|'catalog'|'tabs'} Active UI layout view */
    layout: "sidebyside",

    /** @type {'all'|'untranslated'|'translated'|'fuzzy'|'reviewed'} Current status filter */
    filter: "all",

    /** @type {string} Current text search filter */
    searchQuery: "",

    /** @type {number} Current entry index when operating in tabbed layout view */
    tabEntryIndex: 0,

    /** @type {number|null} Timer ID for debouncing automatic entry saving */
    saveDebounce: null,

    /** @type {any[]} Current suggestions for the selected entry */
    currentSuggestions: [],

    /** @type {string} Authoritative app version loaded from Cargo.toml via backend */
    appVersion: "0.0.2",

    /** @type {number} Active plural form index (0 = singular, 1..N = plural) */
    activePluralIndex: 0,

    /** @type {any} App persistent configuration and profile settings */
    settings: {
        translator_name: "",
        translator_email: "",
        translator_organization: "",
        language: "hu",
        theme: "dark",
        font_size: "14",
        font_family: "JetBrains Mono",
        ai_provider: "gemini",
        ai_api_key: "",
        ai_endpoint: "",
        ai_providers: [
            {
                id: "deepl",
                name: "DeepL",
                enabled: false,
                api_key: "",
                endpoint: "https://api-free.deepl.com/v2/translate",
                model: "",
                is_custom: false,
            },
            {
                id: "google",
                name: "Google",
                enabled: false,
                api_key: "",
                endpoint: "https://generativelanguage.googleapis.com/v1beta",
                model: "gemini-2.5-flash",
                is_custom: false,
            },
            {
                id: "openai",
                name: "OpenAI",
                enabled: false,
                api_key: "",
                endpoint: "https://api.openai.com/v1",
                model: "gpt-4o-mini",
                is_custom: false,
            },
            {
                id: "anthropic",
                name: "Anthropic",
                enabled: false,
                api_key: "",
                endpoint: "https://api.anthropic.com/v1",
                model: "claude-3-5-sonnet-latest",
                is_custom: false,
            },
            {
                id: "mistral",
                name: "Mistral",
                enabled: false,
                api_key: "",
                endpoint: "https://api.mistral.ai/v1",
                model: "mistral-small-latest",
                is_custom: false,
            },
            {
                id: "deepseek",
                name: "DeepSeek",
                enabled: false,
                api_key: "",
                endpoint: "https://api.deepseek.com/v1",
                model: "deepseek-chat",
                is_custom: false,
            },
            {
                id: "perplexity",
                name: "Perplexity",
                enabled: false,
                api_key: "",
                endpoint: "https://api.perplexity.ai",
                model: "sonar",
                is_custom: false,
            },
            {
                id: "custom_1",
                name: "Egyéni 1",
                enabled: false,
                api_key: "",
                endpoint: "",
                model: "",
                is_custom: true,
            },
            {
                id: "custom_2",
                name: "Egyéni 2",
                enabled: false,
                api_key: "",
                endpoint: "",
                model: "",
                is_custom: true,
            },
            {
                id: "custom_3",
                name: "Egyéni 3",
                enabled: false,
                api_key: "",
                endpoint: "",
                model: "",
                is_custom: true,
            },
        ],
        offline_models: [
            {
                id: "offline_1",
                name: "llama-cpp",
                enabled: false,
                endpoint: "http://localhost:8080/v1",
                model: "",
            },
            {
                id: "offline_2",
                name: "LM Studio",
                enabled: false,
                endpoint: "http://localhost:1234/v1",
                model: "",
            },
            {
                id: "offline_3",
                name: "Ollama",
                enabled: false,
                endpoint: "http://localhost:11434",
                model: "llama3.1",
            },
            {
                id: "offline_4",
                name: "Offline Model 4",
                enabled: false,
                endpoint: "",
                model: "",
            },
            {
                id: "offline_5",
                name: "Offline Model 5",
                enabled: false,
                endpoint: "",
                model: "",
            },
        ],
        crowdin_enabled: false,
        crowdin_token: "",
        crowdin_project_id: "",
        weblate_enabled: false,
        weblate_url: "https://hosted.weblate.org",
        weblate_token: "",
        weblate_project: "",
        weblate_component: "",
        crowdin_projects: [
            {
                id: "crowdin_1",
                name: "Crowdin Projekt 1",
                enabled: false,
                project_id: "",
                token: "",
            },
            {
                id: "crowdin_2",
                name: "Crowdin Projekt 2",
                enabled: false,
                project_id: "",
                token: "",
            },
            {
                id: "crowdin_3",
                name: "Crowdin Projekt 3",
                enabled: false,
                project_id: "",
                token: "",
            },
            {
                id: "crowdin_4",
                name: "Crowdin Projekt 4",
                enabled: false,
                project_id: "",
                token: "",
            },
            {
                id: "crowdin_5",
                name: "Crowdin Projekt 5",
                enabled: false,
                project_id: "",
                token: "",
            },
        ],
        weblate_projects: [
            {
                id: "weblate_1",
                name: "Weblate Projekt 1",
                enabled: false,
                url: "https://hosted.weblate.org",
                token: "",
                project: "",
                component: "",
            },
            {
                id: "weblate_2",
                name: "Weblate Projekt 2",
                enabled: false,
                url: "https://hosted.weblate.org",
                token: "",
                project: "",
                component: "",
            },
            {
                id: "weblate_3",
                name: "Weblate Projekt 3",
                enabled: false,
                url: "https://hosted.weblate.org",
                token: "",
                project: "",
                component: "",
            },
            {
                id: "weblate_4",
                name: "Weblate Projekt 4",
                enabled: false,
                url: "https://hosted.weblate.org",
                token: "",
                project: "",
                component: "",
            },
            {
                id: "weblate_5",
                name: "Weblate Projekt 5",
                enabled: false,
                url: "https://hosted.weblate.org",
                token: "",
                project: "",
                component: "",
            },
        ],
        window_bounds: null,
        default_source_lang: "en",
        default_target_lang: "hu",
        portable_mode: true,
        compile_mo_on_save: true,
        recent_files: [],
        recent_files_max: 10,
        spellcheck_enabled: true,
        spellcheck_engine: "hunspell",
        spellcheck_lang_mode: "auto",
        spellcheck_fixed_lang: "hu",
        spellcheck_custom_dict_path: "",
        spellcheck_languagetool_url: "https://api.languagetool.org/v2/check",
        spellcheck_user_dictionary: [],
        hu_dict_update_mode: "manual",
        hu_dict_update_url: "",
        local_tm_installed_enabled: false,
        local_tm_custom_dir_enabled: false,
        local_tm_custom_dir: "",
    },

    /** @type {Record<string, any>} */
    huDictionary: {
        loaded: false,
        directory: "",
        files: [],
        entries: [],
    },
    huDictOpen: false,
    huDictShowAll: false,

    /** @type {any[]} Currently detected spelling errors */
    spellingErrors: [],

    /** @type {number|null} Debounce timer for checking spelling */
    spellcheckDebounce: null,

    /** @type {Set<string>} Ignored words for current session */
    sessionIgnoredWords: new Set(),

    /** @type {any[]} Discovered spellcheck engines info from backend */
    availableSpellEngines: [],

    /** @type {HTMLElement|null} Currently opened menu dropdown element */
    activeMenu: null,
};

// DOM References

/**
 * Convenience element selector by element ID.
 * @param {string} id - HTML element id
 * @returns {HTMLElement|null}
 */
const $ = (id) => document.getElementById(id);

/**
 * Cached references to key DOM elements used throughout the application.
 */
const dom = {
    // Title bar menu dropdowns
    menuBtnApp: $("menu-btn-app"),
    dropdownAppMenu: $("dropdown-app-menu"),
    menuItemSettings: $("menu-item-settings"),
    menuItemAppearance: $("menu-item-appearance"),
    menuItemWelcome: $("menu-item-welcome"),
    menuItemAbout: $("menu-item-about"),

    menuBtnFile: $("menu-btn-file"),
    dropdownFileMenu: $("dropdown-file-menu"),
    menuItemOpen: $("menu-item-open"),
    menuItemRecent: $("menu-item-recent"),
    dropdownRecentFiles: $("dropdown-recent-files"),
    menuItemSave: $("menu-item-save"),
    menuItemSaveAs: $("menu-item-save-as"),
    menuItemCompileMo: $("menu-item-compile-mo"),
    menuItemUpdatePot: $("menu-item-update-pot"),
    menuItemReplace: $("menu-item-replace"),
    menuItemSyncCrowdin: $("menu-item-sync-crowdin"),
    menuItemSyncWeblate: $("menu-item-sync-weblate"),
    menuItemClose: $("menu-item-close"),

    // Language pair selector in toolbar
    selectSourceLang: $("select-source-lang"),
    selectTargetLang: $("select-target-lang"),

    // Title bar file and stats info
    currentFileName: $("current-file-name"),
    dirtyIndicator: $("dirty-indicator"),
    targetFileContainer: $("target-file-container"),
    targetFileName: $("target-file-name"),
    targetStatusBadge: $("target-status-badge"),
    btnRenameTarget: $("btn-rename-target"),
    statsBadge: $("stats-badge"),
    statsTranslated: $("stats-translated"),
    statsTotal: $("stats-total"),
    statsPercent: $("stats-percent"),

    // Toolbar actions and inputs
    btnOpen: $("btn-open"),
    btnSave: $("btn-save"),
    btnCloseFile: $("btn-close-file"),
    btnToggleKnowledge: $("btn-toggle-knowledge"),
    searchInput: $("search-input"),

    // Welcome screen
    welcomeScreen: $("welcome-screen"),
    btnWelcomeOpen: $("btn-welcome-open"),
    welcomeRecentSection: $("welcome-recent-section"),
    welcomeRecentList: $("welcome-recent-list"),
    editorArea: $("editor-area"),

    // Side-by-side layout controls
    entryList: $("entry-list"),
    visibleCount: $("visible-count"),
    sourceText: $("source-text"),
    pluralSourceBox: $("plural-source-box"),
    pluralSourceText: $("plural-source-text"),
    pluralTabsBar: $("plural-tabs-bar"),
    sourceNotesBox: $("source-notes-box"),
    targetEditor: $("target-editor"),
    sourceLang: $("source-lang"),
    targetLang: $("target-lang"),
    btnCopySource: $("btn-copy-source"),
    btnMarkReviewed: $("btn-mark-reviewed"),
    btnMarkFuzzy: $("btn-mark-fuzzy"),

    // Knowledge / Suggestions sidebar
    knowledgeSidebar: $("knowledge-sidebar"),
    btnCloseKnowledge: $("btn-close-knowledge"),
    knowledgeCount: $("knowledge-count"),
    suggestionsList: $("suggestions-list"),
    notesSidebarCard: $("notes-sidebar-card"),
    notesSidebarBody: $("notes-sidebar-body"),
    qaSidebarCard: $("qa-sidebar-card"),
    qaSidebarCount: $("qa-sidebar-count"),
    qaSidebarBody: $("qa-sidebar-body"),
    replaceModal: $("replace-modal"),
    btnCloseReplace: $("btn-close-replace"),
    inputReplaceFind: $("input-replace-find"),
    inputReplaceWith: $("input-replace-with"),
    inputReplaceCase: $("input-replace-case"),
    replaceStatusMsg: $("replace-status-msg"),
    btnReplaceCurrent: $("btn-replace-current"),
    btnReplaceAll: $("btn-replace-all"),

    // Catalog grid view
    catalogList: $("catalog-list"),

    // Tabbed layout view
    fileTabs: $("file-tabs"),
    tabSourceText: $("tab-source-text"),
    tabSourceNotesBox: $("tab-source-notes-box"),
    tabTargetEditor: $("tab-target-editor"),
    tabEntryCounter: $("tab-entry-counter"),
    tabPrevEntry: $("tab-prev-entry"),
    tabNextEntry: $("tab-next-entry"),

    // Status bar indicators
    statusFormatText: $("status-format-text"),
    progressBar: $("progress-bar"),
    progressFill: $("progress-fill"),
    statusEntryInfo: $("status-entry-info"),

    // Appearance Modal
    aboutVersionText: $("about-version-text"),
    appearanceModal: $("appearance-modal"),
    btnCloseAppearance: $("btn-close-appearance"),
    btnAppearanceDone: $("btn-appearance-done"),

    // Rename Target Modal
    renameTargetModal: $("rename-target-modal"),
    inputTargetFilename: $("input-target-filename"),
    renameTargetStatusNotice: $("rename-target-status-notice"),
    renameNoticeIcon: $("rename-notice-icon"),
    renameNoticeText: $("rename-notice-text"),
    btnCloseRenameModal: $("btn-close-rename-modal"),
    btnCancelRename: $("btn-cancel-rename"),
    btnConfirmRename: $("btn-confirm-rename"),

    // Settings Modal
    settingsModal: $("settings-modal"),
    btnCloseSettings: $("btn-close-settings"),
    btnCancelSettings: $("btn-cancel-settings"),
    btnApplySettings: $("btn-apply-settings"),
    btnSaveSettings: $("btn-save-settings"),
    btnCaptureBounds: $("btn-capture-bounds"),
    btnToggleKeyVisibility: $("btn-toggle-key-visibility"),
    settingsFeedback: $("settings-feedback"),
    settingLang: $("setting-lang"),
    btnOpenLocalesDir: $("btn-open-locales-dir"),
    settingDefaultSourceLang: $("setting-default-source-lang"),
    settingDefaultTargetLang: $("setting-default-target-lang"),
    settingRecentMax: $("setting-recent-max"),
    settingsRecentList: $("settings-recent-list"),
    settingAppMode: $("setting-app-mode"),
    btnClearRecentSettings: $("btn-clear-recent-settings"),
    settingCompileMo: $("setting-compile-mo"),
    settingHuDictUpdateMode: $("setting-hu-dict-update-mode"),
    settingHuDictUpdateUrl: $("setting-hu-dict-update-url"),
    btnHuDictCheckNowSettings: $("btn-hu-dict-check-now-settings"),
    huDictUpdateStatus: $("hu-dict-update-status"),
    settingTmInstalled: $("setting-tm-installed"),
    settingTmCustomEnabled: $("setting-tm-custom-enabled"),
    settingTmCustomDir: $("setting-tm-custom-dir"),
    btnBrowseTmDir: $("btn-browse-tm-dir"),
    btnRebuildLocalTm: $("btn-rebuild-local-tm"),
    localTmStatus: $("local-tm-status"),

    // Hungarian external dictionary drawer & toggle
    btnHuDictionary: $("btn-hu-dictionary"),
    huDictBtnCount: $("hu-dict-btn-count"),
    huDictionaryDrawer: $("hu-dictionary-drawer"),
    huDictMatchBadge: $("hu-dict-match-badge"),
    huDictFileInfo: $("hu-dict-file-info"),
    huDictSearch: $("hu-dict-search"),
    btnHuDictAll: $("btn-hu-dict-all"),
    btnHuDictUpdate: $("btn-hu-dict-update"),
    btnHuDictOpenDir: $("btn-hu-dict-open-dir"),
    btnHuDictReload: $("btn-hu-dict-reload"),
    btnHuDictClose: $("btn-hu-dict-close"),
    huDictBody: $("hu-dict-body"),
    settingTranslatorName: $("setting-translator-name"),
    settingTranslatorEmail: $("setting-translator-email"),
    settingTranslatorOrg: $("setting-translator-org"),
    aiProvidersList: $("ai-providers-list"),
    offlineModelsList: $("offline-models-list"),
    crowdinProjectsList: $("crowdin-projects-list"),
    btnAddCrowdinProject: $("btn-add-crowdin-project"),
    weblateProjectsList: $("weblate-projects-list"),
    btnAddWeblateProject: $("btn-add-weblate-project"),
    syncModal: $("sync-modal"),
    syncTitle: $("sync-title"),
    btnCloseSync: $("btn-close-sync"),
    syncPlatformSelect: $("sync-platform-select"),
    syncProjectSelect: $("sync-project-select"),
    syncTargetLang: $("sync-target-lang"),
    btnSyncRefresh: $("btn-sync-refresh"),
    syncRemoteList: $("sync-remote-list"),
    syncStatusMsg: $("sync-status-msg"),
    btnSyncPush: $("btn-sync-push"),
    btnSyncPull: $("btn-sync-pull"),
    settingFontFamily: $("setting-font-family"),
    boundX0: $("bound-x0"),
    boundY0: $("bound-y0"),
    boundX1: $("bound-x1"),
    boundY1: $("bound-y1"),

    // Spell-checker elements
    targetSpellcheckPill: $("target-spellcheck-pill"),
    spellcheckSidebarCard: $("spellcheck-sidebar-card"),
    spellcheckSidebarCount: $("spellcheck-sidebar-count"),
    spellcheckSidebarEngine: $("spellcheck-sidebar-engine"),
    spellcheckSidebarBody: $("spellcheck-sidebar-body"),

    // Settings Modal Spellcheck elements
    settingSpellcheckEnabled: $("setting-spellcheck-enabled"),
    settingSpellcheckEngine: $("setting-spellcheck-engine"),
    spellcheckEngineStatus: $("spellcheck-engine-status"),
    settingSpellcheckLangMode: $("setting-spellcheck-lang-mode"),
    spellcheckFixedLangGroup: $("spellcheck-fixed-lang-group"),
    settingSpellcheckFixedLang: $("setting-spellcheck-fixed-lang"),
    spellcheckCustomDictGroup: $("spellcheck-custom-dict-group"),
    settingSpellcheckDictPath: $("setting-spellcheck-dict-path"),
    spellcheckLtUrlGroup: $("spellcheck-lt-url-group"),
    settingSpellcheckLtUrl: $("setting-spellcheck-lt-url"),
    settingUserDictInput: $("setting-user-dict-input"),
    btnAddUserDictWord: $("btn-add-user-dict-word"),
    userDictChips: $("user-dict-chips"),

    // About Modal
    aboutModal: $("about-modal"),
    btnCloseAbout: $("btn-close-about"),
    btnAboutDone: $("btn-about-done"),

    // Layout view containers
    layoutViews: {
        sidebyside: $("layout-sidebyside-view"),
        catalog: $("layout-catalog-view"),
        tabs: $("layout-tabs-view"),
    },
};

// File Operations

/**
 * Returns supported file extension filters for file open/save dialogs.
 */
function getDialogFilters() {
    return [
        {
            name: t("dialog.translationFiles"),
            extensions: [
                "json",
                "po",
                "pot",
                "mo",
                "md",
                "markdown",
                "rst",
                "adoc",
                "asc",
                "asciidoc",
                "ini",
                "cfg",
                "conf",
                "rc",
                "resx",
                "properties",
                "ts",
                "xml",
            ],
        },
        { name: t("dialog.jsonFiles"), extensions: ["json"] },
        { name: t("dialog.poFiles"), extensions: ["po", "pot", "mo"] },
        { name: t("dialog.markdownFiles"), extensions: ["md", "markdown"] },
        { name: t("dialog.rstFiles"), extensions: ["rst"] },
        {
            name: t("dialog.asciidocFiles"),
            extensions: ["adoc", "asc", "asciidoc"],
        },
        { name: t("dialog.iniFiles"), extensions: ["ini", "cfg", "conf"] },
        { name: t("dialog.rcFiles"), extensions: ["rc"] },
        { name: t("dialog.resxFiles"), extensions: ["resx"] },
        { name: t("dialog.propertiesFiles"), extensions: ["properties"] },
        { name: t("dialog.tsFiles"), extensions: ["ts"] },
        { name: t("dialog.xmlFiles"), extensions: ["xml"] },
        { name: t("dialog.allFiles"), extensions: ["*"] },
    ];
}

/**
 * Opens a translation file by absolute file path, loads it into the editor,
 * and updates application recent files history.
 *
 * @param {string} filePath - Path to file to open
 * @returns {Promise<void>}
 */
async function openFileByPath(filePath) {
    try {
        const file = await invoke("open_file", { path: filePath });
        await loadAppSettings();
        renderRecentFiles();
        loadFile(file);
    } catch (err) {
        console.error("Failed to open file:", err);
        alert(`Hiba a fájl megnyitása során: ${err}`);
    }
}

/**
 * Prompts the user with a native file picker to open a translation file.
 * Invokes the Tauri backend `open_file` command upon selection.
 *
 * @returns {Promise<void>}
 */
async function openFile() {
    try {
        const selected = await openDialog({
            multiple: false,
            filters: getDialogFilters(),
        });

        if (!selected) return;

        const filePath =
            typeof selected === "string" ? selected : selected.path;
        await openFileByPath(filePath);
    } catch (err) {
        console.error("Failed to open file:", err);
    }
}

/**
 * Loads a parsed translation file into application state and updates UI.
 *
 * @param {any} file - File payload returned from backend
 */
function updateLoadedFileHeader(file) {
    if (file.is_template && file.target_path) {
        const srcName = (file.source_path || file.path).split(/[\\/]/).pop();
        const tgtName = file.target_path.split(/[\\/]/).pop();
        dom.currentFileName.textContent = srcName;
        dom.currentFileName.title = `${file.source_path || file.path} ➔ ${file.target_path}`;
        updateTargetStatusHeader(tgtName, Boolean(file.target_exists));
        return;
    }

    const fileName = file.path.split(/[\\/]/).pop();
    dom.currentFileName.textContent = fileName;
    dom.currentFileName.title = file.path;
    dom.targetFileContainer?.classList.add("hidden");
}

function updateTargetStatusHeader(tgtName, targetExists) {
    if (!dom.targetFileContainer) return;
    dom.targetFileContainer.classList.remove("hidden");
    if (dom.targetFileName) dom.targetFileName.textContent = tgtName;
    if (!dom.targetStatusBadge) return;

    if (targetExists) {
        dom.targetStatusBadge.textContent =
            t("target.statusExisting") || "Létező";
        dom.targetStatusBadge.className = "target-status-badge existing";
    } else {
        dom.targetStatusBadge.textContent = t("target.statusNew") || "Új";
        dom.targetStatusBadge.className = "target-status-badge new";
    }
}

function enableEditorActionsForFile(file) {
    if (dom.btnSave) dom.btnSave.disabled = false;
    if (dom.btnCloseFile) dom.btnCloseFile.disabled = false;
    if (dom.menuItemSave) dom.menuItemSave.disabled = false;
    if (dom.menuItemSaveAs) dom.menuItemSaveAs.disabled = false;
    if (dom.menuItemClose) dom.menuItemClose.disabled = false;
    if (dom.menuItemCompileMo) {
        dom.menuItemCompileMo.disabled =
            file.format !== "po" || file.path.endsWith(".pot");
    }
    if (dom.menuItemUpdatePot) {
        dom.menuItemUpdatePot.disabled = file.format !== "po";
    }
    if (dom.menuItemReplace) {
        dom.menuItemReplace.disabled = false;
    }
}

function loadFile(file) {
    state.currentFile = file;
    state.allEntries = file.entries || [];
    state.selectedEntryId = null;
    state.filter = "all";
    state.searchQuery = "";
    state.tabEntryIndex = 0;

    dom.welcomeScreen.classList.add("hidden");
    dom.editorArea.classList.remove("hidden");

    updateLoadedFileHeader(file);

    const formatKey = `formats.${file.format}`;
    const formatName = t(formatKey);
    dom.statusFormatText.textContent =
        formatName !== formatKey ? formatName : file.format;

    const srcLang = (
        file.source_lang ||
        state.settings.default_source_lang ||
        "en"
    ).toLowerCase();
    const tgtLang = (
        file.target_lang ||
        state.settings.default_target_lang ||
        "hu"
    ).toLowerCase();

    dom.sourceLang.textContent = srcLang.toUpperCase();
    dom.targetLang.textContent = tgtLang.toUpperCase();

    if (dom.selectSourceLang) dom.selectSourceLang.value = srcLang;
    if (dom.selectTargetLang) dom.selectTargetLang.value = tgtLang;

    enableEditorActionsForFile(file);

    document
        .querySelectorAll(".filter-btn")
        .forEach((btn) => btn.classList.remove("active"));
    $("filter-all")?.classList.add("active");
    dom.searchInput.value = "";

    updateDirtyState(file.is_dirty);
    applyFilter();
    void updateStats();

    if (state.visibleEntries.length > 0) {
        selectEntry(state.visibleEntries[0].id);
    } else {
        renderSuggestions([]);
    }
    void updateHuDictionaryAvailability(file);
}

/**
 * Closes currently open file, resetting state and returning to welcome/start screen.
 *
 * @returns {Promise<void>}
 */
async function closeCurrentFile() {
    if (!state.currentFile) return;

    if (state.currentFile.is_dirty) {
        const confirmMsg = t("dialog.confirmClose");
        if (!window.confirm(confirmMsg)) {
            return;
        }
    }

    try {
        await invoke("close_file", { path: state.currentFile.path });
    } catch (err) {
        console.warn("Notice while closing file:", err);
    }

    // Reset state
    state.currentFile = null;
    state.allEntries = [];
    state.visibleEntries = [];
    state.selectedEntryId = null;

    // Transition UI back to start screen
    dom.editorArea.classList.add("hidden");
    dom.welcomeScreen.classList.remove("hidden");
    if (dom.btnSave) dom.btnSave.disabled = true;
    if (dom.btnCloseFile) dom.btnCloseFile.disabled = true;
    if (dom.menuItemSave) dom.menuItemSave.disabled = true;
    if (dom.menuItemSaveAs) dom.menuItemSaveAs.disabled = true;
    if (dom.menuItemClose) dom.menuItemClose.disabled = true;
    if (dom.menuItemCompileMo) dom.menuItemCompileMo.disabled = true;
    if (dom.menuItemUpdatePot) dom.menuItemUpdatePot.disabled = true;
    if (dom.menuItemReplace) dom.menuItemReplace.disabled = true;
    dom.pluralSourceBox?.classList.add("hidden");
    dom.pluralTabsBar?.classList.add("hidden");
    renderEntryNotes(null);
    void updateHuDictionaryAvailability(null);
    dom.currentFileName.textContent = t("titlebar.noFile");
    dom.currentFileName.title = "";
    if (dom.targetFileContainer) {
        dom.targetFileContainer.classList.add("hidden");
    }
    dom.statusFormatText.textContent = "—";
    dom.sourceLang.textContent = "";
    dom.targetLang.textContent = "";
    dom.sourceText.textContent = "";
    dom.targetEditor.value = "";
    dom.searchInput.value = "";

    updateDirtyState(false);
    dom.statsBadge.classList.add("hidden");
    dom.statusEntryInfo.textContent = "";
    renderSuggestions([]);
    renderRecentFiles();
    renderSpellCheckResults([], state.settings.spellcheck_engine, "hu");
}

/**
 * Saves current modifications back to disk using the active file path.
 * If file was a template (e.g. en.json, .pot), saves to target path (e.g. hu.json, hu.po).
 *
 * @returns {Promise<void>}
 */
async function saveFile() {
    if (!state.currentFile) return;
    try {
        const oldPath = state.currentFile.path;
        const savedPath = await invoke("save_file", {
            path: state.currentFile.path,
        });
        state.currentFile.path = savedPath;
        state.currentFile.is_dirty = false;
        state.currentFile.is_template = false;
        updateDirtyState(false);

        const fileName = savedPath.split(/[\\/]/).pop();
        dom.currentFileName.textContent = fileName;
        dom.currentFileName.title = savedPath;
        if (dom.targetFileContainer) {
            dom.targetFileContainer.classList.add("hidden");
        }

        if (dom.menuItemCompileMo) {
            dom.menuItemCompileMo.disabled =
                state.currentFile.format !== "po" || savedPath.endsWith(".pot");
        }

        if (dom.statusEntryInfo) {
            if (oldPath !== savedPath) {
                const srcName = oldPath.split(/[\\/]/).pop();
                dom.statusEntryInfo.textContent = `Mentve: ${fileName} (${srcName} érintetlen)`;
            } else {
                dom.statusEntryInfo.textContent = `Mentve: ${fileName}`;
            }
        }
    } catch (err) {
        console.error("Failed to save:", err);
        alert(`Hiba a mentés során: ${err}`);
    }
}

/**
 * Prompts the user for a new file path and saves current translations under that path.
 *
 * @returns {Promise<void>}
 */
async function saveFileAs() {
    if (!state.currentFile) return;
    try {
        const selected = await saveDialog({
            filters: getDialogFilters(),
        });

        if (!selected) return;

        const newPath = typeof selected === "string" ? selected : selected.path;
        const savedPath = await invoke("save_file_as", {
            oldPath: state.currentFile.path,
            newPath: newPath,
        });

        state.currentFile.path = savedPath;
        state.currentFile.is_template = false;
        state.currentFile.is_dirty = false;
        updateDirtyState(false);

        const fileName = savedPath.split(/[\\/]/).pop();
        dom.currentFileName.textContent = fileName;
        dom.currentFileName.title = savedPath;
        if (dom.targetFileContainer) {
            dom.targetFileContainer.classList.add("hidden");
        }

        if (dom.menuItemCompileMo) {
            dom.menuItemCompileMo.disabled =
                state.currentFile.format !== "po" || savedPath.endsWith(".pot");
        }
    } catch (err) {
        console.error("Failed to save as:", err);
        alert(`Hiba a mentés során: ${err}`);
    }
}

/**
 * Compiles the currently open PO file into a binary .mo catalog.
 *
 * @returns {Promise<void>}
 */
async function compileMoFile() {
    closeAllMenus();
    if (state.currentFile?.format !== "po") return;
    try {
        const moPath = await invoke("compile_mo_file", {
            path: state.currentFile.path,
        });
        const moName = moPath.split(/[\\/]/).pop();
        alert(t("dialog.moCompiled", { path: moName || moPath }));
    } catch (err) {
        console.error("Failed to compile MO file:", err);
        alert(`Hiba a .mo fájl készítése során: ${err}`);
    }
}

// Entry Selection and Updating

/**
 * Activates and displays a selected translation entry in all layout panels.
 *
 * @param {string} entryId - The entry identifier to select
 */
function selectEntry(entryId) {
    state.selectedEntryId = entryId;
    state.activePluralIndex = 0;
    const entry = state.allEntries.find((e) => e.id === entryId);
    if (!entry) return;

    // Update side-by-side editor panels
    dom.sourceText.textContent = entry.source;
    renderPluralEditorControls(entry);
    const initialTarget = getActivePluralTargetText(entry);
    dom.targetEditor.value = initialTarget;

    // Update tabbed editor panels
    dom.tabSourceText.textContent = entry.source;
    dom.tabTargetEditor.value = initialTarget;

    // Update tab entry counter
    const idx = state.visibleEntries.findIndex((e) => e.id === entryId);
    state.tabEntryIndex = Math.max(0, idx);
    dom.tabEntryCounter.textContent = `${state.tabEntryIndex + 1} / ${state.visibleEntries.length}`;

    // Update status bar key display with localized prefix
    dom.statusEntryInfo.textContent = t("statusbar.keyPrefix", {
        key: entry.key,
    });

    // Highlight row in sidebar entry list
    document.querySelectorAll(".entry-item").forEach((el) => {
        el.classList.toggle("selected", el.dataset.id === entryId);
    });

    // Highlight row in catalog grid
    document.querySelectorAll(".catalog-row").forEach((el) => {
        el.classList.toggle("selected", el.dataset.id === entryId);
    });

    // Smoothly scroll active item into view within sidebar
    const selectedEl = document.querySelector(
        `.entry-item[data-id="${entryId}"]`,
    );
    if (selectedEl) {
        selectedEl.scrollIntoView({ block: "nearest", behavior: "smooth" });
    }

    // Refresh translation knowledge, QA, Hungarian dictionary & spellcheck
    renderEntryNotes(entry);
    renderHuDictionaryPanel(entry);
    updateKnowledgeSuggestions(entry);
    runQaValidation(entry, initialTarget);
    void triggerSpellCheck(initialTarget);
}

/**
 * Renders entry metadata (context, source location, and translator/extracted comments)
 * into the source panels and the knowledge sidebar card.
 *
 * @param {object|null} entry - The selected translation entry, or null to clear
 */
function renderEntryNotes(entry) {
    const containers = [
        { el: dom.sourceNotesBox, wrapper: dom.sourceNotesBox },
        { el: dom.tabSourceNotesBox, wrapper: dom.tabSourceNotesBox },
        { el: dom.notesSidebarBody, wrapper: dom.notesSidebarCard },
    ];

    const hasContext = Boolean(entry?.context && entry.context.trim());
    const hasLocation = Boolean(entry?.location && entry.location.trim());
    const hasComment = Boolean(entry?.comment && entry.comment.trim());

    if (!entry || (!hasContext && !hasLocation && !hasComment)) {
        for (const { el, wrapper } of containers) {
            if (el) el.innerHTML = "";
            wrapper?.classList.add("hidden");
        }
        return;
    }

    const parts = [];
    if (hasContext) {
        parts.push(
            `<div class="entry-note-row"><span class="entry-note-label">${escapeHtml(t("editor.entryContext"))}:</span> <span class="entry-note-badge">${escapeHtml(entry.context.trim())}</span></div>`,
        );
    }
    if (hasLocation) {
        parts.push(
            `<div class="entry-note-row"><span class="entry-note-label">${escapeHtml(t("editor.entryLocation"))}:</span> <span class="entry-note-mono">${escapeHtml(entry.location.trim())}</span></div>`,
        );
    }
    if (hasComment) {
        parts.push(
            `<div class="entry-note-row entry-note-comment-row"><span class="entry-note-label">${escapeHtml(t("editor.entryComment"))}:</span><div class="entry-note-comment">${escapeHtml(entry.comment.trim())}</div></div>`,
        );
    }

    const html = parts.join("");
    for (const { el, wrapper } of containers) {
        if (el) el.innerHTML = html;
        wrapper?.classList.remove("hidden");
    }
}

/**
 * Updates an entry's target translation and optional status via backend IPC.
 *
 * @param {string} entryId - ID of translation entry being modified
 * @param {string} target - New translation text
 * @param {string|null} [status=null] - Optional status override (e.g. 'reviewed' or 'fuzzy')
 * @returns {Promise<void>}
 */
async function updateEntryTarget(entryId, target, status = null) {
    if (!state.currentFile) return;

    const existing = state.allEntries.find((e) => e.id === entryId);
    try {
        let updated;
        if (existing?.plural_source) {
            const forms = getNormalizedPluralArray(existing);
            forms[state.activePluralIndex] = target;
            updated = await invoke("update_entry_plurals", {
                filePath: state.currentFile.path,
                entryId,
                pluralTargets: forms,
                status,
            });
        } else {
            updated = await invoke("update_entry", {
                filePath: state.currentFile.path,
                entryId,
                target,
                status,
            });
        }

        // Reflect updated entry in local memory
        const idx = state.allEntries.findIndex((e) => e.id === entryId);
        if (idx >= 0) {
            state.allEntries[idx] = updated;
        }

        // Mark file dirty and recalculate progress statistics
        state.currentFile.is_dirty = true;
        updateDirtyState(true);
        await updateStats();
        refreshEntryInList(entryId);
    } catch (err) {
        console.error("Failed to update entry:", err);
    }
}

/**
 * Selectively updates status dot classes in existing DOM nodes
 * without triggering an expensive full re-render.
 *
 * @param {string} entryId - The entry identifier to refresh
 */
function refreshEntryInList(entryId) {
    const entry = state.allEntries.find((e) => e.id === entryId);
    if (!entry) return;

    // Refresh sidebar indicator dot
    const sidebarItem = document.querySelector(
        `.entry-item[data-id="${entryId}"]`,
    );
    if (sidebarItem) {
        const dot = sidebarItem.querySelector(".entry-status-dot");
        if (dot) {
            dot.className = `entry-status-dot ${entry.status}`;
        }
    }

    // Refresh catalog indicator dot and text input
    const catalogItem = document.querySelector(
        `.catalog-row[data-id="${entryId}"]`,
    );
    if (catalogItem) {
        const dot = catalogItem.querySelector(".entry-status-dot");
        if (dot) {
            dot.className = `entry-status-dot ${entry.status}`;
        }
        const input = catalogItem.querySelector(".catalog-target-input");
        if (input && input.value !== entry.target) {
            input.value = entry.target;
        }
    }
}

// Filter and Search

/**
 * Applies current status filter and text search query to all entries,
 * then triggers UI re-rendering.
 */
function applyFilter() {
    let entries = state.allEntries;

    // Filter by status category
    if (state.filter !== "all") {
        entries = entries.filter((e) => e.status === state.filter);
    }

    // Filter by search query
    if (state.searchQuery.trim()) {
        const q = state.searchQuery.toLowerCase();
        entries = entries.filter(
            (e) =>
                e.key.toLowerCase().includes(q) ||
                e.source.toLowerCase().includes(q) ||
                e.target.toLowerCase().includes(q),
        );
    }

    state.visibleEntries = entries;
    dom.visibleCount.textContent = entries.length;
    renderEntryList();
    renderCatalog();

    // Preserve active selection if still visible, otherwise select first item
    if (state.selectedEntryId) {
        const stillExists = entries.some((e) => e.id === state.selectedEntryId);
        if (!stillExists && entries.length > 0) {
            selectEntry(entries[0].id);
        }
    } else if (entries.length > 0) {
        selectEntry(entries[0].id);
    }
}

// Rendering

/**
 * Renders the virtual entry list in the left sidebar.
 */
function renderEntryList() {
    const fragment = document.createDocumentFragment();

    for (const entry of state.visibleEntries) {
        const el = document.createElement("div");
        el.className = `entry-item${entry.id === state.selectedEntryId ? " selected" : ""}`;
        el.dataset.id = entry.id;
        el.setAttribute("role", "option");
        el.setAttribute("tabindex", "0");

        const hasComment = Boolean(entry.comment && entry.comment.trim());
        const commentBadge = hasComment
            ? `<span class="entry-comment-badge" title="${escapeHtml(entry.comment.trim())}">💬</span>`
            : "";

        el.innerHTML = `
            <div class="entry-status-dot ${entry.status}"></div>
            <div class="entry-info">
                <div class="entry-key-row">
                    <div class="entry-key">${escapeHtml(entry.key)}</div>
                    ${commentBadge}
                </div>
                <div class="entry-preview">${escapeHtml(truncate(entry.source, 80))}</div>
            </div>
        `;

        // Select entry on click
        el.addEventListener("click", () => selectEntry(entry.id));

        // Keyboard accessibility: Enter or Space activates entry
        el.addEventListener("keydown", (e) => {
            if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                selectEntry(entry.id);
            }
        });

        fragment.appendChild(el);
    }

    dom.entryList.innerHTML = "";
    dom.entryList.appendChild(fragment);
}

/**
 * Renders the table-style catalog grid view with inline editing capabilities.
 */
function renderCatalog() {
    const fragment = document.createDocumentFragment();

    for (const entry of state.visibleEntries) {
        const row = document.createElement("div");
        row.className = `catalog-row${entry.id === state.selectedEntryId ? " selected" : ""}`;
        row.dataset.id = entry.id;
        row.setAttribute("role", "row");

        row.innerHTML = `
            <div class="catalog-status">
                <div class="entry-status-dot ${entry.status}"></div>
            </div>
            <div class="catalog-key" title="${escapeHtml(entry.key)}">${escapeHtml(entry.key)}</div>
            <div class="catalog-source">${escapeHtml(entry.source)}</div>
            <div class="catalog-target-cell">
                <textarea class="catalog-target-input" data-entry-id="${entry.id}" rows="1" aria-label="${t("catalog.translation")}">${escapeHtml(entry.target)}</textarea>
            </div>
        `;

        // Click row to select
        row.addEventListener("click", (e) => {
            if (e.target.tagName !== "TEXTAREA") {
                selectEntry(entry.id);
            }
        });

        // Handle inline translation edits with debounced persistence
        const textarea = row.querySelector(".catalog-target-input");
        textarea.addEventListener("input", () => {
            clearTimeout(state.saveDebounce);
            state.saveDebounce = setTimeout(() => {
                void updateEntryTarget(entry.id, textarea.value);
                if (state.selectedEntryId === entry.id) {
                    dom.targetEditor.value = textarea.value;
                }
            }, 400);
        });

        fragment.appendChild(row);
    }

    dom.catalogList.innerHTML = "";
    dom.catalogList.appendChild(fragment);
}

/**
 * Updates the tab header strip in tabbed layout view.
 */
function renderTabs() {
    if (!state.currentFile) return;

    dom.fileTabs.innerHTML = "";
    const tab = document.createElement("button");
    tab.className = "file-tab active";
    const name = state.currentFile.path.split(/[\\/]/).pop();
    tab.innerHTML = `
        <span>${escapeHtml(name)}</span>
        <span class="file-tab-close" title="Close">×</span>
    `;

    // Handle close button inside tab
    tab.querySelector(".file-tab-close").addEventListener(
        "click",
        async (e) => {
            e.stopPropagation();
            await closeCurrentFile();
        },
    );

    dom.fileTabs.appendChild(tab);
}

// Poedit-Style Translation Knowledge and Memory

/**
 * Calculates string similarity ratio between 0.0 and 1.0 (Levenshtein + Token Overlap).
 *
 * @param {string} s1 - First string
 * @param {string} s2 - Second string
 * @returns {number} Similarity ratio from 0.0 to 1.0
 */
function computeLevenshteinScore(a, b) {
    const m = a.length;
    const n = b.length;
    if (m === 0) return n === 0 ? 1 : 0;
    if (n === 0) return 0;

    const matrix = Array.from({ length: m + 1 }, () =>
        new Array(n + 1).fill(0),
    );
    for (let i = 0; i <= m; i++) matrix[i][0] = i;
    for (let j = 0; j <= n; j++) matrix[0][j] = j;

    for (let i = 1; i <= m; i++) {
        for (let j = 1; j <= n; j++) {
            const cost = a[i - 1] === b[j - 1] ? 0 : 1;
            matrix[i][j] = Math.min(
                matrix[i - 1][j] + 1,
                matrix[i][j - 1] + 1,
                matrix[i - 1][j - 1] + cost,
            );
        }
    }
    const maxLen = Math.max(m, n);
    return maxLen > 0 ? 1 - matrix[m][n] / maxLen : 0;
}

function calculateSimilarity(s1, s2) {
    if (!s1 || !s2) return 0;
    const a = s1.trim().toLowerCase();
    const b = s2.trim().toLowerCase();
    if (a === b) return 1.0;

    const tokensA = new Set(a.split(/\s+/));
    const tokensB = new Set(b.split(/\s+/));
    let intersection = 0;
    for (const tok of tokensA) {
        if (tokensB.has(tok)) intersection++;
    }
    const union = new Set([...tokensA, ...tokensB]).size;
    const tokenScore = union > 0 ? intersection / union : 0;
    const charScore = computeLevenshteinScore(a, b);

    return tokenScore * 0.5 + charScore * 0.5;
}

/**
 * Finds and updates translation suggestions for the active entry.
 *
 * @param {any} entry - The active TranslationEntry
 */
function collectLoadedEntrySuggestions(
    sourceText,
    sourceLower,
    currentTarget,
    seenTargets,
    suggestions,
) {
    for (const item of state.allEntries) {
        const targetClean = item?.target?.trim();
        if (
            !targetClean ||
            targetClean === currentTarget ||
            seenTargets.has(targetClean)
        ) {
            continue;
        }
        const itemSourceClean = item.source.trim();
        if (itemSourceClean.toLowerCase() === sourceLower) {
            seenTargets.add(targetClean);
            suggestions.push({
                type: "exact",
                matchPercent: 100,
                source: itemSourceClean,
                target: targetClean,
                label: t("knowledge.exactMatch"),
            });
            continue;
        }
        const similarity = calculateSimilarity(sourceText, itemSourceClean);
        if (similarity >= 0.6) {
            seenTargets.add(targetClean);
            const pct = Math.round(similarity * 100);
            suggestions.push({
                type: "similar",
                matchPercent: pct,
                source: itemSourceClean,
                target: targetClean,
                label: t("knowledge.similarMatch", { percent: pct }),
            });
        }
    }
}

function collectGlossarySuggestions(
    sourceLower,
    currentTarget,
    seenTargets,
    suggestions,
) {
    for (const g of BUILTIN_GLOSSARY) {
        if (seenTargets.has(g.hu) || seenTargets.has(g.en)) continue;
        const matchToHu =
            g.en.toLowerCase() === sourceLower && g.hu !== currentTarget;
        const matchToEn =
            g.hu.toLowerCase() === sourceLower && g.en !== currentTarget;
        if (matchToHu) {
            seenTargets.add(g.hu);
            suggestions.push({
                type: "glossary",
                matchPercent: 95,
                source: g.en,
                target: g.hu,
                label: t("knowledge.glossaryMatch"),
            });
        } else if (matchToEn) {
            seenTargets.add(g.en);
            suggestions.push({
                type: "glossary",
                matchPercent: 95,
                source: g.hu,
                target: g.en,
                label: t("knowledge.glossaryMatch"),
            });
        }
    }
}

function updateKnowledgeSuggestions(entry) {
    if (!entry?.source?.trim()) {
        renderSuggestions([]);
        return;
    }

    const sourceText = entry.source.trim();
    const sourceLower = sourceText.toLowerCase();
    const currentTarget = (entry.target || "").trim();
    const suggestions = [];
    const seenTargets = new Set();

    collectLoadedEntrySuggestions(
        sourceText,
        sourceLower,
        currentTarget,
        seenTargets,
        suggestions,
    );
    collectGlossarySuggestions(
        sourceLower,
        currentTarget,
        seenTargets,
        suggestions,
    );

    suggestions.sort((a, b) => b.matchPercent - a.matchPercent);
    const topSuggestions = suggestions.slice(0, 6);
    state.currentSuggestions = topSuggestions;
    renderSuggestions(topSuggestions);

    // Query local PO/MO translation memory (installed apps & custom folder) if enabled
    if (
        state.settings.local_tm_installed_enabled ||
        state.settings.local_tm_custom_dir_enabled
    ) {
        const tgtLang = getActiveTargetLanguage();
        void queryAndMergeLocalTm(entry.id, sourceText, tgtLang, suggestions);
    }
}

async function queryAndMergeLocalTm(
    entryId,
    sourceText,
    targetLang,
    baseSuggestions,
) {
    try {
        const tmMatches = await invoke("query_local_tm", {
            source: sourceText,
            targetLang,
            limit: 6,
        });
        if (!Array.isArray(tmMatches) || tmMatches.length === 0) return;
        if (state.selectedEntryId !== entryId) return;

        const merged = [...baseSuggestions];
        const seen = new Set(merged.map((s) => (s.target || "").trim()));

        for (const m of tmMatches) {
            const tgt = (m.target || "").trim();
            if (!tgt || seen.has(tgt)) continue;
            seen.add(tgt);
            const icon = m.source_kind === "installed" ? "📦" : "📁";
            merged.push({
                type: m.similarity === 100 ? "exact" : "similar",
                matchPercent: m.similarity,
                source: m.source,
                target: tgt,
                label:
                    m.similarity === 100
                        ? t("knowledge.exactMatch")
                        : t("knowledge.similarMatch", {
                              percent: m.similarity,
                          }),
                origin: `${icon} ${m.origin}`,
            });
        }

        merged.sort((a, b) => b.matchPercent - a.matchPercent);
        const top = merged.slice(0, 8);
        state.currentSuggestions = top;
        renderSuggestions(top);
    } catch (err) {
        console.debug("Local TM query failed:", err);
    }
}

/**
 * Renders the suggestion cards inside the knowledge sidebar.
 *
 * @param {Array<any>} suggestions - Array of suggestion objects
 */
function renderSuggestions(suggestions) {
    if (!dom.suggestionsList) return;

    if (dom.knowledgeCount) {
        dom.knowledgeCount.textContent = suggestions.length;
    }

    if (suggestions.length === 0) {
        dom.suggestionsList.innerHTML = `
            <div class="no-suggestions-state">
                <svg width="32" height="32" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">
                    <circle cx="12" cy="12" r="10"/>
                    <line x1="12" y1="16" x2="12" y2="12"/>
                    <line x1="12" y1="8" x2="12.01" y2="8"/>
                </svg>
                <p class="no-suggestions-msg" data-i18n="knowledge.noSuggestions">${t("knowledge.noSuggestions")}</p>
                <p class="no-suggestions-sub" data-i18n="knowledge.noSuggestionsHint">${t("knowledge.noSuggestionsHint")}</p>
            </div>
        `;
        return;
    }

    const fragment = document.createDocumentFragment();

    suggestions.forEach((item, index) => {
        const card = document.createElement("div");
        card.className = "suggestion-card";
        const shortcutNum = index + 1;
        const shortcutHint = shortcutNum <= 5 ? `Ctrl+${shortcutNum}` : "";

        card.innerHTML = `
            <div class="suggestion-header">
                <span class="suggestion-match-badge ${item.type}">${escapeHtml(item.label)}</span>
                ${shortcutHint ? `<span class="suggestion-shortcut">${shortcutHint}</span>` : ""}
            </div>
            ${item.origin ? `<div class="suggestion-origin">${escapeHtml(item.origin)}</div>` : ""}
            <div class="suggestion-source">${escapeHtml(truncate(item.source, 60))}</div>
            <div class="suggestion-target">${escapeHtml(item.target)}</div>
            <button class="suggestion-action-btn" type="button">
                <svg width="12" height="12" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5"><polyline points="20 6 9 17 4 12"/></svg>
                <span>${t("knowledge.useSuggestion")}</span>
            </button>
        `;

        card.addEventListener("click", () => {
            applySuggestion(item.target);
        });

        fragment.appendChild(card);
    });

    dom.suggestionsList.innerHTML = "";
    dom.suggestionsList.appendChild(fragment);
}

/**
 * Applies a chosen suggestion to the active target translation editor.
 *
 * @param {string} text - The translation suggestion to insert
 */
function applySuggestion(text) {
    if (!state.selectedEntryId) return;

    dom.targetEditor.value = text;
    dom.tabTargetEditor.value = text;
    void updateEntryTarget(state.selectedEntryId, text);
    void triggerSpellCheck(text);
    dom.targetEditor.focus();
}

// Window Appearance and Theming

const THEME_STORAGE_KEY = "TranslatorAPP_theme";
const FONTSIZE_STORAGE_KEY = "TranslatorAPP_fontsize";

/**
 * Initializes window appearance and loads persisted theme/font size preferences.
 */
function initAppearance() {
    const savedTheme = localStorage.getItem(THEME_STORAGE_KEY) || "dark";
    const savedFontSize = localStorage.getItem(FONTSIZE_STORAGE_KEY) || "14";
    applyTheme(savedTheme);
    applyFontSize(savedFontSize);
}

/**
 * Applies a color theme to the application window.
 *
 * @param {'dark'|'light'|'midnight'|'sepia'} theme - Theme identifier
 */
function applyTheme(theme) {
    document.documentElement.dataset.theme = theme;
    const isDark = theme === "dark" || theme === "midnight";
    document.documentElement.style.colorScheme = isDark ? "dark" : "light";
    try {
        localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch (err) {
        console.debug("Could not store theme:", err);
    }

    document.querySelectorAll(".theme-option").forEach((btn) => {
        btn.classList.toggle("active", btn.dataset.themeVal === theme);
    });
}

/**
 * Sets the editor font size in pixels.
 *
 * @param {string|number} size - Font size in px ('12', '14', '16', '18')
 */
function applyFontSize(size) {
    const validSizes = ["12", "14", "16", "18"];
    const sizeStr = validSizes.includes(String(size)) ? String(size) : "14";
    document.documentElement.dataset.fontsize = sizeStr;
    try {
        localStorage.setItem(FONTSIZE_STORAGE_KEY, sizeStr);
    } catch (err) {
        console.debug("Could not store font size:", err);
    }

    document.querySelectorAll(".fontsize-btn").forEach((btn) => {
        btn.classList.toggle("active", btn.dataset.sizeVal === sizeStr);
    });
}

function resolveFontStack(clean) {
    if (clean === "monospace") return "monospace";
    if (clean === "Inter")
        return `"Inter", -apple-system, BlinkMacSystemFont, system-ui, sans-serif`;
    return `"${clean}", "JetBrains Mono", "Fira Code", "Cascadia Code", monospace`;
}

/**
 * Sets the editor font family and updates CSS custom property.
 *
 * @param {string} family - Font family name
 */
function applyFontFamily(family) {
    const clean =
        typeof family === "string" && family.trim()
            ? family.trim()
            : "JetBrains Mono";
    document.documentElement.style.setProperty(
        "--font-mono",
        resolveFontStack(clean),
    );
}

function showModalSafely(dialogEl) {
    if (!dialogEl) return;
    dialogEl.classList.remove("hidden");
    if (typeof dialogEl.showModal === "function") {
        try {
            dialogEl.showModal();
        } catch (err) {
            console.debug("Dialog showModal skipped:", err);
        }
    }
}

function closeModalSafely(dialogEl) {
    if (!dialogEl) return;
    dialogEl.classList.add("hidden");
    if (typeof dialogEl.close === "function") {
        try {
            dialogEl.close();
        } catch (err) {
            console.debug("Dialog close skipped:", err);
        }
    }
}

/**
 * Opens the Appearance and Theming configuration modal.
 */
function openAppearanceModal() {
    showModalSafely(dom.appearanceModal);
}

/**
 * Closes the Appearance and Theming configuration modal.
 */
function closeAppearanceModal() {
    closeModalSafely(dom.appearanceModal);
}

// Menu Bar and Dropdown Actions

/**
 * Toggles a dropdown menu's visibility.
 *
 * @param {HTMLElement} menuEl - The dropdown menu container
 * @param {HTMLElement} btnEl - The button triggering the menu
 */
function toggleMenu(menuEl, btnEl) {
    if (!menuEl) return;
    const isCurrentlyOpen = !menuEl.classList.contains("hidden");
    closeAllMenus();
    if (!isCurrentlyOpen) {
        menuEl.classList.remove("hidden");
        if (btnEl) {
            btnEl.classList.add("active");
            btnEl.setAttribute("aria-expanded", "true");
        }
        state.activeMenu = menuEl;
    }
}

/**
 * Closes all open menu dropdowns.
 */
function closeAllMenus() {
    if (dom.dropdownAppMenu) {
        dom.dropdownAppMenu.classList.add("hidden");
    }
    if (dom.menuBtnApp) {
        dom.menuBtnApp.classList.remove("active");
        dom.menuBtnApp.setAttribute("aria-expanded", "false");
    }
    if (dom.dropdownFileMenu) {
        dom.dropdownFileMenu.classList.add("hidden");
    }
    if (dom.menuBtnFile) {
        dom.menuBtnFile.classList.remove("active");
        dom.menuBtnFile.setAttribute("aria-expanded", "false");
    }
    if (dom.dropdownRecentFiles) {
        dom.dropdownRecentFiles.classList.add("hidden");
    }
    state.activeMenu = null;
}

// Recent Files and Target Management

/**
 * Renders the recent files list in the File menu submenu and on the Welcome Screen.
 */
function createRecentDeleteBtn(filePath) {
    const delBtn = document.createElement("button");
    delBtn.type = "button";
    delBtn.className = "recent-item-del";
    delBtn.title =
        t("menu.removeHistoryItem") || "Eltávolítás az előzményekből";
    delBtn.textContent = "×";
    delBtn.addEventListener("click", async (e) => {
        e.stopPropagation();
        await removeRecentFile(filePath);
    });
    return delBtn;
}

function renderRecentMenuSubmenu(activeList) {
    if (!dom.dropdownRecentFiles) return;
    dom.dropdownRecentFiles.innerHTML = "";
    if (activeList.length === 0) {
        const empty = document.createElement("div");
        empty.className = "menu-empty-hint";
        empty.textContent = t("menu.noRecentFiles") || "Nincsenek előzmények";
        dom.dropdownRecentFiles.appendChild(empty);
        return;
    }

    activeList.forEach((filePath) => {
        const row = document.createElement("div");
        row.className = "recent-menu-row";
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "recent-menu-item";
        const baseName = filePath.split(/[\\/]/).pop();
        btn.innerHTML = `<span class="recent-item-name">${escapeHtml(baseName)}</span><span class="recent-item-path" title="${escapeHtml(filePath)}">${escapeHtml(filePath)}</span>`;
        btn.addEventListener("click", async (e) => {
            e.stopPropagation();
            closeAllMenus();
            await openFileByPath(filePath);
        });
        row.appendChild(btn);
        row.appendChild(createRecentDeleteBtn(filePath));
        dom.dropdownRecentFiles.appendChild(row);
    });

    const clearBtn = document.createElement("button");
    clearBtn.type = "button";
    clearBtn.className = "recent-menu-clear";
    clearBtn.innerHTML = `<span>🗑️</span> <span>${t("menu.clearHistory") || "Előzmények törlése"}</span>`;
    clearBtn.addEventListener("click", async (e) => {
        e.stopPropagation();
        await clearRecentFiles();
    });
    dom.dropdownRecentFiles.appendChild(clearBtn);
}

function renderWelcomeRecentSection(activeList) {
    if (!dom.welcomeRecentSection || !dom.welcomeRecentList) return;
    dom.welcomeRecentList.innerHTML = "";
    if (activeList.length === 0) {
        dom.welcomeRecentSection.classList.add("hidden");
        return;
    }
    dom.welcomeRecentSection.classList.remove("hidden");
    activeList.forEach((filePath) => {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className = "welcome-recent-item";
        const baseName = filePath.split(/[\\/]/).pop();
        btn.innerHTML = `
            <div class="welcome-recent-main">
                <span class="welcome-recent-name">${escapeHtml(baseName)}</span>
                <span class="welcome-recent-path" title="${escapeHtml(filePath)}">${escapeHtml(filePath)}</span>
            </div>
            <span class="welcome-recent-arrow">➔</span>
        `;
        btn.appendChild(createRecentDeleteBtn(filePath));
        btn.addEventListener("click", async () => {
            await openFileByPath(filePath);
        });
        dom.welcomeRecentList.appendChild(btn);
    });
}

function renderSettingsRecentSection(activeList) {
    if (!dom.settingsRecentList) return;
    dom.settingsRecentList.innerHTML = "";
    if (activeList.length === 0) {
        const empty = document.createElement("div");
        empty.className = "menu-empty-hint";
        empty.textContent = t("menu.noRecentFiles") || "Nincsenek előzmények";
        dom.settingsRecentList.appendChild(empty);
        return;
    }
    activeList.forEach((filePath) => {
        const row = document.createElement("div");
        row.className = "settings-recent-item";
        const baseName = filePath.split(/[\\/]/).pop();
        row.innerHTML = `
            <div class="settings-recent-info">
                <span class="recent-item-name">${escapeHtml(baseName)}</span>
                <span class="recent-item-path" title="${escapeHtml(filePath)}">${escapeHtml(filePath)}</span>
            </div>
        `;
        row.appendChild(createRecentDeleteBtn(filePath));
        dom.settingsRecentList.appendChild(row);
    });
}

function renderRecentFiles() {
    const list = state.settings.recent_files || [];
    const max =
        typeof state.settings.recent_files_max === "number"
            ? state.settings.recent_files_max
            : 10;
    const activeList = max > 0 ? list.slice(0, max) : [];

    renderRecentMenuSubmenu(activeList);
    renderWelcomeRecentSection(activeList);
    renderSettingsRecentSection(activeList);
}

/**
 * Removes a single file path from recent files history and refreshes UI.
 *
 * @param {string} filePath
 * @returns {Promise<void>}
 */
async function removeRecentFile(filePath) {
    try {
        await invoke("remove_recent_file", { path: filePath });
        state.settings.recent_files = (
            state.settings.recent_files || []
        ).filter((p) => p !== filePath);
        renderRecentFiles();
    } catch (err) {
        console.error("Failed to remove recent file:", err);
    }
}

/**
 * Clears the recent files history via Tauri command and refreshes UI.
 *
 * @returns {Promise<void>}
 */
async function clearRecentFiles() {
    try {
        await invoke("clear_recent_files");
        state.settings.recent_files = [];
        renderRecentFiles();
    } catch (err) {
        console.error("Failed to clear recent files:", err);
    }
}

/**
 * Opens the Rename Target File modal dialog.
 */
function openRenameTargetModal() {
    if (!state.currentFile) return;
    const currentTarget = state.currentFile.target_path
        ? state.currentFile.target_path.split(/[\\/]/).pop()
        : "";
    if (dom.inputTargetFilename) {
        dom.inputTargetFilename.value = currentTarget;
        setTimeout(() => dom.inputTargetFilename.focus(), 50);
    }
    updateRenameModalNotice();
    showModalSafely(dom.renameTargetModal);
}

/**
 * Closes the Rename Target File modal dialog.
 */
function closeRenameTargetModal() {
    closeModalSafely(dom.renameTargetModal);
}

/**
 * Updates the helper status notice inside the rename dialog as the user types.
 */
function updateRenameModalNotice() {
    if (
        !state.currentFile ||
        !dom.inputTargetFilename ||
        !dom.renameTargetStatusNotice
    )
        return;
    const newName = dom.inputTargetFilename.value.trim();
    if (!newName) {
        dom.renameTargetStatusNotice.classList.add("hidden");
        return;
    }

    dom.renameTargetStatusNotice.classList.remove("hidden");
    if (dom.renameNoticeText) {
        dom.renameNoticeText.textContent =
            t("dialog.renameTargetHelp") ||
            "A kiterjesztésnek illeszkednie kell az eredeti fájl típusához.";
    }
}

/**
 * Confirms renaming the target file and sends request to backend.
 *
 * @returns {Promise<void>}
 */
async function confirmRenameTarget() {
    if (!state.currentFile || !dom.inputTargetFilename) return;
    const newName = dom.inputTargetFilename.value.trim();
    if (!newName) return;

    try {
        const updated = await invoke("rename_target_file", {
            filePath: state.currentFile.path,
            newTargetName: newName,
        });
        closeRenameTargetModal();
        loadFile(updated);
    } catch (err) {
        console.error("Failed to rename target file:", err);
        alert(String(err));
    }
}

// Application Settings and Profile

/**
 * Loads persisted application settings from disk via Tauri IPC or defaults.
 * Restores profile, language, theme, font size, and window geometry.
 *
 * @returns {Promise<void>}
 */
async function loadAppSettings() {
    try {
        const loaded = await invoke("get_app_settings");
        if (loaded && typeof loaded === "object") {
            state.settings = { ...state.settings, ...loaded };
            migrateDefaultOfflineModels();
        }
    } catch (err) {
        console.warn("Notice while loading settings from backend:", err);
    }

    // Apply loaded theme and font size
    if (state.settings.theme) {
        applyTheme(state.settings.theme);
    }
    if (state.settings.font_size) {
        applyFontSize(state.settings.font_size);
    }
    if (state.settings.font_family) {
        applyFontFamily(state.settings.font_family);
    }
    if (state.settings.window_bounds) {
        state._ignoreNextResize = true;
        void invoke("set_window_bounds", {
            bounds: state.settings.window_bounds,
        }).catch((err) => {
            console.debug("Initial window bounds restore skipped:", err);
        });
        setTimeout(() => {
            state._ignoreNextResize = false;
        }, 1200);
    }
    if (state.settings.language) {
        await setLanguage(state.settings.language);
    }

    renderRecentFiles();
}

/**
 * Dynamically populates the language selection dropdown from discovered locales.
 *
 * @returns {Promise<void>}
 */
async function populateSettingsLanguages() {
    if (!dom.settingLang) return;
    const locales = await getAvailableLocales();
    dom.settingLang.innerHTML = "";
    for (const loc of locales) {
        const opt = document.createElement("option");
        opt.value = loc.code;
        opt.textContent = loc.name;
        if (loc.code === state.settings.language) {
            opt.selected = true;
        }
        dom.settingLang.appendChild(opt);
    }
}

/**
 * Fills translator profile fields in the Settings dialog.
 */
function populateSettingsProfile() {
    if (dom.settingTranslatorName) {
        dom.settingTranslatorName.value = state.settings.translator_name || "";
    }
    if (dom.settingTranslatorEmail) {
        dom.settingTranslatorEmail.value =
            state.settings.translator_email || "";
    }
    if (dom.settingTranslatorOrg) {
        dom.settingTranslatorOrg.value =
            state.settings.translator_organization || "";
    }
}

/**
 * Renders the 10 online AI provider cards (7 built-in + 3 custom) with active toggles.
 */
function populateSettingsAi() {
    if (!dom.aiProvidersList) return;
    const providers =
        Array.isArray(state.settings.ai_providers) &&
        state.settings.ai_providers.length > 0
            ? state.settings.ai_providers
            : [];
    dom.aiProvidersList.innerHTML = "";

    providers.forEach((p, idx) => {
        const card = document.createElement("div");
        card.className = `provider-card${p.enabled ? " is-enabled" : ""}`;
        card.dataset.providerIndex = String(idx);
        card.dataset.providerId = p.id || `provider_${idx}`;

        const titleHtml = p.is_custom
            ? `<input type="text" class="form-input provider-name-input" data-field="name" value="${escapeHtml(p.name || "")}" placeholder="Provider neve" />`
            : `<span class="provider-title">${escapeHtml(p.name || p.id)}</span>`;

        const badgeText = p.is_custom ? "Egyéni" : "Beépített";

        card.innerHTML = `
            <div class="provider-card-header">
                <label class="provider-toggle" title="Aktív">
                    <input type="checkbox" data-field="enabled" ${p.enabled ? "checked" : ""} />
                    <span class="provider-toggle-slider"></span>
                </label>
                ${titleHtml}
                <span class="provider-badge">${badgeText}</span>
            </div>
            <div class="provider-fields-grid">
                <div class="provider-field">
                    <label>API Kulcs</label>
                    <input type="password" class="form-input" data-field="api_key" value="${escapeHtml(p.api_key || "")}" placeholder="API key…" />
                </div>
                <div class="provider-field">
                    <label>Modell</label>
                    <input type="text" class="form-input" data-field="model" value="${escapeHtml(p.model || "")}" placeholder="modell-neve" />
                </div>
                <div class="provider-field">
                    <label>Endpoint</label>
                    <input type="text" class="form-input" data-field="endpoint" value="${escapeHtml(p.endpoint || "")}" placeholder="https://…" />
                </div>
            </div>
        `;

        const toggleInput = card.querySelector('input[data-field="enabled"]');
        toggleInput?.addEventListener("change", () => {
            card.classList.toggle("is-enabled", toggleInput.checked);
        });

        dom.aiProvidersList.appendChild(card);
    });
}

/**
 * Renders the 5 offline model slots with active toggles.
 */
function populateSettingsOffline() {
    if (!dom.offlineModelsList) return;
    const models =
        Array.isArray(state.settings.offline_models) &&
        state.settings.offline_models.length > 0
            ? state.settings.offline_models
            : [];
    dom.offlineModelsList.innerHTML = "";

    models.forEach((m, idx) => {
        const card = document.createElement("div");
        card.className = `provider-card${m.enabled ? " is-enabled" : ""}`;
        card.dataset.offlineIndex = String(idx);
        card.dataset.offlineId = m.id || `offline_${idx + 1}`;

        card.innerHTML = `
            <div class="provider-card-header">
                <label class="provider-toggle" title="Aktív">
                    <input type="checkbox" data-field="enabled" ${m.enabled ? "checked" : ""} />
                    <span class="provider-toggle-slider"></span>
                </label>
                <input type="text" class="form-input provider-name-input" data-field="name" value="${escapeHtml(m.name || "")}" placeholder="Modell neve (pl. Ollama, Llama)" />
                <span class="provider-badge">Offline #${idx + 1}</span>
            </div>
            <div class="provider-fields-grid two-cols">
                <div class="provider-field">
                    <label>Modell / Útvonal</label>
                    <input type="text" class="form-input" data-field="model" value="${escapeHtml(m.model || "")}" placeholder="pl. llama3.1 vagy /path/model.gguf" />
                </div>
                <div class="provider-field">
                    <label>Helyi Endpoint / Parancs</label>
                    <input type="text" class="form-input" data-field="endpoint" value="${escapeHtml(m.endpoint || "")}" placeholder="http://localhost:11434" />
                </div>
            </div>
        `;

        const toggleInput = card.querySelector('input[data-field="enabled"]');
        toggleInput?.addEventListener("change", () => {
            card.classList.toggle("is-enabled", toggleInput.checked);
        });

        dom.offlineModelsList.appendChild(card);
    });
}

/**
 * Fills window bounds fields in the Settings dialog.
 */
function populateSettingsBounds() {
    if (state.settings.window_bounds) {
        const b = state.settings.window_bounds;
        if (dom.boundX0) dom.boundX0.value = b.x0;
        if (dom.boundY0) dom.boundY0.value = b.y0;
        if (dom.boundX1) dom.boundX1.value = b.x1;
        if (dom.boundY1) dom.boundY1.value = b.y1;
    } else {
        void captureWindowBounds();
    }
}

/**
 * Synchronizes theme and font size selector active states in the Settings dialog.
 */
function populateSettingsAppearance() {
    document.querySelectorAll("[data-settings-theme]").forEach((btn) => {
        btn.classList.toggle(
            "active",
            btn.dataset.settingsTheme === state.settings.theme,
        );
    });
    document.querySelectorAll("[data-settings-size]").forEach((btn) => {
        btn.classList.toggle(
            "active",
            btn.dataset.settingsSize === String(state.settings.font_size),
        );
    });
    if (dom.settingFontFamily) {
        dom.settingFontFamily.value =
            state.settings.font_family || "JetBrains Mono";
    }
}

/**
 * Escapes special regex characters in a string.
 * @param {string} str
 * @returns {string}
 */
function escapeRegExp(str) {
    if (!str) return "";
    return str.replace(/[.*+?^${}()|[\]\\]/g, String.raw`\$&`);
}

/**
 * Formats user-facing display label for a spell-check engine.
 * @param {string} engine
 * @param {string} lang
 * @returns {string}
 */
function getEngineDisplayName(engine, lang) {
    if (engine === "hunspell") return `Hunspell (${lang})`;
    if (engine === "aspell") return `Aspell (${lang})`;
    if (engine === "languagetool") return `LanguageTool (${lang})`;
    if (engine === "webview") return `Webview (${lang})`;
    return engine;
}

/**
 * Resolves the currently active target language code.
 * @returns {string}
 */
function getActiveTargetLang() {
    if (state.currentFile?.target_lang) {
        return state.currentFile.target_lang;
    }
    if (dom.selectTargetLang?.value) {
        return dom.selectTargetLang.value;
    }
    return state.settings.default_target_lang || "hu";
}

/**
 * Loads available spellcheck engines and system dictionaries from backend.
 * @returns {Promise<void>}
 */
async function loadAvailableSpellEngines() {
    try {
        const engines = await invoke("get_spellcheck_engines");
        if (Array.isArray(engines)) {
            state.availableSpellEngines = engines;
        }
    } catch (err) {
        console.warn("Notice while retrieving spellcheck engines:", err);
    }
}

/**
 * Updates UI visibility of engine-specific options in the Settings dialog.
 */
function formatSpellEngineStatusHtml(engine, engInfo) {
    if (!engInfo) {
        return `⚙️ <strong>${escapeHtml(engine)}</strong>`;
    }
    const statusIcon = engInfo.available ? "✅" : "⚠️";
    let dictText = "";
    if (engInfo.dictionaries?.length > 0) {
        const sample = engInfo.dictionaries.slice(0, 8).join(", ");
        const more =
            engInfo.dictionaries.length > 8
                ? ` (+${engInfo.dictionaries.length - 8})`
                : "";
        dictText = `<br><span style="opacity: 0.8; font-size: 11px;">📚 Szótárak: ${sample}${more}</span>`;
    }
    return `${statusIcon} <strong>${escapeHtml(engInfo.name)}</strong>: ${escapeHtml(engInfo.description)}${dictText}`;
}

function updateSpellcheckSettingsVisibility() {
    const engine = dom.settingSpellcheckEngine
        ? dom.settingSpellcheckEngine.value
        : "hunspell";
    const langMode = dom.settingSpellcheckLangMode
        ? dom.settingSpellcheckLangMode.value
        : "auto";

    if (dom.spellcheckFixedLangGroup) {
        dom.spellcheckFixedLangGroup.style.display =
            langMode === "fixed" ? "block" : "none";
    }
    if (dom.spellcheckCustomDictGroup) {
        dom.spellcheckCustomDictGroup.style.display =
            engine === "hunspell" ? "block" : "none";
    }
    if (dom.spellcheckLtUrlGroup) {
        dom.spellcheckLtUrlGroup.style.display =
            engine === "languagetool" ? "block" : "none";
    }
    if (dom.spellcheckEngineStatus) {
        const engInfo = state.availableSpellEngines?.find(
            (e) => e.id === engine,
        );
        dom.spellcheckEngineStatus.innerHTML = formatSpellEngineStatusHtml(
            engine,
            engInfo,
        );
    }
}

/**
 * Populates spell-checker fields in the Settings dialog.
 * @returns {Promise<void>}
 */
async function populateSettingsSpellcheck() {
    await loadAvailableSpellEngines();

    if (dom.settingSpellcheckEnabled) {
        dom.settingSpellcheckEnabled.checked =
            state.settings.spellcheck_enabled !== false;
    }
    if (dom.settingSpellcheckEngine) {
        dom.settingSpellcheckEngine.value =
            state.settings.spellcheck_engine || "hunspell";
    }
    if (dom.settingSpellcheckLangMode) {
        dom.settingSpellcheckLangMode.value =
            state.settings.spellcheck_lang_mode || "auto";
    }
    if (dom.settingSpellcheckFixedLang) {
        dom.settingSpellcheckFixedLang.value =
            state.settings.spellcheck_fixed_lang || "hu";
    }
    if (dom.settingSpellcheckDictPath) {
        dom.settingSpellcheckDictPath.value =
            state.settings.spellcheck_custom_dict_path || "";
    }
    if (dom.settingSpellcheckLtUrl) {
        dom.settingSpellcheckLtUrl.value =
            state.settings.spellcheck_languagetool_url ||
            "https://api.languagetool.org/v2/check";
    }

    renderUserDictChips();
    updateSpellcheckSettingsVisibility();
}

/**
 * Renders user custom dictionary chips in the Settings dialog.
 */
function renderUserDictChips() {
    if (!dom.userDictChips) return;
    const words = state.settings.spellcheck_user_dictionary || [];
    if (words.length === 0) {
        dom.userDictChips.innerHTML = `<span class="user-dict-empty" data-i18n="settings.spellcheckNoUserWords">${t("settings.spellcheckNoUserWords")}</span>`;
        return;
    }
    dom.userDictChips.innerHTML = "";
    for (const w of words) {
        const chip = document.createElement("span");
        chip.className = "user-dict-chip";
        chip.innerHTML = `${escapeHtml(w)} <button type="button" class="user-dict-chip-del" data-word="${escapeHtml(w)}" title="Törlés">×</button>`;
        dom.userDictChips.appendChild(chip);
    }
}

/**
 * Adds a new word to the user personal dictionary.
 */
async function handleAddUserDictWord() {
    if (!dom.settingUserDictInput) return;
    const word = dom.settingUserDictInput.value.trim();
    if (!word) return;
    try {
        const updated = await invoke("add_to_user_dictionary", { word });
        if (Array.isArray(updated)) {
            state.settings.spellcheck_user_dictionary = updated;
        }
        dom.settingUserDictInput.value = "";
        renderUserDictChips();
        void triggerSpellCheck(dom.targetEditor ? dom.targetEditor.value : "");
    } catch (err) {
        console.warn("Could not add word to user dictionary:", err);
    }
}

/**
 * Removes a word from the user personal dictionary.
 * @param {string} word
 */
async function handleRemoveUserDictWord(word) {
    if (!word) return;
    try {
        const updated = await invoke("remove_from_user_dictionary", { word });
        if (Array.isArray(updated)) {
            state.settings.spellcheck_user_dictionary = updated;
        }
        renderUserDictChips();
        void triggerSpellCheck(dom.targetEditor ? dom.targetEditor.value : "");
    } catch (err) {
        console.warn("Could not remove word from user dictionary:", err);
    }
}

/**
 * Schedules debounced spell checking.
 * @param {string} text
 */
function scheduleSpellCheck(text) {
    if (state.spellcheckDebounce) {
        clearTimeout(state.spellcheckDebounce);
    }
    state.spellcheckDebounce = setTimeout(() => {
        void triggerSpellCheck(text);
    }, 350);
}

/**
 * Performs spell-checking on given text and updates UI.
 * @param {string} text
 * @returns {Promise<void>}
 */
function setSpellcheckDisabledUI() {
    if (dom.targetEditor) dom.targetEditor.spellcheck = false;
    if (dom.targetSpellcheckPill) {
        dom.targetSpellcheckPill.className = "spellcheck-pill clean";
        dom.targetSpellcheckPill.textContent = "Kikapcsolva";
        dom.targetSpellcheckPill.title = "Helyesírás-ellenőrzés kikapcsolva";
    }
    dom.spellcheckSidebarCard?.classList.remove("has-errors");
    if (dom.spellcheckSidebarCount) {
        dom.spellcheckSidebarCount.textContent = "0";
        dom.spellcheckSidebarCount.classList.remove("has-errors");
    }
    if (dom.spellcheckSidebarEngine)
        dom.spellcheckSidebarEngine.textContent = "Kikapcsolva";
    if (dom.spellcheckSidebarBody) {
        dom.spellcheckSidebarBody.innerHTML = `<div class="spellcheck-ok-state" style="opacity: 0.7;"><span>⏸️</span> <span>Helyesírás-ellenőrzés kikapcsolva a Beállításokban</span></div>`;
    }
}

function setSpellcheckWebviewUI(currentLang) {
    if (dom.targetEditor) {
        dom.targetEditor.spellcheck = true;
        dom.targetEditor.lang = currentLang;
    }
    if (dom.targetSpellcheckPill) {
        dom.targetSpellcheckPill.className = "spellcheck-pill clean";
        dom.targetSpellcheckPill.textContent = `✓ Webview (${currentLang})`;
        dom.targetSpellcheckPill.title =
            "Webview böngészőmotoros ellenőrzés aktív";
    }
    if (dom.spellcheckSidebarCount) {
        dom.spellcheckSidebarCount.textContent = "0";
        dom.spellcheckSidebarCount.classList.remove("has-errors");
    }
    if (dom.spellcheckSidebarEngine)
        dom.spellcheckSidebarEngine.textContent = `Webview (${currentLang})`;
    if (dom.spellcheckSidebarBody) {
        dom.spellcheckSidebarBody.innerHTML = `<div class="spellcheck-ok-state"><span>🌐</span> <span>A beépített böngészőmotor ellenőrzi a szerkesztőt (${escapeHtml(currentLang)}).</span></div>`;
    }
}

async function triggerSpellCheck(text) {
    if (
        !state.settings.spellcheck_enabled ||
        state.settings.spellcheck_engine === "disabled"
    ) {
        await setSpellcheckDisabledUI();
        return;
    }

    const currentLang = getActiveTargetLang();
    if (state.settings.spellcheck_engine === "webview") {
        setSpellcheckWebviewUI(currentLang);
        return;
    }

    if (dom.targetEditor) dom.targetEditor.spellcheck = false;
    if (!text?.trim()) {
        state.spellingErrors = [];
        renderSpellCheckResults(
            [],
            state.settings.spellcheck_engine,
            currentLang,
        );
        return;
    }

    try {
        const resp = await invoke("check_spelling", {
            text,
            lang: currentLang,
        });
        if (Array.isArray(resp?.errors)) {
            const activeErrors = resp.errors.filter(
                (err) => !state.sessionIgnoredWords.has(err.word.toLowerCase()),
            );
            state.spellingErrors = activeErrors;
            renderSpellCheckResults(
                activeErrors,
                resp.engine,
                resp.language || currentLang,
            );
        }
    } catch (err) {
        console.warn("Notice during spell checking:", err);
    }
}

/**
 * Renders spell-check errors and suggestions into the sidebar and header pill.
 * @param {Array<any>} errors
 * @param {string} engine
 * @param {string} lang
 */
function renderSpellCheckResults(errors, engine, lang) {
    const errorCount = errors.length;
    const engineDisplay = getEngineDisplayName(engine, lang);

    if (dom.spellcheckSidebarEngine) {
        dom.spellcheckSidebarEngine.textContent = engineDisplay;
    }

    if (dom.spellcheckSidebarCount) {
        dom.spellcheckSidebarCount.textContent = errorCount;
        dom.spellcheckSidebarCount.classList.toggle(
            "has-errors",
            errorCount > 0,
        );
    }

    if (dom.spellcheckSidebarCard) {
        dom.spellcheckSidebarCard.classList.toggle(
            "has-errors",
            errorCount > 0,
        );
    }

    // Update target header pill
    if (dom.targetSpellcheckPill) {
        if (errorCount === 0) {
            dom.targetSpellcheckPill.className = "spellcheck-pill clean";
            dom.targetSpellcheckPill.textContent = `✓ ${t("knowledge.spellcheckHeading")}`;
            dom.targetSpellcheckPill.title = `${engineDisplay}: ${t("knowledge.spellcheckOk")}`;
        } else {
            dom.targetSpellcheckPill.className = "spellcheck-pill error";
            dom.targetSpellcheckPill.textContent = `⚠️ ${t("knowledge.spellcheckErrors", { count: errorCount })}`;
            dom.targetSpellcheckPill.title = `${engineDisplay}: ${t("knowledge.spellcheckErrors", { count: errorCount })}`;
        }
    }

    // Render in knowledge sidebar
    if (!dom.spellcheckSidebarBody) return;

    if (errorCount === 0) {
        dom.spellcheckSidebarBody.innerHTML = `
            <div class="spellcheck-ok-state">
                <span class="spellcheck-ok-icon">✓</span>
                <span>${t("knowledge.spellcheckOk")}</span>
            </div>
        `;
        return;
    }

    let html = `<div class="spellcheck-error-list">`;
    for (const err of errors) {
        const wordEscaped = escapeHtml(err.word);
        let sugsHtml = "";
        if (err.suggestions?.length > 0) {
            sugsHtml =
                `<div class="spellcheck-sug-list">` +
                err.suggestions
                    .slice(0, 5)
                    .map(
                        (sug) =>
                            `<button type="button" class="spellcheck-sug-chip" data-orig="${wordEscaped}" data-repl="${escapeHtml(sug)}" title="Csere erre: ${escapeHtml(sug)}">${escapeHtml(sug)}</button>`,
                    )
                    .join("") +
                `</div>`;
        } else {
            sugsHtml = `<div style="font-size: 11px; color: var(--text-muted); font-style: italic; margin: 4px 0;">Nincs javaslat</div>`;
        }

        html += `
            <div class="spellcheck-error-card">
                <div class="spellcheck-error-header">
                    <span class="spellcheck-error-word">${wordEscaped}</span>
                </div>
                ${sugsHtml}
                <div class="spellcheck-item-actions">
                    <button type="button" class="spellcheck-action-btn btn-dict" data-action="add-dict" data-word="${wordEscaped}" title="Hozzáadás az egyéni szótárhoz">
                        ➕ ${t("knowledge.addToDict")}
                    </button>
                    <button type="button" class="spellcheck-action-btn btn-ignore" data-action="ignore" data-word="${wordEscaped}" title="Mellőzés ebben a munkamenetben">
                        👁️ ${t("knowledge.ignoreWord")}
                    </button>
                </div>
            </div>
        `;
    }
    html += `</div>`;
    dom.spellcheckSidebarBody.innerHTML = html;
}

/**
 * Replaces a misspelled word with a suggested replacement in the target editor.
 * @param {string} originalWord
 * @param {string} replacement
 */
function applySpellingReplacement(originalWord, replacement) {
    if (!dom.targetEditor) return;
    const currentText = dom.targetEditor.value;
    const regex = new RegExp(
        String.raw`\b${escapeRegExp(originalWord)}\b`,
        "i",
    );
    let newText = currentText.replace(regex, replacement);
    if (newText === currentText) {
        newText = currentText.replace(originalWord, replacement);
    }
    dom.targetEditor.value = newText;
    if (dom.tabTargetEditor) dom.tabTargetEditor.value = newText;

    if (state.selectedEntryId) {
        void updateEntryTarget(state.selectedEntryId, newText);
    }
    void triggerSpellCheck(newText);
}

/**
 * Binds click listeners for the spell-checking sidebar card and pill.
 */
async function addSpellcheckWordToUserDict(word) {
    try {
        const updated = await invoke("add_to_user_dictionary", { word });
        if (Array.isArray(updated)) {
            state.settings.spellcheck_user_dictionary = updated;
        }
        void triggerSpellCheck(dom.targetEditor ? dom.targetEditor.value : "");
    } catch (err) {
        console.warn("Could not add word to user dictionary:", err);
    }
}

function handleSpellcheckSidebarBodyClick(e) {
    const sugChip = e.target.closest(".spellcheck-sug-chip");
    if (sugChip) {
        const { orig, repl } = sugChip.dataset;
        if (orig && repl) {
            applySpellingReplacement(orig, repl);
        }
        return;
    }

    const actionBtn = e.target.closest(".spellcheck-action-btn");
    const word = actionBtn?.dataset?.word;
    if (!actionBtn || !word) return;

    if (actionBtn.dataset.action === "add-dict") {
        void addSpellcheckWordToUserDict(word);
    } else if (actionBtn.dataset.action === "ignore") {
        state.sessionIgnoredWords.add(word.toLowerCase());
        void triggerSpellCheck(dom.targetEditor ? dom.targetEditor.value : "");
    }
}

function initSpellcheckSidebarEvents() {
    dom.targetSpellcheckPill?.addEventListener("click", () => {
        dom.knowledgeSidebar?.classList.remove("collapsed");
        dom.spellcheckSidebarCard?.scrollIntoView({
            behavior: "smooth",
            block: "start",
        });
    });

    dom.spellcheckSidebarBody?.addEventListener(
        "click",
        handleSpellcheckSidebarBodyClick,
    );
}

/**
 * Opens the comprehensive Settings dialog.
 *
 * @returns {Promise<void>}
 */
async function openSettingsModal() {
    closeAllMenus();
    if (!dom.settingsModal) return;

    await populateSettingsLanguages();
    await populateSettingsSpellcheck();
    if (dom.settingDefaultSourceLang) {
        dom.settingDefaultSourceLang.value =
            state.settings.default_source_lang || "en";
    }
    if (dom.settingDefaultTargetLang) {
        dom.settingDefaultTargetLang.value =
            state.settings.default_target_lang || "hu";
    }
    if (dom.settingRecentMax) {
        dom.settingRecentMax.value =
            typeof state.settings.recent_files_max === "number"
                ? state.settings.recent_files_max
                : 10;
    }
    if (dom.settingAppMode) {
        dom.settingAppMode.value =
            state.settings.portable_mode !== false ? "portable" : "standard";
    }
    if (dom.settingCompileMo) {
        dom.settingCompileMo.checked =
            state.settings.compile_mo_on_save !== false;
    }
    if (dom.settingHuDictUpdateMode) {
        dom.settingHuDictUpdateMode.value =
            state.settings.hu_dict_update_mode === "auto" ? "auto" : "manual";
    }
    if (dom.settingHuDictUpdateUrl) {
        dom.settingHuDictUpdateUrl.value =
            state.settings.hu_dict_update_url || "";
    }
    if (dom.huDictUpdateStatus) {
        dom.huDictUpdateStatus.textContent = "";
        dom.huDictUpdateStatus.classList.add("hidden");
    }
    if (dom.settingTmInstalled) {
        dom.settingTmInstalled.checked = Boolean(
            state.settings.local_tm_installed_enabled,
        );
    }
    if (dom.settingTmCustomEnabled) {
        dom.settingTmCustomEnabled.checked = Boolean(
            state.settings.local_tm_custom_dir_enabled,
        );
    }
    if (dom.settingTmCustomDir) {
        dom.settingTmCustomDir.value =
            state.settings.local_tm_custom_dir || "";
    }
    if (dom.localTmStatus) {
        dom.localTmStatus.textContent = "";
    }
    populateSettingsProfile();
    populateSettingsAi();
    populateSettingsOffline();
    populateSettingsCrowdin();
    populateSettingsWeblate();
    populateSettingsBounds();
    populateSettingsAppearance();

    if (dom.settingsFeedback) {
        dom.settingsFeedback.classList.add("hidden");
    }

    switchSettingsTab("general");
    showModalSafely(dom.settingsModal);
}

/**
 * Closes the Settings dialog.
 */
function closeSettingsModal() {
    closeModalSafely(dom.settingsModal);
}

/**
 * Switches the active tab in the Settings dialog.
 *
 * @param {'general'|'profile'|'ai'|'appearance'} tabName
 */
function switchSettingsTab(tabName) {
    document.querySelectorAll(".settings-tab-btn").forEach((btn) => {
        const isActive = btn.dataset.tab === tabName;
        btn.classList.toggle("active", isActive);
        btn.setAttribute("aria-selected", isActive ? "true" : "false");
    });

    document.querySelectorAll(".settings-tab-pane").forEach((pane) => {
        pane.classList.toggle("active", pane.id === `tab-pane-${tabName}`);
    });
}

/**
 * Queries current window coordinates from OS window and updates input fields.
 *
 * @returns {Promise<void>}
 */
async function captureWindowBounds() {
    try {
        const bounds = await invoke("get_window_bounds");
        if (bounds) {
            if (dom.boundX0) dom.boundX0.value = bounds.x0;
            if (dom.boundY0) dom.boundY0.value = bounds.y0;
            if (dom.boundX1) dom.boundX1.value = bounds.x1;
            if (dom.boundY1) dom.boundY1.value = bounds.y1;
            state.settings.window_bounds = bounds;
        }
    } catch (err) {
        console.warn("Could not retrieve window bounds:", err);
    }
}

/**
 * Saves all settings from the Settings dialog to disk and applies changes.
 *
 * @returns {Promise<void>}
 */
function readAiProvidersFromDOM() {
    if (!dom.aiProvidersList) return state.settings.ai_providers || [];
    const existing = Array.isArray(state.settings.ai_providers)
        ? state.settings.ai_providers
        : [];
    const out = [];
    dom.aiProvidersList
        .querySelectorAll(".provider-card")
        .forEach((card, idx) => {
            const prev = existing[idx] || {};
            const nameInput = card.querySelector('input[data-field="name"]');
            out.push({
                id: card.dataset.providerId || prev.id || `provider_${idx}`,
                name: nameInput ? nameInput.value.trim() : prev.name || "",
                enabled: Boolean(
                    card.querySelector('input[data-field="enabled"]')?.checked,
                ),
                api_key:
                    card
                        .querySelector('input[data-field="api_key"]')
                        ?.value.trim() || "",
                model:
                    card
                        .querySelector('input[data-field="model"]')
                        ?.value.trim() || "",
                endpoint:
                    card
                        .querySelector('input[data-field="endpoint"]')
                        ?.value.trim() || "",
                is_custom: Boolean(prev.is_custom),
            });
        });
    return out.length > 0 ? out : existing;
}

function readOfflineModelsFromDOM() {
    if (!dom.offlineModelsList) return state.settings.offline_models || [];
    const existing = Array.isArray(state.settings.offline_models)
        ? state.settings.offline_models
        : [];
    const out = [];
    dom.offlineModelsList
        .querySelectorAll(".provider-card")
        .forEach((card, idx) => {
            const prev = existing[idx] || {};
            out.push({
                id: card.dataset.offlineId || prev.id || `offline_${idx + 1}`,
                name:
                    card
                        .querySelector('input[data-field="name"]')
                        ?.value.trim() ||
                    prev.name ||
                    `Offline Model ${idx + 1}`,
                enabled: Boolean(
                    card.querySelector('input[data-field="enabled"]')?.checked,
                ),
                model:
                    card
                        .querySelector('input[data-field="model"]')
                        ?.value.trim() || "",
                endpoint:
                    card
                        .querySelector('input[data-field="endpoint"]')
                        ?.value.trim() || "",
            });
        });
    return out.length > 0 ? out : existing;
}

function readWindowBoundsFromDOM() {
    if (!dom.boundX0 || dom.boundX0.value === "") {
        return state.settings.window_bounds;
    }
    const px0 = Number.parseInt(dom.boundX0.value, 10);
    const py0 = Number.parseInt(dom.boundY0?.value ?? "", 10);
    const px1 = Number.parseInt(dom.boundX1?.value ?? "", 10);
    const py1 = Number.parseInt(dom.boundY1?.value ?? "", 10);
    return {
        x0: Number.isNaN(px0) ? 0 : px0,
        y0: Number.isNaN(py0) ? 0 : py0,
        x1: Number.isNaN(px1) ? 1280 : px1,
        y1: Number.isNaN(py1) ? 800 : py1,
    };
}

function readRecentMaxFromDOM() {
    if (!dom.settingRecentMax) return 10;
    const parsed = Number.parseInt(dom.settingRecentMax.value, 10);
    return Number.isNaN(parsed) ? 10 : Math.max(0, Math.min(32, parsed));
}

function finishSaveSettingsUI(keepOpen) {
    if (!dom.settingsFeedback) {
        if (!keepOpen) closeSettingsModal();
        return;
    }
    dom.settingsFeedback.classList.remove("hidden");
    setTimeout(
        () => {
            dom.settingsFeedback?.classList.add("hidden");
            if (!keepOpen) closeSettingsModal();
        },
        keepOpen ? 1500 : 800,
    );
}

async function saveSettingsFromModal(keepOpen = false) {
    const chosenLang = dom.settingLang?.value || state.settings.language;
    const aiProviders = readAiProvidersFromDOM();
    const offlineModels = readOfflineModelsFromDOM();
    const firstAi = aiProviders.find((p) => p.enabled);
    const crowdinProjects = readCrowdinProjectsFromDOM();
    const weblateProjects = readWeblateProjectsFromDOM();
    const firstCrowdin =
        crowdinProjects.find((p) => p.enabled) || crowdinProjects[0] || {};
    const firstWeblate =
        weblateProjects.find((p) => p.enabled) || weblateProjects[0] || {};
    const bounds = readWindowBoundsFromDOM();
    const fontFamily =
        dom.settingFontFamily?.value ||
        state.settings.font_family ||
        "JetBrains Mono";
    applyFontFamily(fontFamily);

    state.settings = {
        ...state.settings,
        language: chosenLang,
        default_source_lang:
            dom.settingDefaultSourceLang?.value ||
            state.settings.default_source_lang ||
            "en",
        default_target_lang:
            dom.settingDefaultTargetLang?.value ||
            state.settings.default_target_lang ||
            "hu",
        recent_files_max: readRecentMaxFromDOM(),
        portable_mode: dom.settingAppMode
            ? dom.settingAppMode.value !== "standard"
            : true,
        compile_mo_on_save: dom.settingCompileMo
            ? dom.settingCompileMo.checked
            : state.settings.compile_mo_on_save !== false,
        hu_dict_update_mode: dom.settingHuDictUpdateMode
            ? dom.settingHuDictUpdateMode.value
            : state.settings.hu_dict_update_mode || "manual",
        hu_dict_update_url: dom.settingHuDictUpdateUrl
            ? dom.settingHuDictUpdateUrl.value.trim()
            : state.settings.hu_dict_update_url || "",
        local_tm_installed_enabled: dom.settingTmInstalled
            ? dom.settingTmInstalled.checked
            : Boolean(state.settings.local_tm_installed_enabled),
        local_tm_custom_dir_enabled: dom.settingTmCustomEnabled
            ? dom.settingTmCustomEnabled.checked
            : Boolean(state.settings.local_tm_custom_dir_enabled),
        local_tm_custom_dir: dom.settingTmCustomDir
            ? dom.settingTmCustomDir.value.trim()
            : state.settings.local_tm_custom_dir || "",
        translator_name: dom.settingTranslatorName?.value.trim() || "",
        translator_email: dom.settingTranslatorEmail?.value.trim() || "",
        translator_organization: dom.settingTranslatorOrg?.value.trim() || "",
        ai_provider: firstAi?.id || state.settings.ai_provider || "gemini",
        ai_api_key: firstAi?.api_key ?? state.settings.ai_api_key ?? "",
        ai_endpoint: firstAi?.endpoint ?? state.settings.ai_endpoint ?? "",
        ai_providers: aiProviders,
        offline_models: offlineModels,
        crowdin_projects: crowdinProjects,
        weblate_projects: weblateProjects,
        crowdin_enabled: crowdinProjects.some((p) => p.enabled),
        crowdin_token: firstCrowdin.token || "",
        crowdin_project_id: firstCrowdin.project_id || "",
        weblate_enabled: weblateProjects.some((p) => p.enabled),
        weblate_url: firstWeblate.url || "https://hosted.weblate.org",
        weblate_token: firstWeblate.token || "",
        weblate_project: firstWeblate.project || "",
        weblate_component: firstWeblate.component || "",
        window_bounds: bounds,
        theme: document.documentElement.dataset.theme || "dark",
        font_size: document.documentElement.dataset.fontsize || "14",
        font_family: fontFamily,
        spellcheck_enabled: dom.settingSpellcheckEnabled
            ? dom.settingSpellcheckEnabled.checked
            : true,
        spellcheck_engine: dom.settingSpellcheckEngine?.value || "hunspell",
        spellcheck_lang_mode: dom.settingSpellcheckLangMode?.value || "auto",
        spellcheck_fixed_lang: dom.settingSpellcheckFixedLang?.value || "hu",
        spellcheck_custom_dict_path:
            dom.settingSpellcheckDictPath?.value.trim() || "",
        spellcheck_languagetool_url:
            dom.settingSpellcheckLtUrl?.value.trim() ||
            "https://api.languagetool.org/v2/check",
    };

    try {
        await invoke("save_app_settings", { settings: state.settings });
        if (bounds) {
            state._ignoreNextResize = true;
            await invoke("set_window_bounds", { bounds }).catch((err) =>
                console.debug("set_window_bounds skipped:", err),
            );
            setTimeout(() => {
                state._ignoreNextResize = false;
            }, 1200);
        }
        renderRecentFiles();
        void triggerSpellCheck(dom.targetEditor?.value || "");
    } catch (err) {
        console.warn("Notice while saving settings via Tauri:", err);
    }

    if (document.documentElement.lang !== chosenLang) {
        await setLanguage(chosenLang);
    }
    finishSaveSettingsUI(keepOpen);
}

// About Dialog

function updateAboutVersionLabel() {
    if (dom.aboutVersionText) {
        dom.aboutVersionText.textContent = t("about.version", {
            version: state.appVersion,
        });
    }
}

/**
 * Opens the About TranslatorAPP modal.
 */
function openAboutModal() {
    closeAllMenus();
    updateAboutVersionLabel();
    showModalSafely(dom.aboutModal);
}

/**
 * Closes the About TranslatorAPP modal.
 */
function closeAboutModal() {
    closeModalSafely(dom.aboutModal);
}

// UI Updates and Layouts

/**
 * Toggles visibility of the unsaved changes indicator dot in the titlebar.
 *
 * @param {boolean} isDirty - True if file has unsaved edits
 */
function updateDirtyState(isDirty) {
    dom.dirtyIndicator.classList.toggle("hidden", !isDirty);
}

/**
 * Queries backend translation metrics and updates progress indicators.
 *
 * @returns {Promise<void>}
 */
async function updateStats() {
    if (!state.currentFile) return;

    try {
        const stats = await invoke("get_stats", {
            filePath: state.currentFile.path,
        });

        dom.statsTranslated.textContent = stats.translated;
        dom.statsTotal.textContent = stats.total;
        dom.statsPercent.textContent = `(${stats.percentage}%)`;
        dom.statsBadge.classList.remove("hidden");

        dom.progressBar.classList.remove("hidden");
        dom.progressFill.style.width = `${stats.percentage}%`;
    } catch (err) {
        console.error("Failed to fetch stats:", err);
    }
}

/**
 * Switches between layout modes:
 * - 'sidebyside': Traditional split editor
 * - 'catalog': Spread-sheet grid editor
 * - 'tabs': Tabbed single-unit editor
 *
 * @param {'sidebyside'|'catalog'|'tabs'} layoutName - Target layout mode
 */
function switchLayout(layoutName) {
    state.layout = layoutName;

    // Update active state on toolbar buttons
    document.querySelectorAll(".layout-btn").forEach((btn) => {
        btn.classList.toggle("active", btn.dataset.layout === layoutName);
    });

    // Toggle visibility of layout view containers
    Object.entries(dom.layoutViews).forEach(([key, view]) => {
        if (view) {
            view.classList.toggle("active", key === layoutName);
        }
    });

    if (layoutName === "tabs") {
        renderTabs();
    }
}

/**
 * Updates dynamic localized texts in the UI when language switches.
 */
function updateLocalizedLabels() {
    if (state.currentFile) {
        const formatKey = `formats.${state.currentFile.format}`;
        const formatName = t(formatKey);
        dom.statusFormatText.textContent =
            formatName !== formatKey ? formatName : state.currentFile.format;
    } else {
        dom.currentFileName.textContent = t("titlebar.noFile");
    }

    if (state.selectedEntryId) {
        const entry = state.allEntries.find(
            (e) => e.id === state.selectedEntryId,
        );
        if (entry) {
            dom.statusEntryInfo.textContent = t("statusbar.keyPrefix", {
                key: entry.key,
            });
            updateKnowledgeSuggestions(entry);
        }
    }
}

// Resizer Handling

/**
 * Attaches mouse dragging behavior to resizer dividers between panels.
 *
 * @param {string} resizerId - ID of resizer DOM element
 * @param {HTMLElement} targetPanel - Panel element whose dimensions will be manipulated
 * @param {'horizontal'|'vertical'} direction - Resize direction
 * @param {number} minSize - Minimum allowable dimension in px
 * @param {number} maxSize - Maximum allowable dimension in px
 */
function initResizer(resizerId, targetPanel, direction, minSize, maxSize) {
    const resizer = $(resizerId);
    if (!resizer || !targetPanel) return;

    let isDragging = false;
    let startPos = 0;
    let startDim = 0;

    function onMouseDown(e) {
        isDragging = true;
        resizer.classList.add("dragging");
        document.body.style.cursor =
            direction === "horizontal" ? "col-resize" : "row-resize";
        document.body.style.userSelect = "none";

        if (direction === "horizontal") {
            startPos = e.clientX;
            startDim = targetPanel.offsetWidth;
        } else {
            startPos = e.clientY;
            startDim = targetPanel.offsetHeight;
        }

        document.addEventListener("mousemove", onMouseMove);
        document.addEventListener("mouseup", onMouseUp);
        e.preventDefault();
    }

    function onMouseMove(e) {
        if (!isDragging) return;

        if (direction === "horizontal") {
            const isRightSide = resizerId.includes("knowledge");
            const delta = isRightSide
                ? startPos - e.clientX
                : e.clientX - startPos;
            const newDim = Math.max(
                minSize,
                Math.min(maxSize, startDim + delta),
            );
            targetPanel.style.width = `${newDim}px`;
        } else {
            const delta = e.clientY - startPos;
            const newDim = Math.max(
                minSize,
                Math.min(maxSize, startDim + delta),
            );
            targetPanel.style.height = `${newDim}px`;
        }
    }

    function onMouseUp() {
        isDragging = false;
        resizer.classList.remove("dragging");
        document.body.style.cursor = "";
        document.body.style.userSelect = "";
        document.removeEventListener("mousemove", onMouseMove);
        document.removeEventListener("mouseup", onMouseUp);
    }

    resizer.addEventListener("mousedown", onMouseDown);
}

// Utilities

/**
 * Escapes HTML special characters to safely render untrusted strings.
 *
 * @param {string} str - String to escape
 * @returns {string} HTML-escaped string
 */
function escapeHtml(str) {
    if (!str) return "";
    return str
        .replaceAll("&", "&amp;")
        .replaceAll("<", "&lt;")
        .replaceAll(">", "&gt;")
        .replaceAll('"', "&quot;");
}

/**
 * Truncates a string to a maximum length, appending an ellipsis if truncated.
 *
 * @param {string} str - String to truncate
 * @param {number} maxLen - Maximum length threshold
 * @returns {string} Truncated string
 */
function truncate(str, maxLen) {
    if (!str) return "";
    return str.length > maxLen ? str.substring(0, maxLen) + "…" : str;
}

// Event Handlers

/**
 * Binds DOM event listeners across all toolbar controls, editor panels,
 * shortcuts, filters, and language buttons.
 */
/**
 * Binds event listeners for top bar dropdown menus (TranslatorAPP and Fájl).
 */
function initTopBarMenuEvents() {
    dom.menuBtnApp?.addEventListener("click", (e) => {
        e.stopPropagation();
        toggleMenu(dom.dropdownAppMenu, dom.menuBtnApp);
    });
    dom.menuBtnFile?.addEventListener("click", (e) => {
        e.stopPropagation();
        toggleMenu(dom.dropdownFileMenu, dom.menuBtnFile);
    });
    window.addEventListener("click", (e) => {
        if (!e.target.closest(".menu-dropdown-container")) {
            closeAllMenus();
        }
    });

    const menuItems = [
        [dom.menuItemSettings, () => void openSettingsModal()],
        [dom.menuItemSyncCrowdin, () => openSyncModal("crowdin")],
        [dom.menuItemSyncWeblate, () => openSyncModal("weblate")],
        [dom.menuItemAppearance, openAppearanceModal],
        [dom.menuItemWelcome, () => void closeCurrentFile()],
        [dom.menuItemAbout, openAboutModal],
        [dom.menuItemOpen, () => void openFile()],
        [dom.menuItemSave, () => void saveFile()],
        [dom.menuItemSaveAs, () => void saveFileAs()],
        [dom.menuItemCompileMo, () => void compileMoFile()],
        [dom.menuItemUpdatePot, () => void handleUpdateFromPot()],
        [dom.menuItemReplace, () => openReplaceModal()],
        [dom.menuItemClose, () => void closeCurrentFile()],
    ];

    for (const [el, action] of menuItems) {
        el?.addEventListener("click", () => {
            closeAllMenus();
            action();
        });
    }

    // Recent Files Submenu hover and click triggers
    dom.menuItemRecent?.parentElement?.addEventListener("mouseenter", () => {
        dom.dropdownRecentFiles?.classList.remove("hidden");
    });
    dom.menuItemRecent?.parentElement?.addEventListener("mouseleave", () => {
        dom.dropdownRecentFiles?.classList.add("hidden");
    });
    dom.menuItemRecent?.addEventListener("click", (e) => {
        e.stopPropagation();
        dom.dropdownRecentFiles?.classList.toggle("hidden");
    });
}

/**
 * Binds event listeners for the Settings modal dialog.
 */
function initSettingsModalEvents() {
    document.querySelectorAll(".settings-tab-btn").forEach((btn) => {
        btn.addEventListener("click", () => {
            switchSettingsTab(btn.dataset.tab);
        });
    });

    dom.btnCaptureBounds?.addEventListener("click", () => {
        void captureWindowBounds();
    });

    let resizeBoundsTimer = null;
    window.addEventListener("resize", () => {
        if (state._ignoreNextResize) return;
        clearTimeout(resizeBoundsTimer);
        resizeBoundsTimer = setTimeout(() => {
            void persistWindowBoundsOnResize();
        }, 400);
    });

    dom.btnClearRecentSettings?.addEventListener("click", () => {
        void clearRecentFiles();
    });

    dom.btnApplySettings?.addEventListener("click", () => {
        void saveSettingsFromModal(true);
    });

    dom.btnSaveSettings?.addEventListener("click", () => {
        void saveSettingsFromModal(false);
    });

    dom.btnCloseSettings?.addEventListener("click", closeSettingsModal);
    dom.btnCancelSettings?.addEventListener("click", closeSettingsModal);
    dom.settingsModal?.addEventListener("click", (e) => {
        if (e.target === dom.settingsModal) {
            closeSettingsModal();
        }
    });

    dom.settingSpellcheckEngine?.addEventListener(
        "change",
        updateSpellcheckSettingsVisibility,
    );
    dom.settingSpellcheckLangMode?.addEventListener(
        "change",
        updateSpellcheckSettingsVisibility,
    );
    initThemedSelects();
    initIntegrationEvents();
    dom.btnAddUserDictWord?.addEventListener("click", () => {
        void handleAddUserDictWord();
    });
    dom.settingUserDictInput?.addEventListener("keydown", (e) => {
        if (e.key === "Enter") {
            e.preventDefault();
            void handleAddUserDictWord();
        }
    });
    dom.userDictChips?.addEventListener("click", (e) => {
        const delBtn = e.target.closest(".user-dict-chip-del");
        if (delBtn?.dataset?.word) {
            void handleRemoveUserDictWord(delBtn.dataset.word);
        }
    });

    dom.btnToggleKeyVisibility?.addEventListener("click", () => {
        if (!dom.settingAiKey) return;
        const isPassword = dom.settingAiKey.type === "password";
        dom.settingAiKey.type = isPassword ? "text" : "password";
        dom.btnToggleKeyVisibility.setAttribute(
            "aria-label",
            isPassword ? "Hide API key" : "Show API key",
        );
    });

    document.querySelectorAll("[data-settings-theme]").forEach((btn) => {
        btn.addEventListener("click", () => {
            const theme = btn.dataset.settingsTheme;
            applyTheme(theme);
            state.settings.theme = theme;
            document.querySelectorAll("[data-settings-theme]").forEach((b) => {
                b.classList.toggle("active", b.dataset.settingsTheme === theme);
            });
        });
    });

    document.querySelectorAll("[data-settings-size]").forEach((btn) => {
        btn.addEventListener("click", () => {
            const size = btn.dataset.settingsSize;
            applyFontSize(size);
            state.settings.font_size = size;
            document.querySelectorAll("[data-settings-size]").forEach((b) => {
                b.classList.toggle("active", b.dataset.settingsSize === size);
            });
        });
    });
}

/**
 * Replaces native OS <select> popups (which ignore CSS colors on Linux GTK)
 * with a lightweight themed floating menu matching the active app theme.
 */
function initThemedSelects() {
    let activePopup = null;

    const closePopup = () => {
        if (activePopup) {
            activePopup.remove();
            activePopup = null;
        }
    };

    document.addEventListener("mousedown", (e) => {
        if (
            activePopup &&
            !activePopup.contains(e.target) &&
            !e.target.classList?.contains("form-select")
        ) {
            closePopup();
        }
    });
    window.addEventListener("resize", closePopup);

    document.querySelectorAll("select.form-select").forEach((sel) => {
        sel.addEventListener("mousedown", (e) => {
            e.preventDefault();
            const wasSame = activePopup?._ownerSelect === sel;
            closePopup();
            if (wasSame) return;

            const rect = sel.getBoundingClientRect();
            const popup = document.createElement("div");
            popup.className = "themed-select-popup";
            popup._ownerSelect = sel;
            popup.style.minWidth = `${rect.width}px`;
            popup.style.left = `${rect.left}px`;

            Array.from(sel.options).forEach((opt) => {
                const item = document.createElement("button");
                item.type = "button";
                item.className = `themed-select-option${opt.value === sel.value ? " is-selected" : ""}`;
                item.textContent = opt.textContent;
                item.addEventListener("click", () => {
                    sel.value = opt.value;
                    sel.dispatchEvent(new Event("change", { bubbles: true }));
                    closePopup();
                });
                popup.appendChild(item);
            });

            const host = sel.closest("dialog") || document.body;
            host.appendChild(popup);
            const popRect = popup.getBoundingClientRect();
            const spaceBelow = window.innerHeight - rect.bottom - 12;
            const top =
                spaceBelow >= Math.min(popRect.height, 180)
                    ? rect.bottom + 4
                    : Math.max(8, rect.top - popRect.height - 4);
            popup.style.top = `${top}px`;
            activePopup = popup;
        });
    });
}

/**
 * Binds event listeners for About and Appearance dialogs.
 */
function initAboutAndAppearanceEvents() {
    dom.btnCloseAbout?.addEventListener("click", closeAboutModal);
    dom.btnAboutDone?.addEventListener("click", closeAboutModal);
    dom.aboutModal?.addEventListener("click", (e) => {
        if (e.target === dom.aboutModal) {
            closeAboutModal();
        }
    });

    dom.btnAppearance?.addEventListener("click", openAppearanceModal);
    dom.btnCloseAppearance?.addEventListener("click", closeAppearanceModal);
    dom.btnAppearanceDone?.addEventListener("click", closeAppearanceModal);
    dom.appearanceModal?.addEventListener("click", (e) => {
        if (e.target === dom.appearanceModal) {
            closeAppearanceModal();
        }
    });

    document
        .querySelectorAll(".theme-option[data-theme-val]")
        .forEach((btn) => {
            btn.addEventListener("click", () => {
                const theme = btn.dataset.themeVal;
                applyTheme(theme);
                state.settings.theme = theme;
                void invoke("save_app_settings", {
                    settings: state.settings,
                }).catch((err) => console.debug(err));
            });
        });

    document.querySelectorAll(".fontsize-btn[data-size-val]").forEach((btn) => {
        btn.addEventListener("click", () => {
            const size = btn.dataset.sizeVal;
            applyFontSize(size);
            state.settings.font_size = size;
            void invoke("save_app_settings", {
                settings: state.settings,
            }).catch((err) => console.debug(err));
        });
    });
}

async function persistWindowBoundsOnResize() {
    if (dom.settingsModal?.classList.contains("hidden") === false) {
        await captureWindowBounds();
        return;
    }
    try {
        const b = await invoke("get_window_bounds");
        if (b && b.x1 - b.x0 >= 900 && b.y1 - b.y0 >= 600) {
            state.settings.window_bounds = b;
            await invoke("save_app_settings", { settings: state.settings });
        }
    } catch (err) {
        console.debug("Resize bounds save skipped:", err);
    }
}

/**
 * Binds event listeners for editing panels, filtering, and search.
 */
/**
 * Binds event listeners for editor input textareas and quick actions.
 */
function initEditorInputEvents() {
    dom.targetEditor?.addEventListener("input", () => {
        if (!state.selectedEntryId) return;
        const entry = state.allEntries.find(
            (e) => e.id === state.selectedEntryId,
        );
        if (entry) runQaValidation(entry, dom.targetEditor.value);
        clearTimeout(state.saveDebounce);
        state.saveDebounce = setTimeout(() => {
            void updateEntryTarget(
                state.selectedEntryId,
                dom.targetEditor.value,
            );
        }, 400);
        scheduleSpellCheck(dom.targetEditor.value);
    });

    dom.tabTargetEditor?.addEventListener("input", () => {
        if (!state.selectedEntryId) return;
        const entry = state.allEntries.find(
            (e) => e.id === state.selectedEntryId,
        );
        if (entry) runQaValidation(entry, dom.tabTargetEditor.value);
        clearTimeout(state.saveDebounce);
        state.saveDebounce = setTimeout(() => {
            void updateEntryTarget(
                state.selectedEntryId,
                dom.tabTargetEditor.value,
            );
            dom.targetEditor.value = dom.tabTargetEditor.value;
        }, 400);
        scheduleSpellCheck(dom.tabTargetEditor.value);
    });

    dom.btnCopySource?.addEventListener("click", () => {
        const entry = state.allEntries.find(
            (e) => e.id === state.selectedEntryId,
        );
        if (entry) {
            const usePlural =
                Boolean(entry.plural_source) && state.activePluralIndex > 0;
            const srcToCopy = usePlural ? entry.plural_source : entry.source;
            dom.targetEditor.value = srcToCopy;
            if (dom.tabTargetEditor) dom.tabTargetEditor.value = srcToCopy;
            runQaValidation(entry, srcToCopy);
            void updateEntryTarget(state.selectedEntryId, srcToCopy);
            void triggerSpellCheck(srcToCopy);
        }
    });

    dom.btnMarkReviewed?.addEventListener("click", () => {
        const entry = state.allEntries.find(
            (e) => e.id === state.selectedEntryId,
        );
        if (entry) {
            const currentVal =
                dom.targetEditor?.value ?? getActivePluralTargetText(entry);
            void updateEntryTarget(
                state.selectedEntryId,
                currentVal,
                "reviewed",
            );
        }
    });

    dom.btnMarkFuzzy?.addEventListener("click", () => {
        const entry = state.allEntries.find(
            (e) => e.id === state.selectedEntryId,
        );
        if (entry) {
            const currentVal =
                dom.targetEditor?.value ?? getActivePluralTargetText(entry);
            void updateEntryTarget(state.selectedEntryId, currentVal, "fuzzy");
        }
    });

    dom.tabPrevEntry?.addEventListener("click", () => navigateTab(-1));
    dom.tabNextEntry?.addEventListener("click", () => navigateTab(1));
}

/**
 * Binds event listeners for editing panels, filtering, and search.
 */
function initEditorPanelEvents() {
    dom.btnOpen?.addEventListener("click", openFile);
    dom.btnWelcomeOpen?.addEventListener("click", openFile);
    dom.btnSave?.addEventListener("click", saveFile);
    dom.btnSaveAs?.addEventListener("click", saveFileAs);
    dom.btnCloseFile?.addEventListener("click", closeCurrentFile);

    dom.appLogo?.addEventListener("click", () => {
        if (state.currentFile) {
            void closeCurrentFile();
        }
    });

    dom.btnToggleKnowledge?.addEventListener("click", () => {
        const isCollapsed = dom.knowledgeSidebar.classList.toggle("collapsed");
        dom.btnToggleKnowledge.classList.toggle("active", !isCollapsed);
    });
    dom.btnCloseKnowledge?.addEventListener("click", () => {
        dom.knowledgeSidebar.classList.add("collapsed");
        dom.btnToggleKnowledge?.classList.remove("active");
    });

    dom.langBtnEn?.addEventListener("click", () => setLanguage("en"));
    dom.langBtnHu?.addEventListener("click", () => setLanguage("hu"));

    onLanguageChange((newLang) => {
        dom.langBtnEn?.classList.toggle("active", newLang === "en");
        dom.langBtnHu?.classList.toggle("active", newLang === "hu");
        updateLocalizedLabels();
    });

    dom.searchInput?.addEventListener("input", (e) => {
        state.searchQuery = e.target.value;
        applyFilter();
    });

    document.querySelectorAll(".filter-btn").forEach((btn) => {
        btn.addEventListener("click", () => {
            document
                .querySelectorAll(".filter-btn")
                .forEach((b) => b.classList.remove("active"));
            btn.classList.add("active");
            state.filter = btn.dataset.filter;
            applyFilter();
        });
    });

    document.querySelectorAll(".layout-btn").forEach((btn) => {
        btn.addEventListener("click", () => switchLayout(btn.dataset.layout));
    });

    initEditorInputEvents();
}

/**
 * Binds event listeners for the Rename Target File modal dialog.
 */
function initRenameTargetModalEvents() {
    dom.btnRenameTarget?.addEventListener("click", openRenameTargetModal);
    dom.btnCloseRenameModal?.addEventListener("click", closeRenameTargetModal);
    dom.btnCancelRename?.addEventListener("click", closeRenameTargetModal);
    dom.btnConfirmRename?.addEventListener(
        "click",
        () => void confirmRenameTarget(),
    );
    dom.inputTargetFilename?.addEventListener("keydown", (e) => {
        if (e.key === "Enter") {
            e.preventDefault();
            void confirmRenameTarget();
        } else if (e.key === "Escape") {
            e.preventDefault();
            closeRenameTargetModal();
        }
    });
    dom.inputTargetFilename?.addEventListener("input", updateRenameModalNotice);
    dom.renameTargetModal?.addEventListener("click", (e) => {
        if (e.target === dom.renameTargetModal) {
            closeRenameTargetModal();
        }
    });
}

/**
 * Binds DOM event listeners across all toolbar controls, editor panels,
 * shortcuts, filters, and language buttons.
 */
function initEvents() {
    initTopBarMenuEvents();
    initSettingsModalEvents();
    initAboutAndAppearanceEvents();
    initRenameTargetModalEvents();
    initEditorPanelEvents();
    initSpellcheckSidebarEvents();
    initHuDictionaryEvents();

    dom.selectSourceLang?.addEventListener("change", async (e) => {
        if (!state.currentFile) return;
        const newSrc = e.target.value;
        try {
            const updated = await invoke("set_file_languages", {
                path: state.currentFile.path,
                sourceLang: newSrc,
                targetLang: state.currentFile.target_lang,
            });
            state.currentFile = updated;
            dom.sourceLang.textContent = newSrc.toUpperCase();
        } catch (err) {
            console.error("Failed to update source language:", err);
        }
    });

    dom.selectTargetLang?.addEventListener("change", async (e) => {
        if (!state.currentFile) return;
        const newTgt = e.target.value;
        try {
            const updated = await invoke("set_file_languages", {
                path: state.currentFile.path,
                sourceLang: state.currentFile.source_lang,
                targetLang: newTgt,
            });
            state.currentFile = updated;
            dom.targetLang.textContent = newTgt.toUpperCase();
            if (updated.is_template && updated.target_path) {
                const srcName = (updated.source_path || updated.path)
                    .split(/[\\/]/)
                    .pop();
                const tgtName = updated.target_path.split(/[\\/]/).pop();
                dom.currentFileName.textContent = `${srcName} ➔ ${tgtName}`;
                dom.currentFileName.title = `${updated.source_path || updated.path} ➔ ${updated.target_path}`;
            }
            void triggerSpellCheck(
                dom.targetEditor ? dom.targetEditor.value : "",
            );
            void updateHuDictionaryAvailability(updated);
        } catch (err) {
            console.error("Failed to update target language:", err);
        }
    });

    document.addEventListener("keydown", handleKeyShortcuts);
    initDragDrop();
}

/**
 * Handles arrow-key entry navigation when the user is not focused on an input.
 *
 * @param {KeyboardEvent} e - The keydown keyboard event
 */
function handleNavigationKeys(e) {
    if (
        ["INPUT", "TEXTAREA"].includes(document.activeElement?.tagName) ||
        state.visibleEntries.length === 0
    ) {
        return;
    }

    if (e.key === "ArrowDown") {
        e.preventDefault();
        navigateEntry(1);
    } else if (e.key === "ArrowUp") {
        e.preventDefault();
        navigateEntry(-1);
    }
}

/**
 * Handles application-level keyboard shortcuts:
 * - Ctrl+O: Open file
 * - Ctrl+S: Save file
 * - Ctrl+Shift+S: Save file as
 * - Ctrl+W: Close file and return to start
 * - Ctrl+K: Toggle knowledge and suggestions sidebar
 * - Ctrl+1..5: Apply translation suggestion 1..5
 * - Ctrl+F: Focus and select search bar
 * - Ctrl+Enter: Jump to next untranslated entry
 * - Escape: Close modal or blur active input
 *
 * @param {KeyboardEvent} e - The keydown keyboard event
 */
function toggleKnowledgeSidebarShortcut() {
    if (!dom.knowledgeSidebar) return;
    const isCollapsed = dom.knowledgeSidebar.classList.toggle("collapsed");
    dom.btnToggleKnowledge?.classList.toggle("active", !isCollapsed);
}

function handleModifierShortcut(e) {
    const key = e.key.toLowerCase();
    if (key === "o") {
        e.preventDefault();
        void openFile();
        return true;
    }
    if (key === "s") {
        e.preventDefault();
        void (e.shiftKey ? saveFileAs() : saveFile());
        return true;
    }
    if (key === "w") {
        e.preventDefault();
        void closeCurrentFile();
        return true;
    }
    if (key === "k") {
        e.preventDefault();
        toggleKnowledgeSidebarShortcut();
        return true;
    }
    if (e.key === ",") {
        e.preventDefault();
        void openSettingsModal();
        return true;
    }
    if (["1", "2", "3", "4", "5"].includes(e.key)) {
        const sug = state.currentSuggestions[Number.parseInt(e.key, 10) - 1];
        if (sug) {
            e.preventDefault();
            applySuggestion(sug.target);
            return true;
        }
    }
    if (key === "f") {
        e.preventDefault();
        dom.searchInput.focus();
        dom.searchInput.select();
        return true;
    }
    if (key === "h") {
        e.preventDefault();
        openReplaceModal();
        return true;
    }
    if (e.key === "Enter") {
        e.preventDefault();
        navigateToNextUntranslated();
        return true;
    }
    return false;
}

function handleEscapeShortcut() {
    closeAllMenus();
    const modalClosers = [
        [dom.renameTargetModal, closeRenameTargetModal],
        [dom.replaceModal, closeReplaceModal],
        [dom.settingsModal, closeSettingsModal],
        [dom.syncModal, closeSyncModal],
        [dom.aboutModal, closeAboutModal],
        [dom.appearanceModal, closeAppearanceModal],
    ];
    for (const [modal, closer] of modalClosers) {
        if (modal?.classList.contains("hidden") === false) {
            closer();
            return;
        }
    }
    document.activeElement?.blur();
}

function handleKeyShortcuts(e) {
    if ((e.ctrlKey || e.metaKey) && handleModifierShortcut(e)) {
        return;
    }
    if (e.key === "Escape") {
        handleEscapeShortcut();
        return;
    }
    handleNavigationKeys(e);
}

/**
 * Navigates by a relative step direction (+1 for next, -1 for previous)
 * within visible entries.
 *
 * @param {number} direction - Offset direction (+1 or -1)
 */
function navigateEntry(direction) {
    if (state.visibleEntries.length === 0) return;
    const currentIdx = state.visibleEntries.findIndex(
        (e) => e.id === state.selectedEntryId,
    );
    const newIdx = Math.max(
        0,
        Math.min(state.visibleEntries.length - 1, currentIdx + direction),
    );
    if (state.visibleEntries[newIdx]) {
        selectEntry(state.visibleEntries[newIdx].id);
    }
}

/**
 * Steps to the next or previous entry specifically in tabbed layout view.
 *
 * @param {number} direction - Offset direction (+1 or -1)
 */
function navigateTab(direction) {
    const newIdx = Math.max(
        0,
        Math.min(
            state.visibleEntries.length - 1,
            state.tabEntryIndex + direction,
        ),
    );
    state.tabEntryIndex = newIdx;
    if (state.visibleEntries[newIdx]) {
        selectEntry(state.visibleEntries[newIdx].id);
    }
}

/**
 * Scans for the next untranslated entry in the file and selects it.
 */
function navigateToNextUntranslated() {
    const currentIdx = state.allEntries.findIndex(
        (e) => e.id === state.selectedEntryId,
    );

    // Search forward
    for (let i = currentIdx + 1; i < state.allEntries.length; i++) {
        if (state.allEntries[i].status === "untranslated") {
            state.filter = "all";
            document
                .querySelectorAll(".filter-btn")
                .forEach((b) => b.classList.remove("active"));
            const allBtn = $("filter-all");
            if (allBtn) allBtn.classList.add("active");
            applyFilter();
            selectEntry(state.allEntries[i].id);
            dom.targetEditor.focus();
            return;
        }
    }

    // Wrap around to beginning
    for (let i = 0; i < currentIdx; i++) {
        if (state.allEntries[i].status === "untranslated") {
            state.filter = "all";
            document
                .querySelectorAll(".filter-btn")
                .forEach((b) => b.classList.remove("active"));
            const allBtn = $("filter-all");
            if (allBtn) allBtn.classList.add("active");
            applyFilter();
            selectEntry(state.allEntries[i].id);
            dom.targetEditor.focus();
            return;
        }
    }
}

// Drag and Drop

/**
 * Configures drag-and-drop file import over the entire window.
 */
function handleTauriDragDropPayload(overlay, payload) {
    if (!payload) return;
    if (payload.type === "enter" || payload.type === "over") {
        overlay.classList.add("active");
    } else if (payload.type === "leave") {
        overlay.classList.remove("active");
    } else if (payload.type === "drop") {
        overlay.classList.remove("active");
        if (payload.paths?.length > 0) {
            void openFileByPath(payload.paths[0]);
        }
    }
}

function initDragDrop() {
    const overlay = document.createElement("div");
    overlay.className = "drop-overlay";
    overlay.innerHTML = `
        <div class="drop-overlay-content">
            <h2 data-i18n="dialog.dropTitle">${t("dialog.dropTitle")}</h2>
            <p data-i18n="dialog.dropDesc">${t("dialog.dropDesc")}</p>
        </div>
    `;
    document.body.appendChild(overlay);

    const currentWebview = window.__TAURI__?.webview?.getCurrentWebview?.();
    if (typeof currentWebview?.onDragDropEvent === "function") {
        void currentWebview.onDragDropEvent((event) => {
            handleTauriDragDropPayload(overlay, event.payload);
        });
    }

    let dragCounter = 0;

    document.addEventListener("dragenter", (e) => {
        e.preventDefault();
        dragCounter++;
        overlay.classList.add("active");
    });

    document.addEventListener("dragleave", (e) => {
        e.preventDefault();
        dragCounter = Math.max(0, dragCounter - 1);
        if (dragCounter === 0) {
            overlay.classList.remove("active");
        }
    });

    document.addEventListener("dragover", (e) => {
        e.preventDefault();
    });

    document.addEventListener("drop", async (e) => {
        e.preventDefault();
        dragCounter = 0;
        overlay.classList.remove("active");

        const firstPath = e.dataTransfer?.files?.[0]?.path;
        if (firstPath) {
            await openFileByPath(firstPath);
        }
    });
}

// Initialize

/**
 * Top-level application bootstrap function.
 */
async function init() {
    // Initialize internationalization system
    const currentLang = initI18n();

    // Sync language switcher buttons
    if (dom.langBtnEn)
        dom.langBtnEn.classList.toggle("active", currentLang === "en");
    if (dom.langBtnHu)
        dom.langBtnHu.classList.toggle("active", currentLang === "hu");

    // Initialize window appearance and theme
    initAppearance();

    // Load persisted settings (profile, AI keys, custom window bounds, language)
    try {
        const ver = await invoke("get_app_version");
        if (typeof ver === "string" && ver.trim()) {
            state.appVersion = ver.trim();
        }
    } catch (err) {
        console.debug("Could not query app version:", err);
    }
    onLanguageChange(() => updateAboutVersionLabel());
    await loadAppSettings();
    updateAboutVersionLabel();
    void loadAvailableSpellEngines();
    if (
        state.settings.hu_dict_update_mode === "auto" &&
        state.settings.hu_dict_update_url?.trim()
    ) {
        void checkHuDictionaryUpdates(null, null, true);
    }

    // Initialize event listeners
    initEvents();

    // Sidebar horizontal resizer
    const sidebar = $("entry-list-sidebar");
    if (sidebar) {
        initResizer("resizer-sidebar", sidebar, "horizontal", 200, 500);
    }

    // Source panel vertical resizer
    const sourcePanel = document.querySelector(".source-panel");
    if (sourcePanel) {
        initResizer("resizer-editors", sourcePanel, "vertical", 100, 600);
    }

    // Knowledge sidebar horizontal resizer
    const knowledgeSidebar = $("knowledge-sidebar");
    if (knowledgeSidebar) {
        initResizer(
            "resizer-knowledge",
            knowledgeSidebar,
            "horizontal",
            200,
            500,
        );
    }
}

// Ensure DOM is ready before executing initialization
if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", () => {
        void init();
    });
} else {
    void init();
}

// Crowdin and Weblate Multi-Project Integration

let selectedRemoteFileId = "";
let selectedRemoteFileLabel = "";

function readCrowdinProjectsFromDOM() {
    if (!dom.crowdinProjectsList) return state.settings.crowdin_projects || [];
    const list = [];
    dom.crowdinProjectsList
        .querySelectorAll(".provider-card")
        .forEach((card, idx) => {
            list.push({
                id: card.dataset.crowdinId || `crowdin_${idx + 1}`,
                name:
                    card
                        .querySelector('input[data-field="name"]')
                        ?.value.trim() || `Crowdin Projekt ${idx + 1}`,
                enabled: Boolean(
                    card.querySelector('input[data-field="enabled"]')?.checked,
                ),
                project_id:
                    card
                        .querySelector('input[data-field="project_id"]')
                        ?.value.trim() || "",
                token:
                    card
                        .querySelector('input[data-field="token"]')
                        ?.value.trim() || "",
            });
        });
    return list;
}

function readWeblateProjectsFromDOM() {
    if (!dom.weblateProjectsList) return state.settings.weblate_projects || [];
    const list = [];
    dom.weblateProjectsList
        .querySelectorAll(".provider-card")
        .forEach((card, idx) => {
            list.push({
                id: card.dataset.weblateId || `weblate_${idx + 1}`,
                name:
                    card
                        .querySelector('input[data-field="name"]')
                        ?.value.trim() || `Weblate Projekt ${idx + 1}`,
                enabled: Boolean(
                    card.querySelector('input[data-field="enabled"]')?.checked,
                ),
                url:
                    card
                        .querySelector('input[data-field="url"]')
                        ?.value.trim() || "https://hosted.weblate.org",
                token:
                    card
                        .querySelector('input[data-field="token"]')
                        ?.value.trim() || "",
                project:
                    card
                        .querySelector('input[data-field="project"]')
                        ?.value.trim() || "",
                component:
                    card
                        .querySelector('input[data-field="component"]')
                        ?.value.trim() || "",
            });
        });
    return list;
}

function populateSettingsCrowdin(overrideList = null) {
    if (!dom.crowdinProjectsList) return;
    const list =
        overrideList ||
        (Array.isArray(state.settings.crowdin_projects) &&
        state.settings.crowdin_projects.length > 0
            ? state.settings.crowdin_projects
            : []);
    dom.crowdinProjectsList.innerHTML = "";

    list.forEach((p, idx) => {
        const card = document.createElement("div");
        card.className = `provider-card${p.enabled ? " is-enabled" : ""}`;
        card.dataset.crowdinId = p.id || `crowdin_${idx + 1}`;
        card.innerHTML = `
            <div class="provider-card-header">
                <label class="provider-toggle" title="Aktív">
                    <input type="checkbox" data-field="enabled" ${p.enabled ? "checked" : ""} />
                    <span class="provider-toggle-slider"></span>
                </label>
                <input type="text" class="form-input provider-name-input" data-field="name" value="${escapeHtml(p.name || "")}" placeholder="Projekt neve (pl. Spyder)" />
                <button type="button" class="btn-secondary btn-card-test" style="margin-left: auto; font-size: 12px; padding: 4px 10px;">Teszt</button>
                ${list.length > 1 ? '<button type="button" class="recent-item-del btn-card-del" title="Projekt eltávolítása">×</button>' : ""}
            </div>
            <div class="provider-fields-grid two-cols">
                <div class="provider-field">
                    <label>Project ID</label>
                    <input type="text" class="form-input" data-field="project_id" value="${escapeHtml(p.project_id || "")}" placeholder="pl. 123456" />
                </div>
                <div class="provider-field">
                    <label>API Token</label>
                    <input type="password" class="form-input" data-field="token" value="${escapeHtml(p.token || "")}" placeholder="Crowdin Personal Access Token" />
                </div>
            </div>
            <div class="form-help card-test-status" style="margin-top: 6px;"></div>
        `;
        const toggleInput = card.querySelector('input[data-field="enabled"]');
        toggleInput?.addEventListener("change", () =>
            card.classList.toggle("is-enabled", toggleInput.checked),
        );

        const statusEl = card.querySelector(".card-test-status");
        card.querySelector(".btn-card-test")?.addEventListener(
            "click",
            async () => {
                if (statusEl) statusEl.textContent = "⏳ Kapcsolódás…";
                try {
                    const res = await invoke("test_crowdin_connection", {
                        token:
                            card
                                .querySelector('input[data-field="token"]')
                                ?.value.trim() || "",
                        projectId:
                            card
                                .querySelector('input[data-field="project_id"]')
                                ?.value.trim() || "",
                    });
                    if (statusEl) statusEl.textContent = `✅ ${res}`;
                } catch (err) {
                    if (statusEl) statusEl.textContent = `❌ ${String(err)}`;
                }
            },
        );

        card.querySelector(".btn-card-del")?.addEventListener("click", () => {
            const cur = readCrowdinProjectsFromDOM().filter(
                (_, i) => i !== idx,
            );
            populateSettingsCrowdin(cur);
        });

        dom.crowdinProjectsList.appendChild(card);
    });
}

function populateSettingsWeblate(overrideList = null) {
    if (!dom.weblateProjectsList) return;
    const list =
        overrideList ||
        (Array.isArray(state.settings.weblate_projects) &&
        state.settings.weblate_projects.length > 0
            ? state.settings.weblate_projects
            : []);
    dom.weblateProjectsList.innerHTML = "";

    list.forEach((w, idx) => {
        const card = document.createElement("div");
        card.className = `provider-card${w.enabled ? " is-enabled" : ""}`;
        card.dataset.weblateId = w.id || `weblate_${idx + 1}`;
        card.innerHTML = `
            <div class="provider-card-header">
                <label class="provider-toggle" title="Aktív">
                    <input type="checkbox" data-field="enabled" ${w.enabled ? "checked" : ""} />
                    <span class="provider-toggle-slider"></span>
                </label>
                <input type="text" class="form-input provider-name-input" data-field="name" value="${escapeHtml(w.name || "")}" placeholder="Projekt neve (pl. Spyder)" />
                <button type="button" class="btn-secondary btn-card-test" style="margin-left: auto; font-size: 12px; padding: 4px 10px;">Teszt</button>
                ${list.length > 1 ? '<button type="button" class="recent-item-del btn-card-del" title="Projekt eltávolítása">×</button>' : ""}
            </div>
            <div class="provider-fields-grid two-cols">
                <div class="provider-field">
                    <label>Szerver URL</label>
                    <input type="text" class="form-input" data-field="url" value="${escapeHtml(w.url || "https://hosted.weblate.org")}" placeholder="https://hosted.weblate.org" />
                </div>
                <div class="provider-field">
                    <label>API Token</label>
                    <input type="password" class="form-input" data-field="token" value="${escapeHtml(w.token || "")}" placeholder="Weblate API Token" />
                </div>
                <div class="provider-field">
                    <label>Projekt (slug)</label>
                    <input type="text" class="form-input" data-field="project" value="${escapeHtml(w.project || "")}" placeholder="pl. translatorapp" />
                </div>
                <div class="provider-field">
                    <label>Komponens (slug)</label>
                    <input type="text" class="form-input" data-field="component" value="${escapeHtml(w.component || "")}" placeholder="pl. app" />
                </div>
            </div>
            <div class="form-help card-test-status" style="margin-top: 6px;"></div>
        `;
        const toggleInput = card.querySelector('input[data-field="enabled"]');
        toggleInput?.addEventListener("change", () =>
            card.classList.toggle("is-enabled", toggleInput.checked),
        );

        const statusEl = card.querySelector(".card-test-status");
        card.querySelector(".btn-card-test")?.addEventListener(
            "click",
            async () => {
                if (statusEl) statusEl.textContent = "⏳ Kapcsolódás…";
                try {
                    const res = await invoke("test_weblate_connection", {
                        url:
                            card
                                .querySelector('input[data-field="url"]')
                                ?.value.trim() || "https://hosted.weblate.org",
                        token:
                            card
                                .querySelector('input[data-field="token"]')
                                ?.value.trim() || "",
                        project:
                            card
                                .querySelector('input[data-field="project"]')
                                ?.value.trim() || "",
                        component:
                            card
                                .querySelector('input[data-field="component"]')
                                ?.value.trim() || "",
                    });
                    if (statusEl) statusEl.textContent = `✅ ${res}`;
                } catch (err) {
                    if (statusEl) statusEl.textContent = `❌ ${String(err)}`;
                }
            },
        );

        card.querySelector(".btn-card-del")?.addEventListener("click", () => {
            const cur = readWeblateProjectsFromDOM().filter(
                (_, i) => i !== idx,
            );
            populateSettingsWeblate(cur);
        });

        dom.weblateProjectsList.appendChild(card);
    });
}

function formatSyncProjectSuffix(platform, item) {
    if (platform === "weblate") {
        return item.project
            ? ` (${item.project}/${item.component})`
            : " (üres)";
    }
    return item.project_id ? ` (#${item.project_id})` : " (üres)";
}

function populateSyncProjectOptions() {
    if (!dom.syncProjectSelect || !dom.syncPlatformSelect) return;
    const platform = dom.syncPlatformSelect.value;
    dom.syncProjectSelect.innerHTML = "";
    const list =
        platform === "weblate"
            ? state.settings.weblate_projects || []
            : state.settings.crowdin_projects || [];

    list.forEach((item, idx) => {
        const opt = document.createElement("option");
        opt.value = String(idx);
        const prefix = item.enabled ? "✓ " : "";
        const projName = item.name || "Projekt " + String(idx + 1);
        const suffix = formatSyncProjectSuffix(platform, item);
        opt.textContent = `${prefix}${projName}${suffix}`;
        dom.syncProjectSelect.appendChild(opt);
    });

    const firstEnabledIdx = list.findIndex((p) => p.enabled);
    if (firstEnabledIdx >= 0) {
        dom.syncProjectSelect.value = String(firstEnabledIdx);
    }
}

function getSelectedSyncProject() {
    const platform = dom.syncPlatformSelect?.value || "crowdin";
    const idx = Number.parseInt(dom.syncProjectSelect?.value || "0", 10) || 0;
    const list =
        platform === "weblate"
            ? state.settings.weblate_projects || []
            : state.settings.crowdin_projects || [];
    return { platform, project: list[idx] || {} };
}

function migrateDefaultOfflineModels() {
    const m = state.settings.offline_models;
    if (
        Array.isArray(m) &&
        m[0]?.name === "Ollama" &&
        m[2]?.name === "Offline Model 3" &&
        !m[2]?.endpoint
    ) {
        m[0] = {
            ...m[0],
            name: "llama-cpp",
            endpoint: "http://localhost:8080/v1",
            model: "",
        };
        m[2] = {
            ...m[2],
            name: "Ollama",
            endpoint: "http://localhost:11434",
            model: "llama3.1",
        };
    }
    const p = state.settings.ai_providers;
    if (Array.isArray(p)) {
        const legacyNames = {
            "Egyedi 1 (pl. Muse)": "Egyéni 1",
            "Egyedi 2 (pl. Llama)": "Egyéni 2",
            "Egyedi 1": "Egyéni 1",
            "Egyedi 2": "Egyéni 2",
            "Egyedi 3": "Egyéni 3",
        };
        p.forEach((item) => {
            if (item?.is_custom && legacyNames[item.name]) {
                item.name = legacyNames[item.name];
            }
        });
    }
}

function updateSyncModalHeading(platform) {
    if (!dom.syncTitle) return;
    const isEn = document.documentElement.lang === "en";
    if (platform === "weblate") {
        dom.syncTitle.textContent = isEn
            ? "Weblate Sync"
            : "Weblate Szinkronizálás";
    } else {
        dom.syncTitle.textContent = isEn
            ? "Crowdin Sync"
            : "Crowdin Szinkronizálás";
    }
}

function openSyncModal(forcedPlatform = null) {
    if (!dom.syncModal) return;
    let platform = forcedPlatform;
    if (!platform) {
        const hasWeblate = (state.settings.weblate_projects || []).some(
            (p) => p.enabled,
        );
        const hasCrowdin = (state.settings.crowdin_projects || []).some(
            (p) => p.enabled,
        );
        platform = hasWeblate && !hasCrowdin ? "weblate" : "crowdin";
    }
    if (dom.syncPlatformSelect) {
        dom.syncPlatformSelect.value = platform;
    }
    updateSyncModalHeading(platform);
    populateSyncProjectOptions();
    if (dom.syncTargetLang) {
        dom.syncTargetLang.value =
            state.currentFile?.target_lang ||
            state.settings.default_target_lang ||
            "hu";
    }
    if (dom.syncStatusMsg) dom.syncStatusMsg.textContent = "";
    if (dom.syncRemoteList) {
        dom.syncRemoteList.innerHTML = `<div class="menu-empty-hint">Kattints a „Lista frissítése” gombra a távoli fájlok/nyelvek lekéréséhez.</div>`;
    }
    selectedRemoteFileId = "";
    selectedRemoteFileLabel = "";
    showModalSafely(dom.syncModal);
}

function closeSyncModal() {
    closeModalSafely(dom.syncModal);
}

function createSyncRemoteItemButton(item, platform) {
    const btn = document.createElement("button");
    btn.type = "button";
    btn.className = "settings-recent-item";
    btn.style.width = "100%";
    btn.style.border = "none";
    btn.style.background = "transparent";
    btn.style.cursor = "pointer";
    btn.style.textAlign = "left";
    btn.innerHTML = `
        <span class="recent-item-name">${escapeHtml(item.label)}</span>
        <span class="provider-badge">${escapeHtml(item.extra || item.id)}</span>
    `;
    btn.addEventListener("click", () => {
        dom.syncRemoteList
            ?.querySelectorAll(".settings-recent-item")
            .forEach((el) => {
                el.style.outline = "";
            });
        btn.style.outline = "2px solid var(--accent)";
        selectedRemoteFileId = item.id;
        selectedRemoteFileLabel = item.label;
        if (platform === "weblate" && dom.syncTargetLang) {
            dom.syncTargetLang.value = item.id;
        }
    });
    return btn;
}

async function refreshSyncRemoteList() {
    if (!dom.syncRemoteList || !dom.syncPlatformSelect) return;
    const { platform, project } = getSelectedSyncProject();
    if (dom.syncStatusMsg) dom.syncStatusMsg.textContent = "⏳ Lista lekérése…";
    dom.syncRemoteList.innerHTML = "";
    selectedRemoteFileId = "";
    selectedRemoteFileLabel = "";

    try {
        const items =
            platform === "weblate"
                ? await invoke("weblate_list_translations", {
                      url: project.url || "https://hosted.weblate.org",
                      token: project.token || "",
                      project: project.project || "",
                      component: project.component || "",
                  })
                : await invoke("crowdin_list_files", {
                      token: project.token || "",
                      projectId: project.project_id || "",
                  });

        if (!items?.length) {
            dom.syncRemoteList.innerHTML = `<div class="menu-empty-hint">Nincs találat.</div>`;
            if (dom.syncStatusMsg)
                dom.syncStatusMsg.textContent = "Üres lista.";
            return;
        }

        items.forEach((item) => {
            dom.syncRemoteList.appendChild(
                createSyncRemoteItemButton(item, platform),
            );
        });

        if (dom.syncStatusMsg)
            dom.syncStatusMsg.textContent = `✅ ${items.length} elem betöltve.`;
    } catch (err) {
        if (dom.syncStatusMsg)
            dom.syncStatusMsg.textContent = `❌ ${String(err)}`;
    }
}

function stripTrailingParenLabel(rawLabel) {
    const base = rawLabel.split(/[\\/]/).pop() || "";
    if (!base.endsWith(")")) return base;
    const openIdx = base.lastIndexOf("(");
    return openIdx > 0 ? base.slice(0, openIdx).trimEnd() : base;
}

async function handleSyncPullAction() {
    const { platform, project } = getSelectedSyncProject();
    const targetLang = dom.syncTargetLang?.value.trim() || "hu";
    if (platform === "crowdin" && !selectedRemoteFileId) {
        if (dom.syncStatusMsg)
            dom.syncStatusMsg.textContent =
                "⚠️ Válassz ki egy fájlt a listából!";
        return;
    }
    const defaultName = selectedRemoteFileLabel
        ? stripTrailingParenLabel(selectedRemoteFileLabel)
        : `${targetLang}.po`;
    const destPath = await saveDialog({ defaultPath: defaultName });
    if (!destPath) return;

    if (dom.syncStatusMsg) dom.syncStatusMsg.textContent = "⏳ Letöltés…";
    try {
        if (platform === "weblate") {
            await invoke("weblate_pull_file", {
                langCode: selectedRemoteFileId || targetLang,
                destPath,
                url: project.url || "https://hosted.weblate.org",
                token: project.token || "",
                project: project.project || "",
                component: project.component || "",
            });
        } else {
            await invoke("crowdin_pull_file", {
                fileId: selectedRemoteFileId,
                targetLang,
                destPath,
                token: project.token || "",
                projectId: project.project_id || "",
            });
        }
        closeSyncModal();
        await openFileByPath(destPath);
    } catch (err) {
        if (dom.syncStatusMsg)
            dom.syncStatusMsg.textContent = `❌ ${String(err)}`;
    }
}

async function handleSyncPushAction() {
    if (!state.currentFile?.path) {
        if (dom.syncStatusMsg)
            dom.syncStatusMsg.textContent =
                "⚠️ Nincs megnyitott fájl a feltöltéshez!";
        return;
    }
    const { platform, project } = getSelectedSyncProject();
    const targetLang =
        dom.syncTargetLang?.value.trim() ||
        state.currentFile.target_lang ||
        "hu";
    if (platform === "crowdin" && !selectedRemoteFileId) {
        if (dom.syncStatusMsg)
            dom.syncStatusMsg.textContent =
                "⚠️ Válassz ki egy célfájlt a Crowdin listából!";
        return;
    }
    if (dom.syncStatusMsg) dom.syncStatusMsg.textContent = "⏳ Feltöltés…";
    try {
        await invoke("save_file", { path: state.currentFile.path });
        const msg =
            platform === "weblate"
                ? await invoke("weblate_push_file", {
                      langCode: selectedRemoteFileId || targetLang,
                      sourcePath: state.currentFile.path,
                      url: project.url || "https://hosted.weblate.org",
                      token: project.token || "",
                      project: project.project || "",
                      component: project.component || "",
                  })
                : await invoke("crowdin_push_file", {
                      fileId: selectedRemoteFileId,
                      targetLang,
                      sourcePath: state.currentFile.path,
                      token: project.token || "",
                      projectId: project.project_id || "",
                  });
        if (dom.syncStatusMsg) dom.syncStatusMsg.textContent = `✅ ${msg}`;
    } catch (err) {
        if (dom.syncStatusMsg)
            dom.syncStatusMsg.textContent = `❌ ${String(err)}`;
    }
}

function initIntegrationEvents() {
    dom.btnAddCrowdinProject?.addEventListener("click", () => {
        const cur = readCrowdinProjectsFromDOM();
        cur.push({
            id: `crowdin_${Date.now()}`,
            name: `Crowdin Projekt ${cur.length + 1}`,
            enabled: false,
            project_id: "",
            token: "",
        });
        populateSettingsCrowdin(cur);
    });

    dom.btnAddWeblateProject?.addEventListener("click", () => {
        const cur = readWeblateProjectsFromDOM();
        cur.push({
            id: `weblate_${Date.now()}`,
            name: `Weblate Projekt ${cur.length + 1}`,
            enabled: false,
            url: "https://hosted.weblate.org",
            token: "",
            project: "",
            component: "",
        });
        populateSettingsWeblate(cur);
    });

    dom.syncPlatformSelect?.addEventListener("change", () => {
        populateSyncProjectOptions();
        if (dom.syncRemoteList) {
            dom.syncRemoteList.innerHTML = `<div class="menu-empty-hint">Kattints a „Lista frissítése” gombra a távoli fájlok/nyelvek lekéréséhez.</div>`;
        }
        selectedRemoteFileId = "";
        selectedRemoteFileLabel = "";
    });

    dom.btnCloseSync?.addEventListener("click", closeSyncModal);
    dom.syncModal?.addEventListener("click", (e) => {
        if (e.target === dom.syncModal) closeSyncModal();
    });
    dom.btnSyncRefresh?.addEventListener(
        "click",
        () => void refreshSyncRemoteList(),
    );
    dom.btnSyncPull?.addEventListener(
        "click",
        () => void handleSyncPullAction(),
    );
    dom.btnSyncPush?.addEventListener(
        "click",
        () => void handleSyncPushAction(),
    );

    initReplaceModalEvents();
}

// Plural Forms, QA Validation, POT Merge, and Find & Replace

function getExpectedPluralCount(entry) {
    const headerForms = state.currentFile?.metadata?.["Plural-Forms"] || "";
    const match = /nplurals=(\d+)/.exec(headerForms);
    const parsed = match ? Number.parseInt(match[1], 10) : 2;
    const fromHeader = Number.isFinite(parsed)
        ? Math.min(6, Math.max(2, parsed))
        : 2;
    const existingLen = Array.isArray(entry?.plural_targets)
        ? entry.plural_targets.length
        : 0;
    return Math.max(fromHeader, existingLen, 2);
}

function getNormalizedPluralArray(entry) {
    const count = getExpectedPluralCount(entry);
    const existing = Array.isArray(entry?.plural_targets)
        ? entry.plural_targets
        : [];
    const forms = [];
    for (let i = 0; i < count; i++) {
        if (i === 0) {
            forms.push(existing[0] ?? entry?.target ?? "");
        } else {
            forms.push(existing[i] ?? "");
        }
    }
    return forms;
}

function getActivePluralTargetText(entry) {
    if (!entry) return "";
    if (!entry.plural_source) return entry.target || "";
    const forms = getNormalizedPluralArray(entry);
    return forms[state.activePluralIndex] ?? "";
}

function getPluralTabLabel(idx) {
    const isEn = document.documentElement.lang === "en";
    if (idx === 0) return isEn ? "[0] Singular" : "[0] Egyes szám";
    if (idx === 1) return isEn ? "[1] Plural" : "[1] Többes szám";
    return isEn ? `[${idx}] Form #${idx + 1}` : `[${idx}] Alak #${idx + 1}`;
}

async function switchPluralTab(entryId, nextIdx) {
    if (nextIdx === state.activePluralIndex) return;
    if (state.saveDebounce) {
        clearTimeout(state.saveDebounce);
        state.saveDebounce = null;
        if (state.selectedEntryId && dom.targetEditor) {
            await updateEntryTarget(
                state.selectedEntryId,
                dom.targetEditor.value,
            );
        }
    }
    state.activePluralIndex = nextIdx;
    dom.pluralTabsBar
        ?.querySelectorAll(".plural-tab-btn")
        .forEach((btn, idx) => {
            btn.classList.toggle("active", idx === nextIdx);
        });
    const latest = state.allEntries.find((e) => e.id === entryId);
    if (!latest) return;
    const nextVal = getActivePluralTargetText(latest);
    if (dom.targetEditor) dom.targetEditor.value = nextVal;
    if (dom.tabTargetEditor) dom.tabTargetEditor.value = nextVal;
    runQaValidation(latest, nextVal);
    void triggerSpellCheck(nextVal);
}

function renderPluralEditorControls(entry) {
    const hasPlural = Boolean(entry?.plural_source);
    if (dom.pluralSourceBox) {
        dom.pluralSourceBox.classList.toggle("hidden", !hasPlural);
    }
    if (dom.pluralSourceText) {
        dom.pluralSourceText.textContent = hasPlural ? entry.plural_source : "";
    }
    if (!dom.pluralTabsBar) return;
    dom.pluralTabsBar.innerHTML = "";
    dom.pluralTabsBar.classList.toggle("hidden", !hasPlural);
    if (!hasPlural) return;

    const count = getExpectedPluralCount(entry);
    for (let i = 0; i < count; i++) {
        const btn = document.createElement("button");
        btn.type = "button";
        btn.className =
            i === state.activePluralIndex
                ? "plural-tab-btn active"
                : "plural-tab-btn";
        btn.textContent = getPluralTabLabel(i);
        btn.addEventListener("click", () => {
            void switchPluralTab(entry.id, i);
        });
        dom.pluralTabsBar.appendChild(btn);
    }
}

const QA_PRINTF_RE = /%(?:\d+\$)?[+-]?\d*(?:\.\d+)?[sdifuxXoegcp]/g;
const QA_BRACE_RE = /\{\{[^{}\s]{1,64}\}\}|%?\{[^{}\s]{1,64}\}/g;
const QA_HTML_TAG_RE = /<\/?[a-zA-Z][a-zA-Z0-9:-]{0,30}(?:\s[^<>]{0,80})?\/?>/g;

function countRegexTokens(regex, text) {
    const counts = new Map();
    regex.lastIndex = 0;
    let match = regex.exec(text);
    while (match !== null) {
        const token = match[0];
        counts.set(token, (counts.get(token) || 0) + 1);
        match = regex.exec(text);
    }
    return counts;
}

function collectMissingTokens(regex, sourceStr, targetStr, warnings, label) {
    const srcCounts = countRegexTokens(regex, sourceStr);
    const tgtCounts = countRegexTokens(regex, targetStr);
    for (const [token, needed] of srcCounts.entries()) {
        const found = tgtCounts.get(token) || 0;
        if (found < needed) {
            warnings.push(`${label}: ${token}`);
        }
    }
}

function renderQaWarnings(warnings) {
    if (!dom.qaSidebarCount || !dom.qaSidebarBody) return;
    dom.qaSidebarCount.textContent = String(warnings.length);
    dom.qaSidebarCount.classList.toggle("has-errors", warnings.length > 0);
    dom.qaSidebarBody.innerHTML = "";

    if (warnings.length === 0) {
        const okDiv = document.createElement("div");
        okDiv.className = "spell-ok-msg";
        okDiv.textContent = `✓ ${t("knowledge.qaOk")}`;
        dom.qaSidebarBody.appendChild(okDiv);
        return;
    }

    for (const msg of warnings) {
        const item = document.createElement("div");
        item.className = "qa-warning-item";
        item.textContent = `⚠ ${msg}`;
        dom.qaSidebarBody.appendChild(item);
    }
}

function runQaValidation(entry, targetText) {
    if (!dom.qaSidebarBody || !dom.qaSidebarCount) return;
    if (!entry || !targetText?.trim()) {
        renderQaWarnings([]);
        return;
    }

    const usePlural =
        Boolean(entry.plural_source) && state.activePluralIndex > 0;
    const activeSource = (usePlural ? entry.plural_source : entry.source) || "";
    const isEn = document.documentElement.lang === "en";
    const missingLabel = isEn ? "Missing placeholder" : "Hiányzó helyőrző";
    const tagLabel = isEn ? "Missing HTML/XML tag" : "Hiányzó HTML/XML elem";

    const warnings = [];
    collectMissingTokens(
        QA_PRINTF_RE,
        activeSource,
        targetText,
        warnings,
        missingLabel,
    );
    collectMissingTokens(
        QA_BRACE_RE,
        activeSource,
        targetText,
        warnings,
        missingLabel,
    );
    collectMissingTokens(
        QA_HTML_TAG_RE,
        activeSource,
        targetText,
        warnings,
        tagLabel,
    );

    if (activeSource.startsWith("\n") !== targetText.startsWith("\n")) {
        warnings.push(
            isEn
                ? String.raw`Leading newline (\n) mismatch`
                : String.raw`Kezdő sortörés (\n) eltérés a forráshoz képest`,
        );
    }
    if (activeSource.endsWith("\n") !== targetText.endsWith("\n")) {
        warnings.push(
            isEn
                ? String.raw`Trailing newline (\n) mismatch`
                : String.raw`Záró sortörés (\n) eltérés a forráshoz képest`,
        );
    }

    renderQaWarnings(warnings);
}

async function handleUpdateFromPot() {
    if (state.currentFile?.format !== "po") return;
    try {
        const potPath = await openDialog({
            multiple: false,
            filters: [
                {
                    name: "POT / PO (*.pot, *.po)",
                    extensions: ["pot", "po"],
                },
            ],
        });
        if (!potPath || typeof potPath !== "string") return;
        const updated = await invoke("update_from_pot", {
            filePath: state.currentFile.path,
            potPath,
        });
        loadFile(updated);
        updateDirtyState(true);
    } catch (err) {
        console.error("Failed to update from POT:", err);
        alert(`Hiba a POT sablonból történő frissítéskor: ${err}`);
    }
}

function openReplaceModal() {
    if (!state.currentFile || !dom.replaceModal) return;
    if (dom.replaceStatusMsg) dom.replaceStatusMsg.textContent = "";
    showModalSafely(dom.replaceModal);
    dom.inputReplaceFind?.focus();
    dom.inputReplaceFind?.select();
}

function closeReplaceModal() {
    closeModalSafely(dom.replaceModal);
}

function setReplaceStatus(message) {
    if (dom.replaceStatusMsg) {
        dom.replaceStatusMsg.textContent = message;
    }
}

async function applyReplaceResults(updated) {
    state.currentFile = updated;
    state.allEntries = updated.entries || [];
    updateDirtyState(Boolean(updated.is_dirty));
    applyFilter();
    if (state.selectedEntryId) {
        selectEntry(state.selectedEntryId);
    }
    await updateStats();
}

async function executeReplaceAction(singleOnly) {
    if (!state.currentFile) return;
    const findText = dom.inputReplaceFind?.value || "";
    const isEn = document.documentElement.lang === "en";

    if (!findText) {
        setReplaceStatus(
            isEn ? "⚠ Enter text to find." : "⚠ Adja meg a keresendő szöveget.",
        );
        return;
    }

    const entryId = singleOnly ? state.selectedEntryId : null;
    if (singleOnly && !entryId) return;

    try {
        const updated = await invoke("replace_in_targets", {
            filePath: state.currentFile.path,
            findText,
            replaceText: dom.inputReplaceWith?.value || "",
            caseSensitive: Boolean(dom.inputReplaceCase?.checked),
            entryId,
        });
        await applyReplaceResults(updated);
        setReplaceStatus(
            isEn ? "✅ Replacement completed." : "✅ A csere végrehajtva.",
        );
    } catch (err) {
        setReplaceStatus(`❌ ${String(err)}`);
    }
}

function initReplaceModalEvents() {
    dom.btnCloseReplace?.addEventListener("click", closeReplaceModal);
    dom.replaceModal?.addEventListener("click", (e) => {
        if (e.target === dom.replaceModal) closeReplaceModal();
    });
    dom.btnReplaceCurrent?.addEventListener("click", () => {
        void executeReplaceAction(true);
    });
    dom.btnReplaceAll?.addEventListener("click", () => {
        void executeReplaceAction(false);
    });
    dom.inputReplaceWith?.addEventListener("keydown", (e) => {
        if (e.key === "Enter") {
            e.preventDefault();
            void executeReplaceAction(true);
        }
    });
}

// =========================================================================
// External Hungarian Dictionary / Terminology Drawer
// =========================================================================

function isHungarianTarget(file) {
    if (!file) return false;
    const tgt = (
        file.target_lang ||
        state.settings?.default_target_lang ||
        ""
    ).trim();
    return /^hu([-_]|$)/i.test(tgt);
}

async function ensureHuDictionaryLoaded(forceReload = false) {
    if (state.huDictionary.loaded && !forceReload) {
        return state.huDictionary;
    }
    try {
        const res = await invoke("load_hu_dictionary");
        state.huDictionary = {
            loaded: true,
            directory: res.directory || "",
            files: res.files || [],
            entries: res.entries || [],
        };
    } catch (err) {
        console.error("Failed to load Hungarian dictionary:", err);
        state.huDictionary = {
            loaded: true,
            directory: "",
            files: [],
            entries: [],
        };
    }
    return state.huDictionary;
}

function escapeRegExpForDict(str) {
    return str.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

function findHuDictionaryMatches(sourceText) {
    const clean = (sourceText || "").trim();
    if (!clean || !state.huDictionary.entries.length) return [];

    // Strip mnemonic accelerator '&' (e.g. "h&otkeys" -> "hotkeys", "C&heck" -> "Check")
    const normalized = clean
        .replace(/&&/g, " ")
        .replace(/&([a-z0-9])/gi, "$1");
    const lower = normalized.toLowerCase();
    const matches = [];

    for (const item of state.huDictionary.entries) {
        const term = (item.en || "").trim();
        if (!term) continue;
        const escaped = escapeRegExpForDict(term.toLowerCase());
        const re = new RegExp(
            `(?:^|[^a-z0-9_])${escaped}(?:$|[^a-z0-9_])`,
            "i",
        );
        if (re.test(lower)) {
            matches.push(item);
        }
    }

    matches.sort((a, b) => {
        const lenDiff = b.en.length - a.en.length;
        if (lenDiff !== 0) return lenDiff;
        return a.en.localeCompare(b.en);
    });

    return matches;
}

function formatDictNoteHtml(note) {
    let safe = escapeHtml(note || "");
    safe = safe.replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>");
    safe = safe.replace(/\*([^*]+)\*/g, "<em>$1</em>");
    return safe;
}

function insertHuDictTranslation(text) {
    const isTabbed =
        document
            .getElementById("layout-tabs-view")
            ?.classList.contains("active") && dom.tabTargetEditor;
    const editor = isTabbed ? dom.tabTargetEditor : dom.targetEditor;
    if (!editor || !text) return;

    const start = editor.selectionStart ?? editor.value.length;
    const end = editor.selectionEnd ?? editor.value.length;
    const current = editor.value;

    if (!current.trim()) {
        editor.value = text;
    } else {
        editor.value = current.slice(0, start) + text + current.slice(end);
        const cursorPos = start + text.length;
        editor.setSelectionRange(cursorPos, cursorPos);
    }

    editor.focus();
    editor.dispatchEvent(new Event("input", { bubbles: true }));
}

function renderHuDictionaryPanel(entryOverride = undefined) {
    const active = isHungarianTarget(state.currentFile);
    if (!active) {
        dom.btnHuDictionary?.classList.add("hidden");
        dom.huDictionaryDrawer?.classList.add("hidden");
        return;
    }

    dom.btnHuDictionary?.classList.remove("hidden");

    const entry =
        entryOverride !== undefined
            ? entryOverride
            : state.allEntries.find((e) => e.id === state.selectedEntryId) ||
              null;

    const autoMatches = entry ? findHuDictionaryMatches(entry.source) : [];

    if (dom.huDictBtnCount) {
        dom.huDictBtnCount.textContent = String(autoMatches.length);
        dom.huDictBtnCount.classList.toggle("hidden", autoMatches.length === 0);
    }

    if (!state.huDictOpen || !dom.huDictionaryDrawer) {
        dom.huDictionaryDrawer?.classList.add("hidden");
        dom.btnHuDictionary?.classList.remove("active");
        return;
    }

    dom.huDictionaryDrawer.classList.remove("hidden");
    dom.btnHuDictionary?.classList.add("active");

    if (dom.huDictFileInfo) {
        const files = state.huDictionary.files;
        dom.huDictFileInfo.textContent = files.length
            ? `${files.join(", ")} (${state.huDictionary.entries.length})`
            : t("huDict.noFilesShort");
        dom.huDictFileInfo.title = state.huDictionary.directory || "";
    }

    if (!dom.huDictBody) return;

    if (!state.huDictionary.entries.length) {
        dom.huDictMatchBadge.textContent = "0";
        dom.huDictBody.innerHTML = `<div class="hu-dict-empty">${escapeHtml(t("huDict.emptyDirectory", { dir: state.huDictionary.directory || "dictionaries/" }))}</div>`;
        return;
    }

    const query = (dom.huDictSearch?.value || "").trim().toLowerCase();
    let rows = [];
    if (query) {
        rows = state.huDictionary.entries.filter(
            (item) =>
                item.en.toLowerCase().includes(query) ||
                item.hu.toLowerCase().includes(query) ||
                item.domain.toLowerCase().includes(query) ||
                item.note.toLowerCase().includes(query) ||
                item.pos.toLowerCase().includes(query),
        );
    } else if (state.huDictShowAll) {
        rows = state.huDictionary.entries;
    } else {
        rows = autoMatches;
    }

    if (dom.huDictMatchBadge) {
        dom.huDictMatchBadge.textContent = String(rows.length);
    }
    if (dom.btnHuDictAll) {
        dom.btnHuDictAll.classList.toggle(
            "active",
            state.huDictShowAll && !query,
        );
    }

    if (!rows.length) {
        dom.huDictBody.innerHTML = `<div class="hu-dict-empty">${escapeHtml(query ? t("huDict.noSearchResults") : t("huDict.noAutoMatches"))}</div>`;
        return;
    }

    const rowsHtml = rows
        .map(
            (item) => `
        <tr>
            <td class="hu-dict-col-en">${escapeHtml(item.en)}</td>
            <td class="hu-dict-col-pos">${item.pos ? `<span class="hu-dict-pos-badge">${escapeHtml(item.pos)}</span>` : ""}</td>
            <td class="hu-dict-col-hu">
                <button type="button" class="hu-dict-insert-btn" data-hu-text="${escapeHtml(item.hu)}" title="${escapeHtml(t("huDict.insertHint"))}">${escapeHtml(item.hu)}</button>
            </td>
            <td class="hu-dict-col-domain">${item.domain ? `<span class="hu-dict-domain-badge">${escapeHtml(item.domain)}</span>` : ""}</td>
            <td class="hu-dict-col-note">${formatDictNoteHtml(item.note)}</td>
        </tr>`,
        )
        .join("");

    dom.huDictBody.innerHTML = `
        <table class="hu-dict-table">
            <thead>
                <tr>
                    <th>${escapeHtml(t("huDict.colEn"))}</th>
                    <th>${escapeHtml(t("huDict.colPos"))}</th>
                    <th>${escapeHtml(t("huDict.colHu"))}</th>
                    <th>${escapeHtml(t("huDict.colDomain"))}</th>
                    <th>${escapeHtml(t("huDict.colNote"))}</th>
                </tr>
            </thead>
            <tbody>${rowsHtml}</tbody>
        </table>
    `;

    dom.huDictBody.querySelectorAll(".hu-dict-insert-btn").forEach((btn) => {
        btn.addEventListener("click", () => {
            insertHuDictTranslation(btn.dataset.huText || "");
        });
    });
}

async function updateHuDictionaryAvailability(file) {
    if (!isHungarianTarget(file)) {
        state.huDictOpen = false;
        renderHuDictionaryPanel(null);
        return;
    }
    await ensureHuDictionaryLoaded(false);
    renderHuDictionaryPanel();
}

async function checkHuDictionaryUpdates(
    customUrl = null,
    feedbackEl = null,
    silent = false,
) {
    const urlToUse =
        customUrl !== null
            ? customUrl
            : dom.settingHuDictUpdateUrl?.value?.trim() ||
              state.settings.hu_dict_update_url ||
              "";

    if (!urlToUse) {
        if (!silent) {
            const msg = t("huDict.missingUpdateUrl");
            if (feedbackEl) {
                feedbackEl.textContent = msg;
                feedbackEl.classList.remove("hidden");
            } else {
                alert(msg);
            }
        }
        return;
    }

    if (feedbackEl) {
        feedbackEl.textContent = t("huDict.checkingUpdates");
        feedbackEl.classList.remove("hidden");
    }

    try {
        const res = await invoke("update_hu_dictionary", { url: urlToUse });
        await ensureHuDictionaryLoaded(true);
        renderHuDictionaryPanel();
        if (feedbackEl) {
            feedbackEl.textContent = res.message;
            feedbackEl.classList.remove("hidden");
        } else if (!silent) {
            alert(res.message);
        }
    } catch (err) {
        const errMsg = String(err);
        if (feedbackEl) {
            feedbackEl.textContent = errMsg;
            feedbackEl.classList.remove("hidden");
        } else if (!silent) {
            alert(errMsg);
        }
    }
}

function initHuDictionaryEvents() {
    dom.btnHuDictionary?.addEventListener("click", async () => {
        state.huDictOpen = !state.huDictOpen;
        if (state.huDictOpen) {
            await ensureHuDictionaryLoaded(false);
        }
        renderHuDictionaryPanel();
    });

    dom.btnHuDictClose?.addEventListener("click", () => {
        state.huDictOpen = false;
        renderHuDictionaryPanel();
    });

    dom.huDictSearch?.addEventListener("input", () => {
        renderHuDictionaryPanel();
    });

    dom.btnHuDictAll?.addEventListener("click", () => {
        state.huDictShowAll = !state.huDictShowAll;
        renderHuDictionaryPanel();
    });

    dom.btnHuDictReload?.addEventListener("click", async () => {
        await ensureHuDictionaryLoaded(true);
        renderHuDictionaryPanel();
    });

    dom.btnHuDictOpenDir?.addEventListener("click", async () => {
        try {
            await invoke("open_hu_dictionary_dir");
        } catch (err) {
            alert(String(err));
        }
    });

    dom.btnHuDictUpdate?.addEventListener("click", () => {
        void checkHuDictionaryUpdates(null, null, false);
    });

    dom.btnHuDictCheckNowSettings?.addEventListener("click", () => {
        const url = dom.settingHuDictUpdateUrl?.value?.trim() || "";
        void checkHuDictionaryUpdates(url, dom.huDictUpdateStatus, false);
    });

    dom.btnOpenLocalesDir?.addEventListener("click", async () => {
        try {
            await invoke("open_locales_dir");
            await populateSettingsLanguages();
        } catch (err) {
            alert(String(err));
        }
    });

    dom.btnBrowseTmDir?.addEventListener("click", async () => {
        try {
            const selected = await openDialog({
                directory: true,
                multiple: false,
            });
            if (selected && typeof selected === "string" && dom.settingTmCustomDir) {
                dom.settingTmCustomDir.value = selected;
            }
        } catch (err) {
            console.error("Failed to browse TM folder:", err);
        }
    });

    dom.btnRebuildLocalTm?.addEventListener("click", async () => {
        if (dom.localTmStatus) {
            dom.localTmStatus.textContent = t("assistance.indexing");
        }
        try {
            // Persist current assistance toggles first so rebuild reads latest settings
            const updatedSettings = {
                ...state.settings,
                local_tm_installed_enabled: dom.settingTmInstalled
                    ? dom.settingTmInstalled.checked
                    : Boolean(state.settings.local_tm_installed_enabled),
                local_tm_custom_dir_enabled: dom.settingTmCustomEnabled
                    ? dom.settingTmCustomEnabled.checked
                    : Boolean(state.settings.local_tm_custom_dir_enabled),
                local_tm_custom_dir: dom.settingTmCustomDir
                    ? dom.settingTmCustomDir.value.trim()
                    : state.settings.local_tm_custom_dir || "",
            };
            await invoke("save_app_settings", { settings: updatedSettings });
            state.settings = updatedSettings;

            const stats = await invoke("rebuild_local_tm", {
                targetLang: getActiveTargetLanguage(),
            });
            if (dom.localTmStatus) {
                dom.localTmStatus.textContent = t("assistance.indexStats", {
                    files: stats.file_count,
                    entries: stats.entry_count,
                });
            }
            const activeEntry = state.allEntries.find(
                (e) => e.id === state.selectedEntryId,
            );
            if (activeEntry) updateKnowledgeSuggestions(activeEntry);
        } catch (err) {
            if (dom.localTmStatus) {
                dom.localTmStatus.textContent = String(err);
            }
        }
    });
}
