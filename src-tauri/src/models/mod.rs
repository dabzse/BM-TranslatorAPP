/// Core data models for the TranslatorAPP translation editor.
/// These types are shared between the Rust backend and TypeScript frontend via Tauri IPC.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Represents the file format of a translation source.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum FileFormat {
    Json,
    Po,
    Markdown,
    Rst,
    Asciidoc,
    Ini,
    Rc,
    Resx,
    Properties,
    Ts,
    Xml,
}

impl FileFormat {
    pub fn from_extension(ext: &str) -> Option<Self> {
        match ext.to_lowercase().as_str() {
            "json" => Some(Self::Json),
            "po" | "pot" | "mo" => Some(Self::Po),
            "md" | "markdown" => Some(Self::Markdown),
            "rst" => Some(Self::Rst),
            "adoc" | "asc" | "asciidoc" => Some(Self::Asciidoc),
            "ini" | "cfg" | "conf" => Some(Self::Ini),
            "rc" => Some(Self::Rc),
            "resx" => Some(Self::Resx),
            "properties" => Some(Self::Properties),
            "ts" => Some(Self::Ts),
            "xml" => Some(Self::Xml),
            _ => None,
        }
    }

    pub fn display_name(&self) -> &str {
        match self {
            Self::Json => "JSON",
            Self::Po => "PO/Gettext",
            Self::Markdown => "Markdown",
            Self::Rst => "reStructuredText",
            Self::Asciidoc => "AsciiDoc",
            Self::Ini => "INI Configuration",
            Self::Rc => "Windows Resource Script",
            Self::Resx => ".NET RESX",
            Self::Properties => "Java Properties",
            Self::Ts => "Qt Linguist (.ts)",
            Self::Xml => "XML",
        }
    }
}

/// The status of a single translation entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TranslationStatus {
    /// Not yet translated
    Untranslated,
    /// Translated but not reviewed
    Translated,
    /// Reviewed and approved
    Reviewed,
    /// Fuzzy / needs attention (common in PO files)
    Fuzzy,
    /// Obsolete entry
    Obsolete,
}

/// A single translatable unit (string, paragraph, section).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationEntry {
    /// Unique identifier for this entry
    pub id: String,
    /// The key or context (e.g., JSON key path, msgctxt in PO)
    pub key: String,
    /// Original source text
    pub source: String,
    /// Translated text (empty string if untranslated)
    pub target: String,
    /// Current translation status
    pub status: TranslationStatus,
    /// Optional context or comment for translators
    pub context: Option<String>,
    /// Optional translator comment
    pub comment: Option<String>,
    /// Location info (line number, section, etc.)
    pub location: Option<String>,
    /// For PO: plural forms
    pub plural_source: Option<String>,
    /// For PO: plural translations
    pub plural_targets: Option<Vec<String>>,
}

impl TranslationEntry {
    pub fn new(key: String, source: String) -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            key,
            source,
            target: String::new(),
            status: TranslationStatus::Untranslated,
            context: None,
            comment: None,
            location: None,
            plural_source: None,
            plural_targets: None,
        }
    }
}

/// A translation project / file with all its entries.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationFile {
    /// File path on disk
    pub path: String,
    /// Detected or specified format
    pub format: FileFormat,
    /// Source language code (e.g., "en")
    pub source_lang: Option<String>,
    /// Target language code (e.g., "de")
    pub target_lang: Option<String>,
    /// All translation entries
    pub entries: Vec<TranslationEntry>,
    /// File-level metadata (headers for PO, front matter for MD, etc.)
    pub metadata: std::collections::HashMap<String, String>,
    /// Whether the file has been modified since last save
    pub is_dirty: bool,
    /// Whether this file is open as a template/source (e.g. .pot or monolingual en.json)
    #[serde(default)]
    pub is_template: bool,
    /// Original source file path if translating from a source/template file
    #[serde(default)]
    pub source_path: Option<String>,
    /// Target file path where translation should be written
    #[serde(default)]
    pub target_path: Option<String>,
    /// Whether the target file already exists on disk
    #[serde(default)]
    pub target_exists: bool,
}

impl TranslationFile {
    pub fn new(path: String, format: FileFormat) -> Self {
        Self {
            path,
            format,
            source_lang: None,
            target_lang: None,
            entries: Vec::new(),
            metadata: std::collections::HashMap::new(),
            is_dirty: false,
            is_template: false,
            source_path: None,
            target_path: None,
            target_exists: true,
        }
    }

    /// Get translation statistics.
    pub fn stats(&self) -> TranslationStats {
        let total = self.entries.len();
        let translated = self
            .entries
            .iter()
            .filter(|e| {
                e.status == TranslationStatus::Translated
                    || e.status == TranslationStatus::Reviewed
            })
            .count();
        let fuzzy = self
            .entries
            .iter()
            .filter(|e| e.status == TranslationStatus::Fuzzy)
            .count();
        let untranslated = self
            .entries
            .iter()
            .filter(|e| e.status == TranslationStatus::Untranslated)
            .count();

        TranslationStats {
            total,
            translated,
            fuzzy,
            untranslated,
            percentage: if total > 0 {
                (translated as f64 / total as f64 * 100.0).round() as u32
            } else {
                0
            },
        }
    }
}

/// Translation completion statistics.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranslationStats {
    pub total: usize,
    pub translated: usize,
    pub fuzzy: usize,
    pub untranslated: usize,
    /// Percentage complete (0-100)
    pub percentage: u32,
}

/// Window coordinate bounds (x0, y0, x1, y1)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WindowBounds {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

/// Configuration for an online AI / translation provider.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiProviderConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub api_key: String,
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub model: String,
    #[serde(default)]
    pub is_custom: bool,
}

/// Configuration for a local / offline AI model slot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OfflineModelConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub endpoint: String,
    #[serde(default)]
    pub model: String,
}

/// Configuration for a Crowdin project slot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrowdinProjectConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub project_id: String,
    #[serde(default)]
    pub token: String,
}

/// Configuration for a Weblate project/component slot.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WeblateProjectConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_weblate_url")]
    pub url: String,
    #[serde(default)]
    pub token: String,
    #[serde(default)]
    pub project: String,
    #[serde(default)]
    pub component: String,
}

/// User profile and application configuration settings.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppSettings {
    #[serde(default = "default_empty_str")]
    pub translator_name: String,
    #[serde(default = "default_empty_str")]
    pub translator_email: String,
    #[serde(default = "default_empty_str")]
    pub translator_organization: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_font_size")]
    pub font_size: String,
    #[serde(default = "default_font_family")]
    pub font_family: String,
    #[serde(default = "default_ai_provider")]
    pub ai_provider: String,
    #[serde(default = "default_empty_str")]
    pub ai_api_key: String,
    #[serde(default = "default_empty_str")]
    pub ai_endpoint: String,
    #[serde(default = "default_ai_providers")]
    pub ai_providers: Vec<AiProviderConfig>,
    #[serde(default = "default_offline_models")]
    pub offline_models: Vec<OfflineModelConfig>,
    #[serde(default)]
    pub crowdin_enabled: bool,
    #[serde(default = "default_empty_str")]
    pub crowdin_token: String,
    #[serde(default = "default_empty_str")]
    pub crowdin_project_id: String,
    #[serde(default)]
    pub weblate_enabled: bool,
    #[serde(default = "default_weblate_url")]
    pub weblate_url: String,
    #[serde(default = "default_empty_str")]
    pub weblate_token: String,
    #[serde(default = "default_empty_str")]
    pub weblate_project: String,
    #[serde(default = "default_empty_str")]
    pub weblate_component: String,
    #[serde(default = "default_crowdin_projects")]
    pub crowdin_projects: Vec<CrowdinProjectConfig>,
    #[serde(default = "default_weblate_projects")]
    pub weblate_projects: Vec<WeblateProjectConfig>,
    pub window_bounds: Option<WindowBounds>,
    #[serde(default = "default_source_lang")]
    pub default_source_lang: String,
    #[serde(default = "default_target_lang")]
    pub default_target_lang: String,
    #[serde(default = "default_true")]
    pub portable_mode: bool,
    #[serde(default = "default_true")]
    pub compile_mo_on_save: bool,
    #[serde(default = "default_recent_files")]
    pub recent_files: Vec<String>,
    #[serde(default = "default_recent_files_max")]
    pub recent_files_max: u32,
    #[serde(default = "default_true")]
    pub spellcheck_enabled: bool,
    #[serde(default = "default_spellcheck_engine")]
    pub spellcheck_engine: String,
    #[serde(default = "default_spellcheck_lang_mode")]
    pub spellcheck_lang_mode: String,
    #[serde(default = "default_target_lang")]
    pub spellcheck_fixed_lang: String,
    #[serde(default = "default_empty_str")]
    pub spellcheck_custom_dict_path: String,
    #[serde(default = "default_spellcheck_lt_url")]
    pub spellcheck_languagetool_url: String,
    #[serde(default = "default_empty_vec")]
    pub spellcheck_user_dictionary: Vec<String>,
    #[serde(default = "default_hu_dict_update_mode")]
    pub hu_dict_update_mode: String,
    #[serde(default = "default_empty_str")]
    pub hu_dict_update_url: String,
    #[serde(default)]
    pub local_tm_installed_enabled: bool,
    #[serde(default)]
    pub local_tm_custom_dir_enabled: bool,
    #[serde(default = "default_empty_str")]
    pub local_tm_custom_dir: String,
}

fn default_empty_str() -> String {
    String::new()
}
fn default_language() -> String {
    "hu".to_string()
}
fn default_theme() -> String {
    "dark".to_string()
}
fn default_font_size() -> String {
    "14".to_string()
}
fn default_font_family() -> String {
    "JetBrains Mono".to_string()
}
fn default_ai_provider() -> String {
    "gemini".to_string()
}
fn default_source_lang() -> String {
    "en".to_string()
}
fn default_target_lang() -> String {
    "hu".to_string()
}
fn default_true() -> bool {
    true
}
fn default_recent_files() -> Vec<String> {
    Vec::new()
}
fn default_recent_files_max() -> u32 {
    10
}
fn default_spellcheck_engine() -> String {
    "hunspell".to_string()
}
fn default_spellcheck_lang_mode() -> String {
    "auto".to_string()
}
fn default_spellcheck_lt_url() -> String {
    "https://api.languagetool.org/v2/check".to_string()
}
fn default_empty_vec() -> Vec<String> {
    Vec::new()
}
fn default_hu_dict_update_mode() -> String {
    "manual".to_string()
}

fn default_weblate_url() -> String {
    "https://hosted.weblate.org".to_string()
}

fn default_crowdin_projects() -> Vec<CrowdinProjectConfig> {
    (1..=5)
        .map(|i| CrowdinProjectConfig {
            id: format!("crowdin_{}", i),
            name: if i == 1 {
                "Crowdin Projekt 1".to_string()
            } else {
                format!("Crowdin Projekt {}", i)
            },
            enabled: false,
            project_id: String::new(),
            token: String::new(),
        })
        .collect()
}

fn default_weblate_projects() -> Vec<WeblateProjectConfig> {
    (1..=5)
        .map(|i| WeblateProjectConfig {
            id: format!("weblate_{}", i),
            name: if i == 1 {
                "Weblate Projekt 1".to_string()
            } else {
                format!("Weblate Projekt {}", i)
            },
            enabled: false,
            url: default_weblate_url(),
            token: String::new(),
            project: String::new(),
            component: String::new(),
        })
        .collect()
}

fn default_ai_providers() -> Vec<AiProviderConfig> {
    vec![
        AiProviderConfig { id: "deepl".into(), name: "DeepL".into(), enabled: false, api_key: String::new(), endpoint: "https://api-free.deepl.com/v2/translate".into(), model: String::new(), is_custom: false },
        AiProviderConfig { id: "google".into(), name: "Google".into(), enabled: false, api_key: String::new(), endpoint: "https://generativelanguage.googleapis.com/v1beta".into(), model: "gemini-2.5-flash".into(), is_custom: false },
        AiProviderConfig { id: "openai".into(), name: "OpenAI".into(), enabled: false, api_key: String::new(), endpoint: "https://api.openai.com/v1".into(), model: "gpt-4o-mini".into(), is_custom: false },
        AiProviderConfig { id: "anthropic".into(), name: "Anthropic".into(), enabled: false, api_key: String::new(), endpoint: "https://api.anthropic.com/v1".into(), model: "claude-3-5-sonnet-latest".into(), is_custom: false },
        AiProviderConfig { id: "mistral".into(), name: "Mistral".into(), enabled: false, api_key: String::new(), endpoint: "https://api.mistral.ai/v1".into(), model: "mistral-small-latest".into(), is_custom: false },
        AiProviderConfig { id: "deepseek".into(), name: "DeepSeek".into(), enabled: false, api_key: String::new(), endpoint: "https://api.deepseek.com/v1".into(), model: "deepseek-chat".into(), is_custom: false },
        AiProviderConfig { id: "perplexity".into(), name: "Perplexity".into(), enabled: false, api_key: String::new(), endpoint: "https://api.perplexity.ai".into(), model: "sonar".into(), is_custom: false },
        AiProviderConfig { id: "custom_1".into(), name: "Egyéni 1".into(), enabled: false, api_key: String::new(), endpoint: String::new(), model: String::new(), is_custom: true },
        AiProviderConfig { id: "custom_2".into(), name: "Egyéni 2".into(), enabled: false, api_key: String::new(), endpoint: String::new(), model: String::new(), is_custom: true },
        AiProviderConfig { id: "custom_3".into(), name: "Egyéni 3".into(), enabled: false, api_key: String::new(), endpoint: String::new(), model: String::new(), is_custom: true },
    ]
}

fn default_offline_models() -> Vec<OfflineModelConfig> {
    vec![
        OfflineModelConfig { id: "offline_1".into(), name: "llama-cpp".into(), enabled: false, endpoint: "http://localhost:8080/v1".into(), model: String::new() },
        OfflineModelConfig { id: "offline_2".into(), name: "LM Studio".into(), enabled: false, endpoint: "http://localhost:1234/v1".into(), model: String::new() },
        OfflineModelConfig { id: "offline_3".into(), name: "Ollama".into(), enabled: false, endpoint: "http://localhost:11434".into(), model: "llama3.1".into() },
        OfflineModelConfig { id: "offline_4".into(), name: "Offline Model 4".into(), enabled: false, endpoint: String::new(), model: String::new() },
        OfflineModelConfig { id: "offline_5".into(), name: "Offline Model 5".into(), enabled: false, endpoint: String::new(), model: String::new() },
    ]
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            translator_name: String::new(),
            translator_email: String::new(),
            translator_organization: String::new(),
            language: "hu".to_string(),
            theme: "dark".to_string(),
            font_size: "14".to_string(),
            font_family: "JetBrains Mono".to_string(),
            ai_provider: "gemini".to_string(),
            ai_api_key: String::new(),
            ai_endpoint: String::new(),
            ai_providers: default_ai_providers(),
            offline_models: default_offline_models(),
            crowdin_enabled: false,
            crowdin_token: String::new(),
            crowdin_project_id: String::new(),
            weblate_enabled: false,
            weblate_url: "https://hosted.weblate.org".to_string(),
            weblate_token: String::new(),
            weblate_project: String::new(),
            weblate_component: String::new(),
            crowdin_projects: default_crowdin_projects(),
            weblate_projects: default_weblate_projects(),
            window_bounds: Some(WindowBounds {
                x0: 100,
                y0: 100,
                x1: 1380,
                y1: 900,
            }),
            default_source_lang: "en".to_string(),
            default_target_lang: "hu".to_string(),
            portable_mode: true,
            compile_mo_on_save: true,
            recent_files: Vec::new(),
            recent_files_max: 10,
            spellcheck_enabled: true,
            spellcheck_engine: "hunspell".to_string(),
            spellcheck_lang_mode: "auto".to_string(),
            spellcheck_fixed_lang: "hu".to_string(),
            spellcheck_custom_dict_path: String::new(),
            spellcheck_languagetool_url: "https://api.languagetool.org/v2/check".to_string(),
            spellcheck_user_dictionary: Vec::new(),
            hu_dict_update_mode: "manual".to_string(),
            hu_dict_update_url: String::new(),
            local_tm_installed_enabled: false,
            local_tm_custom_dir_enabled: false,
            local_tm_custom_dir: String::new(),
        }
    }
}

/// Single spelling error found in text.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellCheckError {
    pub word: String,
    pub offset: usize,
    pub length: usize,
    pub suggestions: Vec<String>,
    #[serde(default)]
    pub message: Option<String>,
}

/// Result of a spell-check run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellCheckResponse {
    pub engine: String,
    pub language: String,
    pub errors: Vec<SpellCheckError>,
}

/// Information about an available spell-check engine.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpellEngineInfo {
    pub id: String,
    pub name: String,
    pub available: bool,
    pub dictionaries: Vec<String>,
    pub description: String,
}

/// Metadata about an available UI locale.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocaleInfo {
    pub code: String,
    pub name: String,
    pub is_custom: bool,
}
