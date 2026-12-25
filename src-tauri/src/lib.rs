pub mod hu_dictionary;
pub mod integrations;
pub mod local_tm;
pub mod models;
pub mod parsers;
pub mod spellcheck;

use models::{
    AppSettings, FileFormat, LocaleInfo, TranslationEntry, TranslationFile, TranslationStats,
    TranslationStatus, WindowBounds,
};
use parsers::get_parser;
use std::sync::Mutex;
use tauri::Manager;

/// Application state holding the currently open files.
pub struct AppState {
    pub files: Mutex<Vec<TranslationFile>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            files: Mutex::new(Vec::new()),
        }
    }
}

/// Common ISO-639 language codes for matching filenames.
const KNOWN_LANGUAGES: &[&str] = &[
    "en", "hu", "de", "fr", "es", "pt", "it", "ru", "ja", "zh",
    "pl", "cs", "sk", "ro", "uk", "tr", "nl", "sv", "da", "fi",
    "no", "el", "bg", "sr", "hr", "sl", "ko", "ar", "he", "id",
    "vi", "th", "hi", "fa", "et", "lv", "lt", "pt-br", "pt_br",
    "zh-cn", "zh_cn", "zh-tw", "zh_tw", "en-us", "en_us", "en-gb", "en_gb",
];

/// Extracts detected language code and base stem from a filename stem.
fn extract_language_from_stem(stem: &str) -> (Option<String>, String) {
    let stem_lower = stem.to_lowercase();

    // Exact match: "en" -> ("en", "")
    for &lang in KNOWN_LANGUAGES {
        if stem_lower == lang {
            return (Some(lang.to_string()), String::new());
        }
    }

    // Suffix match: "_en", "-en", ".en"
    for separator in &['_', '-', '.'] {
        for &lang in KNOWN_LANGUAGES {
            let suffix = format!("{}{}", separator, lang);
            if stem_lower.ends_with(&suffix) {
                let base = &stem[..stem.len() - suffix.len() + 1];
                return (Some(lang.to_string()), base.to_string());
            }
        }
    }

    (None, stem.to_string())
}

/// Generates a suggested target filename from source path and target language code.
fn derive_target_path(source_path: &str, target_lang: &str) -> String {
    let path = std::path::Path::new(source_path);
    let parent = path.parent().unwrap_or_else(|| std::path::Path::new(""));
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");

    // POT template special case: .pot -> .po
    if ext.eq_ignore_ascii_case("pot") {
        let (detected, base) = extract_language_from_stem(stem);
        let target_stem = if detected.is_some() {
            format!("{}{}", base, target_lang)
        } else if stem.eq_ignore_ascii_case("messages") || stem.eq_ignore_ascii_case("app") {
            format!("{}_{}", stem, target_lang)
        } else {
            target_lang.to_string()
        };
        return parent.join(format!("{}.po", target_stem)).to_string_lossy().to_string();
    }

    let (detected, base) = extract_language_from_stem(stem);
    let target_stem = if detected.is_some() {
        if base.is_empty() {
            target_lang.to_string()
        } else {
            format!("{}{}", base, target_lang)
        }
    } else {
        format!("{}_{}", stem, target_lang)
    };

    parent.join(format!("{}.{}", target_stem, ext)).to_string_lossy().to_string()
}

/// Open and parse a translation file.
#[tauri::command]
fn open_file(
    path: String,
    state: tauri::State<AppState>,
    app: tauri::AppHandle,
) -> Result<TranslationFile, String> {
    let ext = std::path::Path::new(&path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    let format = FileFormat::from_extension(ext)
        .ok_or_else(|| format!("Unsupported file extension: .{}", ext))?;

    let parser = get_parser(&format);
    let mut file = if ext.eq_ignore_ascii_case("mo") {
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("Failed to read binary .mo file: {}", e))?;
        parsers::mo_compiler::MoCompiler::decompile(&bytes, &path)?
    } else {
        let content = std::fs::read_to_string(&path)
            .map_err(|e| format!("Failed to read file: {}", e))?;
        parser
            .parse(&content, &path)
            .map_err(|e| format!("Parse error: {}", e))?
    };

    // Load app settings to get default source and target languages
    let settings = get_app_settings(app.clone()).unwrap_or_default();
    let default_source = if !settings.default_source_lang.is_empty() {
        settings.default_source_lang
    } else {
        "en".to_string()
    };
    let default_target = if !settings.default_target_lang.is_empty() {
        settings.default_target_lang
    } else {
        "hu".to_string()
    };

    let stem = std::path::Path::new(&path)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let (detected_lang, _) = extract_language_from_stem(stem);

    // Case 0: Binary .mo decompiled into .po
    if ext.eq_ignore_ascii_case("mo") {
        file.is_template = true;
        file.is_dirty = true;
        file.source_path = Some(path.clone());
        file.source_lang = file.source_lang.or(Some(default_source));
        file.target_lang = file.target_lang.or(detected_lang).or(Some(default_target));
        let suggested_po = std::path::Path::new(&path)
            .with_extension("po")
            .to_string_lossy()
            .to_string();
        file.target_exists = std::path::Path::new(&suggested_po).exists();
        file.target_path = Some(suggested_po);
    }
    // Case 1: .pot template file
    else if ext.eq_ignore_ascii_case("pot") {
        file.is_template = true;
        file.source_path = Some(path.clone());
        file.source_lang = file.source_lang.or(Some(default_source));
        file.target_lang = Some(default_target.clone());
        let suggested_target = derive_target_path(&path, &default_target);
        file.target_exists = std::path::Path::new(&suggested_target).exists();
        file.target_path = Some(suggested_target);
    }
    // Case 2: Monolingual formats (Json, Ini, Properties, Asciidoc, Markdown, Rst, Rc, Xml)
    else if format != FileFormat::Po && format != FileFormat::Resx && format != FileFormat::Ts {
        let is_source = if let Some(ref lang) = detected_lang {
            lang.to_lowercase() != default_target.to_lowercase()
        } else {
            true
        };

        if is_source {
            let src_lang = detected_lang.unwrap_or(default_source);
            file.source_lang = Some(src_lang);
            file.target_lang = Some(default_target.clone());
            file.is_template = true;
            file.source_path = Some(path.clone());

            let suggested_target = derive_target_path(&path, &default_target);
            file.target_exists = std::path::Path::new(&suggested_target).exists();
            file.target_path = Some(suggested_target.clone());

            // If the target file already exists on disk, load and match its translations!
            if file.target_exists {
                if let Ok(target_content) = std::fs::read_to_string(&suggested_target) {
                    if let Ok(target_file) = parser.parse(&target_content, &suggested_target) {
                        let target_map: std::collections::HashMap<String, String> = target_file
                            .entries
                            .into_iter()
                            .map(|e| (e.key, if e.target.is_empty() { e.source } else { e.target }))
                            .collect();

                        for entry in &mut file.entries {
                            if let Some(existing_trans) = target_map.get(&entry.key) {
                                if !existing_trans.is_empty() {
                                    entry.target = existing_trans.clone();
                                    entry.status = TranslationStatus::Translated;
                                } else {
                                    entry.target = String::new();
                                    entry.status = TranslationStatus::Untranslated;
                                }
                            } else {
                                entry.target = String::new();
                                entry.status = TranslationStatus::Untranslated;
                            }
                        }
                    }
                }
            } else {
                // Target file doesn't exist yet: initialize entries as untranslated targets
                for entry in &mut file.entries {
                    entry.target = String::new();
                    entry.status = TranslationStatus::Untranslated;
                }
            }
        } else {
            // Opened file IS the target language (e.g. hu.json)
            file.target_lang = detected_lang;
            file.source_lang = Some(default_source);
            file.is_template = false;
            file.source_path = None;
            file.target_path = Some(path.clone());
            file.target_exists = true;
        }
    } else {
        // Bilingual formats (Po, Resx)
        if file.source_lang.is_none() {
            file.source_lang = Some(default_source);
        }
        if file.target_lang.is_none() {
            file.target_lang = Some(default_target);
        }
        file.target_exists = true;
    }

    // Store in state
    let mut files = state.files.lock().map_err(|e| e.to_string())?;

    // Replace if already open, otherwise add
    if let Some(pos) = files.iter().position(|f| f.path == path) {
        files[pos] = file.clone();
    } else {
        files.push(file.clone());
    }

    // Track in recent files history
    if let Ok(mut cur_settings) = get_app_settings(app.clone()) {
        if cur_settings.recent_files_max > 0 {
            cur_settings.recent_files.retain(|p| p != &path);
            cur_settings.recent_files.insert(0, path.clone());
            if cur_settings.recent_files.len() > cur_settings.recent_files_max as usize {
                cur_settings.recent_files.truncate(cur_settings.recent_files_max as usize);
            }
            let _ = save_app_settings(cur_settings, app);
        }
    }

    Ok(file)
}

/// Save a translation file back to disk.
/// Safely protects source templates (e.g. en.json, .pot) by redirecting to target_path.
/// Populates standard PO header metadata from AppSettings and current app version.
fn apply_po_metadata_from_settings(file: &mut TranslationFile, app: &tauri::AppHandle) {
    if file.format != FileFormat::Po {
        return;
    }
    let settings = get_app_settings(app.clone()).unwrap_or_default();
    let name = settings.translator_name.trim();
    let email = settings.translator_email.trim();
    let last_translator = match (name.is_empty(), email.is_empty()) {
        (false, false) => Some(format!("{} <{}>", name, email)),
        (false, true) => Some(name.to_string()),
        (true, false) => Some(format!("<{}>", email)),
        (true, true) => None,
    };
    if let Some(lt) = last_translator {
        file.metadata.insert("Last-Translator".to_string(), format!(" {}", lt));
    }
    let org = settings.translator_organization.trim();
    if !org.is_empty() {
        file.metadata.insert("Language-Team".to_string(), format!(" {}", org));
    }
    let rev_date = chrono::Local::now().format("%Y-%m-%d %H:%M%z").to_string();
    file.metadata.insert("PO-Revision-Date".to_string(), format!(" {}", rev_date));
    file.metadata.insert(
        "X-Generator".to_string(),
        format!(" BM::TranslatorAPP {}", env!("CARGO_PKG_VERSION")),
    );
}

/// Automatically compiles .mo binary file for PO files if compile_mo_on_save is enabled.
#[tauri::command]
fn save_file(
    path: String,
    state: tauri::State<AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let mut files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter_mut()
        .find(|f| f.path == path)
        .ok_or_else(|| "File not found in state".to_string())?;

    // Determine actual destination path
    let dest_path = if file.is_template && file.target_path.is_some() {
        let tp = file.target_path.as_ref().unwrap().clone();
        if file.format == FileFormat::Po && tp.ends_with(".pot") {
            tp.replace(".pot", ".po")
        } else {
            tp
        }
    } else {
        file.path.clone()
    };

    apply_po_metadata_from_settings(file, &app);

    let parser = get_parser(&file.format);
    let content = parser
        .serialize(file)
        .map_err(|e| format!("Serialization error: {}", e))?;

    std::fs::write(&dest_path, content)
        .map_err(|e| format!("Failed to write file: {}", e))?;

    file.path = dest_path.clone();
    file.is_template = false;
    file.is_dirty = false;
    file.target_exists = true;

    // Check if PO file and compile_mo_on_save is enabled
    if file.format == FileFormat::Po && !dest_path.ends_with(".pot") {
        let settings = get_app_settings(app).unwrap_or_default();
        if settings.compile_mo_on_save {
            let mo_path = std::path::Path::new(&dest_path).with_extension("mo");
            let mo_bytes = parsers::mo_compiler::MoCompiler::compile(file);
            let _ = std::fs::write(&mo_path, mo_bytes);
        }
    }

    Ok(dest_path)
}

/// Save a translation file to a new path.
#[tauri::command]
fn save_file_as(
    old_path: String,
    new_path: String,
    state: tauri::State<AppState>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let mut files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter_mut()
        .find(|f| f.path == old_path)
        .ok_or_else(|| "File not found in state".to_string())?;

    // Detect new format from extension
    let new_ext = std::path::Path::new(&new_path)
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");

    if let Some(new_format) = FileFormat::from_extension(new_ext) {
        let parser = get_parser(&new_format);
        file.format = new_format;
        file.path = new_path.clone();
        file.is_template = false;
        apply_po_metadata_from_settings(file, &app);

        let content = parser
            .serialize(file)
            .map_err(|e| format!("Serialization error: {}", e))?;

        std::fs::write(&new_path, content)
            .map_err(|e| format!("Failed to write file: {}", e))?;

        file.is_dirty = false;

        // Check if PO file and compile_mo_on_save is enabled
        if file.format == FileFormat::Po && !new_path.ends_with(".pot") {
            let settings = get_app_settings(app).unwrap_or_default();
            if settings.compile_mo_on_save {
                let mo_path = std::path::Path::new(&new_path).with_extension("mo");
                let mo_bytes = parsers::mo_compiler::MoCompiler::compile(file);
                let _ = std::fs::write(&mo_path, mo_bytes);
            }
        }
    } else {
        return Err(format!("Unsupported file extension: .{}", new_ext));
    }

    Ok(new_path)
}

/// Explicitly compile a PO translation file into a GNU gettext .mo binary file.
#[tauri::command]
fn compile_mo_file(path: String, state: tauri::State<AppState>) -> Result<String, String> {
    let files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter()
        .find(|f| f.path == path)
        .ok_or_else(|| "File not found in state".to_string())?;

    if file.format != FileFormat::Po {
        return Err("Only PO files can be compiled into binary MO format".to_string());
    }

    let mo_path = std::path::Path::new(&file.path).with_extension("mo");
    let mo_bytes = parsers::mo_compiler::MoCompiler::compile(file);

    std::fs::write(&mo_path, &mo_bytes)
        .map_err(|e| format!("Failed to write .mo file: {}", e))?;

    Ok(mo_path.to_string_lossy().to_string())
}

/// Update the source and target languages for a file, updating template derivations if needed.
#[tauri::command]
fn set_file_languages(
    path: String,
    source_lang: Option<String>,
    target_lang: Option<String>,
    state: tauri::State<AppState>,
) -> Result<TranslationFile, String> {
    let mut files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter_mut()
        .find(|f| f.path == path)
        .ok_or_else(|| "File not found in state".to_string())?;

    if let Some(src) = source_lang {
        file.source_lang = Some(src);
    }
    if let Some(tgt) = target_lang {
        file.target_lang = Some(tgt.clone());
        if file.is_template {
            let base_path = file.source_path.as_deref().unwrap_or(&file.path);
            let derived = derive_target_path(base_path, &tgt);
            file.target_path = Some(derived);
        }
    }

    file.is_dirty = true;
    Ok(file.clone())
}

/// Rename the target file for a template, updating its target path, detected target language, and checking existence.
#[tauri::command]
fn rename_target_file(
    file_path: String,
    new_target_name: String,
    state: tauri::State<AppState>,
) -> Result<TranslationFile, String> {
    let mut files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter_mut()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found in state".to_string())?;

    let clean_name = new_target_name.trim();
    if clean_name.is_empty() {
        return Err("Target filename cannot be empty".to_string());
    }

    let base_dir = std::path::Path::new(&file.path)
        .parent()
        .unwrap_or_else(|| std::path::Path::new(""));

    let new_target_path = base_dir.join(clean_name).to_string_lossy().to_string();
    file.target_path = Some(new_target_path.clone());

    // Try to detect language from new target name
    let stem = std::path::Path::new(clean_name)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("");
    let (detected, _) = extract_language_from_stem(stem);
    if let Some(lang) = detected {
        file.target_lang = Some(lang);
    }

    // Check if new target file exists on disk
    file.target_exists = std::path::Path::new(&new_target_path).exists();
    if file.target_exists {
        // Load and match translations from existing file
        if let Ok(content) = std::fs::read_to_string(&new_target_path) {
            let parser = get_parser(&file.format);
            if let Ok(existing_file) = parser.parse(&content, &new_target_path) {
                let target_map: std::collections::HashMap<String, String> = existing_file
                    .entries
                    .into_iter()
                    .map(|e| (e.key, if e.target.is_empty() { e.source } else { e.target }))
                    .collect();

                for entry in &mut file.entries {
                    if let Some(trans) = target_map.get(&entry.key) {
                        if !trans.is_empty() {
                            entry.target = trans.clone();
                            entry.status = TranslationStatus::Translated;
                        }
                    }
                }
            }
        }
    }

    file.is_dirty = true;
    Ok(file.clone())
}

/// Clear all recent files from history.
#[tauri::command]
fn clear_recent_files(app: tauri::AppHandle) -> Result<(), String> {
    let mut settings = get_app_settings(app.clone()).unwrap_or_default();
    settings.recent_files.clear();
    save_app_settings(settings, app)?;
    Ok(())
}

#[tauri::command]
fn test_crowdin_connection(token: String, project_id: String) -> Result<String, String> {
    integrations::test_crowdin(&token, &project_id)
}

#[tauri::command]
fn crowdin_list_files(
    token: Option<String>,
    project_id: Option<String>,
    app: tauri::AppHandle,
) -> Result<Vec<integrations::RemoteFileInfo>, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    let tok = token.unwrap_or(settings.crowdin_token);
    let pid = project_id.unwrap_or(settings.crowdin_project_id);
    integrations::list_crowdin_files(&tok, &pid)
}

#[tauri::command]
fn crowdin_pull_file(
    file_id: String,
    target_lang: String,
    dest_path: String,
    token: Option<String>,
    project_id: Option<String>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    let tok = token.unwrap_or(settings.crowdin_token);
    let pid = project_id.unwrap_or(settings.crowdin_project_id);
    integrations::pull_crowdin_file(&tok, &pid, &file_id, &target_lang, &dest_path)
}

#[tauri::command]
fn crowdin_push_file(
    file_id: String,
    target_lang: String,
    source_path: String,
    token: Option<String>,
    project_id: Option<String>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    let tok = token.unwrap_or(settings.crowdin_token);
    let pid = project_id.unwrap_or(settings.crowdin_project_id);
    integrations::push_crowdin_file(&tok, &pid, &file_id, &target_lang, &source_path)
}

#[tauri::command]
fn test_weblate_connection(
    url: String,
    token: String,
    project: String,
    component: String,
) -> Result<String, String> {
    integrations::test_weblate(&url, &token, &project, &component)
}

#[tauri::command]
fn weblate_list_translations(
    url: Option<String>,
    token: Option<String>,
    project: Option<String>,
    component: Option<String>,
    app: tauri::AppHandle,
) -> Result<Vec<integrations::RemoteFileInfo>, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    integrations::list_weblate_translations(
        &url.unwrap_or(settings.weblate_url),
        &token.unwrap_or(settings.weblate_token),
        &project.unwrap_or(settings.weblate_project),
        &component.unwrap_or(settings.weblate_component),
    )
}

#[tauri::command]
fn weblate_pull_file(
    lang_code: String,
    dest_path: String,
    url: Option<String>,
    token: Option<String>,
    project: Option<String>,
    component: Option<String>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    integrations::pull_weblate_file(
        &url.unwrap_or(settings.weblate_url),
        &token.unwrap_or(settings.weblate_token),
        &project.unwrap_or(settings.weblate_project),
        &component.unwrap_or(settings.weblate_component),
        &lang_code,
        &dest_path,
    )
}

#[tauri::command]
fn weblate_push_file(
    lang_code: String,
    source_path: String,
    url: Option<String>,
    token: Option<String>,
    project: Option<String>,
    component: Option<String>,
    app: tauri::AppHandle,
) -> Result<String, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    integrations::push_weblate_file(
        &url.unwrap_or(settings.weblate_url),
        &token.unwrap_or(settings.weblate_token),
        &project.unwrap_or(settings.weblate_project),
        &component.unwrap_or(settings.weblate_component),
        &lang_code,
        &source_path,
    )
}

#[tauri::command]
fn get_app_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Remove a single file path from recent files history.
#[tauri::command]
fn remove_recent_file(path: String, app: tauri::AppHandle) -> Result<(), String> {
    let mut settings = get_app_settings(app.clone()).unwrap_or_default();
    settings.recent_files.retain(|p| p != &path);
    save_app_settings(settings, app)?;
    Ok(())
}

/// Update plural forms of a single translation entry.
#[tauri::command]
fn update_entry_plurals(
    file_path: String,
    entry_id: String,
    plural_targets: Vec<String>,
    status: Option<TranslationStatus>,
    state: tauri::State<AppState>,
) -> Result<TranslationEntry, String> {
    let mut files = state.files.lock().map_err(|e| e.to_string())?;
    let file = files
        .iter_mut()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found".to_string())?;

    let entry = file
        .entries
        .iter_mut()
        .find(|e| e.id == entry_id)
        .ok_or_else(|| "Entry not found".to_string())?;

    entry.target = plural_targets.first().cloned().unwrap_or_default();
    let any_filled = plural_targets.iter().any(|s| !s.is_empty());
    entry.plural_targets = Some(plural_targets);
    if let Some(s) = status {
        entry.status = s;
    } else if any_filled {
        entry.status = TranslationStatus::Translated;
    } else {
        entry.status = TranslationStatus::Untranslated;
    }

    file.is_dirty = true;
    Ok(entry.clone())
}

/// Merge a POT/PO template file into the currently open translation file (Poedit "Update from POT").
#[tauri::command]
fn update_from_pot(
    file_path: String,
    pot_path: String,
    state: tauri::State<AppState>,
) -> Result<TranslationFile, String> {
    let pot_content = std::fs::read_to_string(&pot_path)
        .map_err(|e| format!("Failed to read POT file: {}", e))?;
    let pot_parser = get_parser(&FileFormat::Po);
    let pot_file = pot_parser
        .parse(&pot_content, &pot_path)
        .map_err(|e| format!("Failed to parse POT file: {}", e))?;

    let mut files = state.files.lock().map_err(|e| e.to_string())?;
    let file = files
        .iter_mut()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found".to_string())?;

    let mut existing_map: std::collections::HashMap<(Option<String>, String), TranslationEntry> =
        std::collections::HashMap::new();
    for e in file.entries.drain(..) {
        existing_map.insert((e.context.clone(), e.source.clone()), e);
    }

    let mut merged = Vec::with_capacity(pot_file.entries.len());
    for mut pot_entry in pot_file.entries {
        let lookup_key = (pot_entry.context.clone(), pot_entry.source.clone());
        if let Some(old) = existing_map.remove(&lookup_key) {
            pot_entry.id = old.id;
            pot_entry.target = old.target;
            if pot_entry.plural_source.is_some() {
                pot_entry.plural_targets = old.plural_targets;
            }
            pot_entry.status = old.status;
        } else {
            pot_entry.target = String::new();
            pot_entry.status = TranslationStatus::Untranslated;
        }
        merged.push(pot_entry);
    }

    // Preserve removed entries that already had translations as Obsolete so no work is lost
    for (_, mut leftover) in existing_map {
        if !leftover.target.is_empty() {
            leftover.status = TranslationStatus::Obsolete;
            merged.push(leftover);
        }
    }

    file.entries = merged;
    file.is_dirty = true;
    Ok(file.clone())
}

fn replace_str_case(haystack: &str, needle: &str, replacement: &str, case_sensitive: bool) -> (String, bool) {
    if needle.is_empty() {
        return (haystack.to_string(), false);
    }
    if case_sensitive {
        if haystack.contains(needle) {
            (haystack.replace(needle, replacement), true)
        } else {
            (haystack.to_string(), false)
        }
    } else if let Ok(re) = regex::RegexBuilder::new(&regex::escape(needle))
        .case_insensitive(true)
        .build()
    {
        if re.is_match(haystack) {
            (re.replace_all(haystack, regex::NoExpand(replacement)).to_string(), true)
        } else {
            (haystack.to_string(), false)
        }
    } else {
        (haystack.to_string(), false)
    }
}

/// Search and replace text inside target translations (single entry or all entries).
#[tauri::command]
fn replace_in_targets(
    file_path: String,
    find_text: String,
    replace_text: String,
    case_sensitive: bool,
    entry_id: Option<String>,
    state: tauri::State<AppState>,
) -> Result<TranslationFile, String> {
    if find_text.is_empty() {
        return Err("Search text cannot be empty".to_string());
    }
    let mut files = state.files.lock().map_err(|e| e.to_string())?;
    let file = files
        .iter_mut()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found".to_string())?;

    let mut changed_any = false;
    for entry in &mut file.entries {
        if let Some(ref target_id) = entry_id {
            if &entry.id != target_id {
                continue;
            }
        }
        let mut entry_changed = false;
        let (new_t, ch_t) = replace_str_case(&entry.target, &find_text, &replace_text, case_sensitive);
        if ch_t {
            entry.target = new_t;
            entry_changed = true;
        }
        if let Some(ref mut plurals) = entry.plural_targets {
            for p in plurals.iter_mut() {
                let (new_p, ch_p) = replace_str_case(p, &find_text, &replace_text, case_sensitive);
                if ch_p {
                    *p = new_p;
                    entry_changed = true;
                }
            }
            if let Some(first) = plurals.first() {
                entry.target = first.clone();
            }
        }
        if entry_changed {
            changed_any = true;
            entry.status = if entry.target.is_empty() {
                TranslationStatus::Untranslated
            } else {
                TranslationStatus::Translated
            };
        }
    }

    if changed_any {
        file.is_dirty = true;
    }
    Ok(file.clone())
}

/// Update a single translation entry.
#[tauri::command]
fn update_entry(
    file_path: String,
    entry_id: String,
    target: String,
    status: Option<TranslationStatus>,
    state: tauri::State<AppState>,
) -> Result<TranslationEntry, String> {
    let mut files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter_mut()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found".to_string())?;

    let entry = file
        .entries
        .iter_mut()
        .find(|e| e.id == entry_id)
        .ok_or_else(|| "Entry not found".to_string())?;

    entry.target = target;
    if let Some(s) = status {
        entry.status = s;
    } else if !entry.target.is_empty() {
        entry.status = TranslationStatus::Translated;
    } else {
        entry.status = TranslationStatus::Untranslated;
    }

    file.is_dirty = true;
    Ok(entry.clone())
}

/// Get statistics for a file.
#[tauri::command]
fn get_stats(file_path: String, state: tauri::State<AppState>) -> Result<TranslationStats, String> {
    let files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found".to_string())?;

    Ok(file.stats())
}

/// Search entries by text.
#[tauri::command]
fn search_entries(
    file_path: String,
    query: String,
    state: tauri::State<AppState>,
) -> Result<Vec<TranslationEntry>, String> {
    let files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found".to_string())?;

    let query_lower = query.to_lowercase();
    let results: Vec<TranslationEntry> = file
        .entries
        .iter()
        .filter(|e| {
            e.key.to_lowercase().contains(&query_lower)
                || e.source.to_lowercase().contains(&query_lower)
                || e.target.to_lowercase().contains(&query_lower)
        })
        .cloned()
        .collect();

    Ok(results)
}

/// Filter entries by status.
#[tauri::command]
fn filter_entries(
    file_path: String,
    status: TranslationStatus,
    state: tauri::State<AppState>,
) -> Result<Vec<TranslationEntry>, String> {
    let files = state.files.lock().map_err(|e| e.to_string())?;

    let file = files
        .iter()
        .find(|f| f.path == file_path)
        .ok_or_else(|| "File not found".to_string())?;

    let results: Vec<TranslationEntry> = file
        .entries
        .iter()
        .filter(|e| e.status == status)
        .cloned()
        .collect();

    Ok(results)
}

/// Get list of currently open files.
#[tauri::command]
fn get_open_files(state: tauri::State<AppState>) -> Result<Vec<TranslationFile>, String> {
    let files = state.files.lock().map_err(|e| e.to_string())?;
    Ok(files.clone())
}

/// Close a file.
#[tauri::command]
fn close_file(path: String, state: tauri::State<AppState>) -> Result<(), String> {
    let mut files = state.files.lock().map_err(|e| e.to_string())?;
    files.retain(|f| f.path != path);
    Ok(())
}

/// Get supported file extensions.
#[tauri::command]
fn load_hu_dictionary(app: tauri::AppHandle) -> Result<hu_dictionary::HuDictionaryStatus, String> {
    let app_dir = get_app_data_dir(&app);
    let config_dir = get_standard_data_dir(&app);
    let active_dir = hu_dictionary::resolve_active_dictionary_dir(&app_dir, config_dir.as_deref());
    Ok(hu_dictionary::load_from_dir(&active_dir))
}

#[tauri::command]
fn open_hu_dictionary_dir(app: tauri::AppHandle) -> Result<String, String> {
    let app_dir = get_app_data_dir(&app);
    let config_dir = get_standard_data_dir(&app);
    let active_dir = hu_dictionary::resolve_active_dictionary_dir(&app_dir, config_dir.as_deref());
    hu_dictionary::open_directory_in_file_manager(&active_dir)?;
    Ok(active_dir.to_string_lossy().to_string())
}

#[tauri::command]
fn update_hu_dictionary(
    url: Option<String>,
    app: tauri::AppHandle,
) -> Result<hu_dictionary::HuDictionaryUpdateResult, String> {
    let settings = get_app_settings(app.clone()).unwrap_or_default();
    let target_url = url
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty())
        .unwrap_or(settings.hu_dict_update_url);

    let app_dir = get_app_data_dir(&app);
    let config_dir = get_standard_data_dir(&app);
    let active_dir = hu_dictionary::resolve_active_dictionary_dir(&app_dir, config_dir.as_deref());
    hu_dictionary::update_from_url(&target_url, &active_dir)
}

#[tauri::command]
fn rebuild_local_tm(
    target_lang: String,
    app: tauri::AppHandle,
    tm_state: tauri::State<local_tm::LocalTmState>,
) -> Result<local_tm::LocalTmIndexStats, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    let built = local_tm::build_index(
        &target_lang,
        settings.local_tm_installed_enabled,
        settings.local_tm_custom_dir_enabled,
        &settings.local_tm_custom_dir,
    );
    let stats = local_tm::LocalTmIndexStats {
        target_lang: built.target_lang.clone(),
        file_count: built.file_count,
        entry_count: built.entry_count(),
        installed_enabled: built.installed_enabled,
        custom_dir_enabled: built.custom_dir_enabled,
    };
    let mut guard = tm_state.index.lock().map_err(|e| e.to_string())?;
    *guard = built;
    Ok(stats)
}

#[tauri::command]
fn query_local_tm(
    source: String,
    target_lang: String,
    limit: Option<usize>,
    app: tauri::AppHandle,
    tm_state: tauri::State<local_tm::LocalTmState>,
) -> Result<Vec<local_tm::LocalTmMatch>, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    if !settings.local_tm_installed_enabled && !settings.local_tm_custom_dir_enabled {
        return Ok(Vec::new());
    }

    let needs_rebuild = {
        let guard = tm_state.index.lock().map_err(|e| e.to_string())?;
        guard.target_lang != target_lang
            || guard.installed_enabled != settings.local_tm_installed_enabled
            || guard.custom_dir_enabled != settings.local_tm_custom_dir_enabled
            || guard.custom_dir != settings.local_tm_custom_dir
    };

    if needs_rebuild {
        let built = local_tm::build_index(
            &target_lang,
            settings.local_tm_installed_enabled,
            settings.local_tm_custom_dir_enabled,
            &settings.local_tm_custom_dir,
        );
        let mut guard = tm_state.index.lock().map_err(|e| e.to_string())?;
        *guard = built;
    }

    let guard = tm_state.index.lock().map_err(|e| e.to_string())?;
    Ok(local_tm::query_index(&guard, &source, limit.unwrap_or(6)))
}

#[tauri::command]
fn get_supported_extensions() -> Vec<String> {
    vec![
        "json".to_string(),
        "po".to_string(),
        "pot".to_string(),
        "md".to_string(),
        "markdown".to_string(),
        "rst".to_string(),
        "adoc".to_string(),
        "asc".to_string(),
        "asciidoc".to_string(),
        "ini".to_string(),
        "cfg".to_string(),
        "conf".to_string(),
        "rc".to_string(),
        "resx".to_string(),
        "properties".to_string(),
        "ts".to_string(),
        "xml".to_string(),
    ]
}

fn is_dir_writable(dir: &std::path::Path) -> bool {
    let probe = dir.join(".probe_write_test");
    if std::fs::write(&probe, b"").is_ok() {
        let _ = std::fs::remove_file(&probe);
        true
    } else {
        false
    }
}

fn get_portable_data_dir() -> Option<std::path::PathBuf> {
    if let Ok(exe_path) = std::env::current_exe() {
        if let Some(exe_dir) = exe_path.parent() {
            let exe_dir_str = exe_dir.to_string_lossy();
            if !exe_dir_str.starts_with("/usr") && !exe_dir_str.starts_with("/bin") {
                if exe_dir.join("settings.json").exists() || is_dir_writable(exe_dir) {
                    return Some(exe_dir.to_path_buf());
                }
            }
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        let cwd_str = cwd.to_string_lossy();
        if cwd_str != "/" && !cwd_str.starts_with("/usr") {
            if cwd.join("settings.json").exists() || is_dir_writable(&cwd) {
                return Some(cwd);
            }
        }
    }

    None
}

fn get_standard_data_dir(app: &tauri::AppHandle) -> Option<std::path::PathBuf> {
    app.path().app_config_dir().ok()
}

fn get_app_data_dir(app: &tauri::AppHandle) -> std::path::PathBuf {
    get_portable_data_dir()
        .or_else(|| get_standard_data_dir(app))
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

fn get_config_file_path(app: &tauri::AppHandle) -> Result<std::path::PathBuf, String> {
    if let Some(p_dir) = get_portable_data_dir() {
        let p_file = p_dir.join("settings.json");
        if p_file.exists() {
            return Ok(p_file);
        }
    }

    if let Some(s_dir) = get_standard_data_dir(app) {
        let s_file = s_dir.join("settings.json");
        if s_file.exists() {
            return Ok(s_file);
        }
    }

    if let Some(p_dir) = get_portable_data_dir() {
        if !p_dir.exists() {
            let _ = std::fs::create_dir_all(&p_dir);
        }
        return Ok(p_dir.join("settings.json"));
    }

    if let Some(s_dir) = get_standard_data_dir(app) {
        if !s_dir.exists() {
            let _ = std::fs::create_dir_all(&s_dir);
        }
        return Ok(s_dir.join("settings.json"));
    }

    Ok(std::path::PathBuf::from("settings.json"))
}

/// Retrieve application settings from disk or return default.
#[tauri::command]
fn get_app_settings(app: tauri::AppHandle) -> Result<AppSettings, String> {
    let path = get_config_file_path(&app)?;
    if path.exists() {
        let content = std::fs::read_to_string(&path).map_err(|e| e.to_string())?;
        let settings: AppSettings = serde_json::from_str(&content).unwrap_or_default();
        Ok(settings)
    } else {
        let defaults = AppSettings::default();
        if let Ok(content) = serde_json::to_string_pretty(&defaults) {
            let _ = std::fs::write(&path, content);
        }
        Ok(defaults)
    }
}

/// Save application settings to settings.json (portable or standard location, delete -> copy on switch).
#[tauri::command]
fn save_app_settings(settings: AppSettings, app: tauri::AppHandle) -> Result<(), String> {
    let portable_file = get_portable_data_dir().map(|d| d.join("settings.json"));
    let standard_dir = get_standard_data_dir(&app);
    let standard_file = standard_dir.as_ref().map(|d| d.join("settings.json"));

    let target_path = if settings.portable_mode {
        if let Some(ref s_file) = standard_file {
            if s_file.exists() {
                let _ = std::fs::remove_file(s_file);
            }
        }
        portable_file.or(standard_file).ok_or_else(|| "No writable config path".to_string())?
    } else {
        if let Some(ref p_file) = portable_file {
            if p_file.exists() {
                let _ = std::fs::remove_file(p_file);
            }
        }
        if let Some(ref s_dir) = standard_dir {
            if !s_dir.exists() {
                let _ = std::fs::create_dir_all(s_dir);
            }
        }
        standard_file.or(portable_file).ok_or_else(|| "No writable config path".to_string())?
    };

    if let Some(parent) = target_path.parent() {
        if !parent.exists() {
            let _ = std::fs::create_dir_all(parent);
        }
    }

    let content = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
    std::fs::write(&target_path, content).map_err(|e| format!("Failed to write settings: {}", e))?;
    apply_desktop_integration(settings.portable_mode);
    Ok(())
}

/// Get the current window bounding coordinates (x0, y0, x1, y1) in logical pixels.
#[tauri::command]
fn get_window_bounds(window: tauri::WebviewWindow) -> Result<WindowBounds, String> {
    let scale = window.scale_factor().unwrap_or(1.0);
    let pos = window.outer_position().map_err(|e| e.to_string())?.to_logical::<i32>(scale);
    let size = window.inner_size().map_err(|e| e.to_string())?.to_logical::<i32>(scale);
    Ok(WindowBounds {
        x0: pos.x,
        y0: pos.y,
        x1: pos.x + size.width,
        y1: pos.y + size.height,
    })
}

/// Set the window bounding coordinates (x0, y0, x1, y1) in logical pixels.
#[tauri::command]
fn set_window_bounds(bounds: WindowBounds, window: tauri::WebviewWindow) -> Result<(), String> {
    let width = (bounds.x1 - bounds.x0).max(900) as f64;
    let height = (bounds.y1 - bounds.y0).max(600) as f64;
    if bounds.x0 != 0 || bounds.y0 != 0 {
        let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition {
            x: bounds.x0 as f64,
            y: bounds.y0 as f64,
        }));
    }
    let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
        width,
        height,
    }));
    Ok(())
}

fn locale_display_name(code: &str) -> String {
    match code.to_lowercase().replace('-', "_").as_str() {
        "hu" => "Magyar".to_string(),
        "en" => "English".to_string(),
        "de" => "Deutsch".to_string(),
        "fr" => "Français".to_string(),
        "es" => "Español".to_string(),
        "it" => "Italiano".to_string(),
        "pt" => "Português".to_string(),
        "pt_br" => "Português (Brasil)".to_string(),
        "pl" => "Polski".to_string(),
        "cs" => "Čeština".to_string(),
        "sk" => "Slovenčina".to_string(),
        "ro" => "Română".to_string(),
        "ru" => "Русский".to_string(),
        "uk" => "Українська".to_string(),
        "nl" => "Nederlands".to_string(),
        "tr" => "Türkçe".to_string(),
        "sr" => "Srpski".to_string(),
        "hr" => "Hrvatski".to_string(),
        "sl" => "Slovenščina".to_string(),
        "bg" => "Български".to_string(),
        "el" => "Ελληνικά".to_string(),
        "sv" => "Svenska".to_string(),
        "da" => "Dansk".to_string(),
        "fi" => "Suomi".to_string(),
        "no" | "nb" => "Norsk".to_string(),
        "ja" => "日本語".to_string(),
        "ko" => "한국어".to_string(),
        "zh" => "中文".to_string(),
        "zh_cn" => "简体中文".to_string(),
        "zh_tw" => "繁體中文".to_string(),
        "ar" => "العربية".to_string(),
        "he" => "עברית".to_string(),
        _ => code.to_uppercase(),
    }
}

/// Get available UI translation locales (scans config/locales and app resources).
#[tauri::command]
fn get_available_locales(app: tauri::AppHandle) -> Result<Vec<LocaleInfo>, String> {
    let mut locales = Vec::new();
    let mut found_codes = std::collections::HashSet::new();

    // Check portable app data dir & user config locales directory
    let mut search_locales_dirs = Vec::new();
    let app_dir = get_app_data_dir(&app);
    search_locales_dirs.push(app_dir.join("locales"));
    if let Ok(config_dir) = app.path().app_config_dir() {
        search_locales_dirs.push(config_dir.join("locales"));
    }

    for user_locales in search_locales_dirs {
        if user_locales.is_dir() {
            if let Ok(entries) = std::fs::read_dir(user_locales) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("json") {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            if stem.ends_with(".template") {
                                continue;
                            }
                            let code = stem.to_string();
                            if !found_codes.contains(&code) {
                                locales.push(LocaleInfo {
                                    code: code.clone(),
                                    name: locale_display_name(&code),
                                    is_custom: true,
                                });
                                found_codes.insert(code);
                            }
                        }
                    }
                }
            }
        }
    }

    // Check application dev / resource directories
    let search_dirs = [
        std::path::PathBuf::from("src/locales"),
        std::path::PathBuf::from("../src/locales"),
    ];

    for dir in &search_dirs {
        if dir.is_dir() {
            if let Ok(entries) = std::fs::read_dir(dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.extension().and_then(|s| s.to_str()) == Some("json") {
                        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                            if stem.ends_with(".template") {
                                continue;
                            }
                            let code = stem.to_string();
                            if !found_codes.contains(&code) {
                                locales.push(LocaleInfo {
                                    code: code.clone(),
                                    name: locale_display_name(&code),
                                    is_custom: false,
                                });
                                found_codes.insert(code);
                            }
                        }
                    }
                }
            }
            break;
        }
    }

    // Always guarantee Hungarian and English are present
    if !found_codes.contains("hu") {
        locales.push(LocaleInfo {
            code: "hu".to_string(),
            name: "Magyar".to_string(),
            is_custom: false,
        });
    }
    if !found_codes.contains("en") {
        locales.push(LocaleInfo {
            code: "en".to_string(),
            name: "English".to_string(),
            is_custom: false,
        });
    }

    Ok(locales)
}

fn validate_locale_json(content: &str, path: &std::path::Path) -> Result<String, String> {
    let parsed: serde_json::Value = serde_json::from_str(content).map_err(|e| {
        format!(
            "Invalid locale JSON in {}: {}",
            path.to_string_lossy(),
            e
        )
    })?;
    if !parsed.is_object() {
        return Err(format!(
            "Invalid locale JSON in {}: root must be a JSON object",
            path.to_string_lossy()
        ));
    }
    Ok(content.to_string())
}

/// Load the JSON dictionary for a given locale code.
#[tauri::command]
fn load_locale_json(code: String, app: tauri::AppHandle) -> Result<String, String> {
    // 1. Check portable / app-adjacent locales directory first
    let app_dir = get_app_data_dir(&app);
    let portable_path = app_dir.join("locales").join(format!("{}.json", code));
    if portable_path.exists() {
        let content = std::fs::read_to_string(&portable_path)
            .map_err(|e| format!("Failed to read {}: {}", portable_path.to_string_lossy(), e))?;
        return validate_locale_json(&content, &portable_path);
    }

    // 2. Check user custom config locales
    if let Ok(config_dir) = app.path().app_config_dir() {
        let custom_path = config_dir.join("locales").join(format!("{}.json", code));
        if custom_path.exists() {
            let content = std::fs::read_to_string(&custom_path)
                .map_err(|e| format!("Failed to read {}: {}", custom_path.to_string_lossy(), e))?;
            return validate_locale_json(&content, &custom_path);
        }
    }

    // 3. Check local dev/resource path
    let possible_paths = [
        std::path::PathBuf::from(format!("src/locales/{}.json", code)),
        std::path::PathBuf::from(format!("../src/locales/{}.json", code)),
    ];

    for path in &possible_paths {
        if path.exists() {
            if let Ok(content) = std::fs::read_to_string(path) {
                return Ok(content);
            }
        }
    }

    // 4. Fallback to embedded translations so the standalone executable always works
    match code.as_str() {
        "hu" => Ok(include_str!("../../src/locales/hu.json").to_string()),
        _ => Ok(include_str!("../../src/locales/en.json").to_string()),
    }
}

/// Ensures the external `locales/` directory exists next to the app,
/// writes/refreshes `en.template.json` as an up-to-date translation template
/// (so it never shadows the embedded `en.json`), and opens the folder.
#[tauri::command]
fn open_locales_dir(app: tauri::AppHandle) -> Result<String, String> {
    let app_dir = get_app_data_dir(&app);
    let locales_dir = app_dir.join("locales");
    if !locales_dir.exists() {
        std::fs::create_dir_all(&locales_dir)
            .map_err(|e| format!("Failed to create locales directory: {}", e))?;
    }
    let template_en = locales_dir.join("en.template.json");
    let _ = std::fs::write(&template_en, include_str!("../../src/locales/en.json"));
    hu_dictionary::open_directory_in_file_manager(&locales_dir)?;
    Ok(locales_dir.to_string_lossy().to_string())
}

#[cfg(target_os = "linux")]
fn remove_linux_desktop_icon() {
    if let Ok(home) = std::env::var("HOME") {
        let home_path = std::path::PathBuf::from(home);
        let icon128_dir = home_path.join(".local/share/icons/hicolor/128x128/apps");
        let icon512_dir = home_path.join(".local/share/icons/hicolor/512x512/apps");
        let apps_dir = home_path.join(".local/share/applications");

        for p in [
            icon128_dir.join("net.dabzse.translatorapp.png"),
            icon128_dir.join("BM-TranslatorAPP.png"),
            icon128_dir.join("TranslatorAPP.png"),
            icon512_dir.join("net.dabzse.translatorapp.png"),
            icon512_dir.join("BM-TranslatorAPP.png"),
            icon512_dir.join("TranslatorAPP.png"),
            apps_dir.join("net.dabzse.translatorapp.desktop"),
            apps_dir.join("BM-TranslatorAPP.desktop"),
            apps_dir.join("TranslatorAPP.desktop"),
        ] {
            if p.exists() {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}

#[cfg(target_os = "linux")]
fn ensure_linux_desktop_icon() {
    remove_linux_desktop_icon();
    if let Ok(home) = std::env::var("HOME") {
        let home_path = std::path::PathBuf::from(home);

        // 1. Install icons in user icon theme (128x128 and 512x512)
        let icon128_dir = home_path.join(".local/share/icons/hicolor/128x128/apps");
        let _ = std::fs::create_dir_all(&icon128_dir);
        let icon128_bytes = include_bytes!("../icons/128x128.png");
        let _ = std::fs::write(icon128_dir.join("net.dabzse.translatorapp.png"), icon128_bytes);

        let icon512_dir = home_path.join(".local/share/icons/hicolor/512x512/apps");
        let _ = std::fs::create_dir_all(&icon512_dir);
        let icon512_bytes = include_bytes!("../icons/512x512.png");
        let _ = std::fs::write(icon512_dir.join("net.dabzse.translatorapp.png"), icon512_bytes);

        // 2. Install desktop entry
        let apps_dir = home_path.join(".local/share/applications");
        let _ = std::fs::create_dir_all(&apps_dir);
        let exec_line = std::env::current_exe()
            .ok()
            .map(|p| format!("Exec=\"{}\"\n", p.to_string_lossy()))
            .unwrap_or_default();
        let desktop_entry = format!(
            "[Desktop Entry]\nName=BM::TranslatorAPP\nComment=Translation Editor\n{}Icon=net.dabzse.translatorapp\nTerminal=false\nType=Application\nStartupWMClass=BM-TranslatorAPP\nCategories=Development;Translation;\n",
            exec_line
        );
        let _ = std::fs::write(apps_dir.join("net.dabzse.translatorapp.desktop"), desktop_entry);
    }
}

fn apply_desktop_integration(portable_mode: bool) {
    #[cfg(target_os = "linux")]
    {
        if portable_mode {
            remove_linux_desktop_icon();
        } else {
            ensure_linux_desktop_icon();
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = portable_mode;
    }
}

/// Performs spell-checking on given text using active AppSettings and chosen engine.
#[tauri::command]
fn check_spelling(
    text: String,
    lang: Option<String>,
    app: tauri::AppHandle,
) -> Result<models::SpellCheckResponse, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    spellcheck::perform_spell_check(&text, lang.as_deref(), &settings)
}

/// Discovers available spellcheck engines on the host machine.
#[tauri::command]
fn get_spellcheck_engines(app: tauri::AppHandle) -> Result<Vec<models::SpellEngineInfo>, String> {
    let settings = get_app_settings(app).unwrap_or_default();
    Ok(spellcheck::get_available_engines(&settings))
}

/// Adds a word to the user personal dictionary in settings.
#[tauri::command]
fn add_to_user_dictionary(word: String, app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let clean = word.trim().to_string();
    if clean.is_empty() {
        return Ok(Vec::new());
    }
    let mut settings = get_app_settings(app.clone()).unwrap_or_default();
    if !settings.spellcheck_user_dictionary.iter().any(|w| w.eq_ignore_ascii_case(&clean)) {
        settings.spellcheck_user_dictionary.push(clean);
        save_app_settings(settings.clone(), app)?;
    }
    Ok(settings.spellcheck_user_dictionary)
}

/// Removes a word from the user personal dictionary in settings.
#[tauri::command]
fn remove_from_user_dictionary(word: String, app: tauri::AppHandle) -> Result<Vec<String>, String> {
    let clean = word.trim().to_string();
    let mut settings = get_app_settings(app.clone()).unwrap_or_default();
    settings.spellcheck_user_dictionary.retain(|w| !w.eq_ignore_ascii_case(&clean));
    save_app_settings(settings.clone(), app)?;
    Ok(settings.spellcheck_user_dictionary)
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_shell::init())
        .manage(AppState::default())
        .manage(local_tm::LocalTmState::default())
        .setup(|app| {
            let initial_settings = get_app_settings(app.handle().clone()).unwrap_or_default();
            apply_desktop_integration(initial_settings.portable_mode);

            if let Some(window) = app.get_webview_window("main") {
                // Set window and dock/taskbar icon
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png")) {
                    let _ = window.set_icon(icon);
                }

                // Restore window bounds if previously saved in settings.json
                if let Ok(settings) = get_app_settings(app.handle().clone()) {
                    if let Some(b) = settings.window_bounds {
                        let width = (b.x1 - b.x0).max(900) as f64;
                        let height = (b.y1 - b.y0).max(600) as f64;
                        if b.x0 != 0 || b.y0 != 0 {
                            let _ = window.set_position(tauri::Position::Logical(tauri::LogicalPosition {
                                x: b.x0 as f64,
                                y: b.y0 as f64,
                            }));
                        }
                        let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                            width,
                            height,
                        }));
                    }
                }

                // Persist window bounds automatically when closing the window
                let app_handle = app.handle().clone();
                let win_clone = window.clone();
                window.on_window_event(move |event| {
                    if let tauri::WindowEvent::CloseRequested { .. } = event {
                        let scale = win_clone.scale_factor().unwrap_or(1.0);
                        if let (Ok(pos), Ok(size)) = (win_clone.outer_position(), win_clone.inner_size()) {
                            let lpos = pos.to_logical::<i32>(scale);
                            let lsize = size.to_logical::<i32>(scale);
                            let mut settings = get_app_settings(app_handle.clone()).unwrap_or_default();
                            settings.window_bounds = Some(WindowBounds {
                                x0: lpos.x,
                                y0: lpos.y,
                                x1: lpos.x + lsize.width,
                                y1: lpos.y + lsize.height,
                            });
                            let _ = save_app_settings(settings, app_handle.clone());
                        }
                    }
                });
            }

            // Configure System Tray Icon (Tálcaikon)
            if let Some(tray) = app.tray_by_id("default") {
                if let Ok(show_i) = tauri::menu::MenuItem::with_id(app, "show", "Megnyitás / Open", true, None::<&str>) {
                    if let Ok(quit_i) = tauri::menu::MenuItem::with_id(app, "quit", "Kilépés / Quit", true, None::<&str>) {
                        if let Ok(menu) = tauri::menu::Menu::with_items(app, &[&show_i, &quit_i]) {
                            let _ = tray.set_menu(Some(menu));
                        }
                    }
                }

                tray.on_menu_event(|app, event| {
                    match event.id.as_ref() {
                        "quit" => {
                            app.exit(0);
                        }
                        "show" => {
                            if let Some(window) = app.get_webview_window("main") {
                                let _ = window.show();
                                let _ = window.set_focus();
                            }
                        }
                        _ => {}
                    }
                });

                tray.on_tray_icon_event(|tray, event| {
                    if let tauri::tray::TrayIconEvent::Click { .. } = event {
                        if let Some(window) = tray.app_handle().get_webview_window("main") {
                            let _ = window.show();
                            let _ = window.set_focus();
                        }
                    }
                });
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            open_file,
            save_file,
            save_file_as,
            update_entry,
            update_entry_plurals,
            update_from_pot,
            replace_in_targets,
            get_stats,
            search_entries,
            filter_entries,
            get_open_files,
            close_file,
            get_supported_extensions,
            get_app_settings,
            save_app_settings,
            get_window_bounds,
            set_window_bounds,
            get_available_locales,
            load_locale_json,
            open_locales_dir,
            compile_mo_file,
            set_file_languages,
            rename_target_file,
            clear_recent_files,
            get_app_version,
            remove_recent_file,
            test_crowdin_connection,
            crowdin_list_files,
            crowdin_pull_file,
            crowdin_push_file,
            test_weblate_connection,
            weblate_list_translations,
            weblate_pull_file,
            weblate_push_file,
            check_spelling,
            get_spellcheck_engines,
            add_to_user_dictionary,
            remove_from_user_dictionary,
            load_hu_dictionary,
            open_hu_dictionary_dir,
            update_hu_dictionary,
            rebuild_local_tm,
            query_local_tm,
        ])
        .run(tauri::generate_context!())
        .expect("error while running BM::TranslatorAPP");
}
#[cfg(test)]
mod tests {
    #[test]
    fn test_load_icon() {
        let res = tauri::image::Image::from_bytes(include_bytes!("../icons/128x128.png"));
        assert!(res.is_ok(), "Failed to load icon: {:?}", res.err());
    }

    #[test]
    fn test_is_dir_writable() {
        let temp = std::env::temp_dir();
        assert!(super::is_dir_writable(&temp));
    }

    fn collect_json_keys(val: &serde_json::Value, prefix: &str, out: &mut std::collections::BTreeSet<String>) {
        if let Some(map) = val.as_object() {
            for (k, v) in map {
                let path = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{}.{}", prefix, k)
                };
                if v.is_object() {
                    collect_json_keys(v, &path, out);
                } else {
                    out.insert(path);
                }
            }
        }
    }

    #[test]
    fn test_locale_json_key_parity() {
        let en: serde_json::Value =
            serde_json::from_str(include_str!("../../src/locales/en.json")).unwrap();
        let hu: serde_json::Value =
            serde_json::from_str(include_str!("../../src/locales/hu.json")).unwrap();

        let mut en_keys = std::collections::BTreeSet::new();
        let mut hu_keys = std::collections::BTreeSet::new();
        collect_json_keys(&en, "", &mut en_keys);
        collect_json_keys(&hu, "", &mut hu_keys);

        let only_en: Vec<_> = en_keys.difference(&hu_keys).cloned().collect();
        let only_hu: Vec<_> = hu_keys.difference(&en_keys).cloned().collect();

        assert!(
            only_en.is_empty() && only_hu.is_empty(),
            "Locale key mismatch! Only in en.json: {:?}, Only in hu.json: {:?}",
            only_en,
            only_hu
        );
    }

    #[test]
    fn test_validate_locale_json() {
        let p = std::path::Path::new("test.json");
        assert!(super::validate_locale_json(r#"{"a": "b"}"#, p).is_ok());
        assert!(super::validate_locale_json(r#"[1, 2, 3]"#, p).is_err());
        assert!(super::validate_locale_json(r#"{invalid"#, p).is_err());
    }
}
