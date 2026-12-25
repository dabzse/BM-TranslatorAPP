/// Local Translation Memory (TM) indexer & query engine for PO/MO files.
///
/// Supports two user-configurable sources:
/// 1. Installed Linux applications (`/usr/share/locale/...`, `~/.local/share/locale/...`)
/// 2. A user-specified folder (e.g., `WORK_DIR/translations`) scanned recursively
///
/// All indexing and matching runs in Rust memory so hundreds of `.mo`/`.po` files
/// can be queried in a few milliseconds without flooding IPC.

use crate::models::TranslationFile;
use crate::parsers::{mo_compiler::MoCompiler, po_parser::PoParser, TranslationParser};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalTmMatch {
    pub source: String,
    pub target: String,
    pub origin: String,
    pub source_kind: String,
    pub similarity: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LocalTmIndexStats {
    pub target_lang: String,
    pub file_count: usize,
    pub entry_count: usize,
    pub installed_enabled: bool,
    pub custom_dir_enabled: bool,
}

#[derive(Debug, Clone)]
struct IndexedEntry {
    source: String,
    target: String,
    origin: String,
    source_kind: String,
    clean_lower: String,
}

#[derive(Default)]
pub struct LocalTmIndex {
    pub target_lang: String,
    pub installed_enabled: bool,
    pub custom_dir_enabled: bool,
    pub custom_dir: String,
    pub file_count: usize,
    entries: Vec<IndexedEntry>,
    exact_map: HashMap<String, Vec<usize>>,
}

impl LocalTmIndex {
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }
}

pub struct LocalTmState {
    pub index: Mutex<LocalTmIndex>,
}

impl Default for LocalTmState {
    fn default() -> Self {
        Self {
            index: Mutex::new(LocalTmIndex::default()),
        }
    }
}

fn normalize_lang_parts(lang: &str) -> (String, String) {
    let norm = lang.trim().to_lowercase().replace('-', "_");
    let base = norm.split('_').next().unwrap_or("").to_string();
    (norm, base)
}

fn dir_name_matches_lang(dir_name: &str, target_lang: &str) -> bool {
    let (tgt_full, tgt_base) = normalize_lang_parts(target_lang);
    if tgt_base.is_empty() {
        return false;
    }
    let (dir_full, dir_base) = normalize_lang_parts(dir_name);
    dir_full == tgt_full || dir_base == tgt_base
}

fn path_matches_lang(path: &Path, root: &Path, target_lang: &str) -> Option<bool> {
    let (tgt_full, tgt_base) = normalize_lang_parts(target_lang);
    if tgt_base.is_empty() {
        return Some(false);
    }

    // Check relative directory components (e.g. `.../hu/LC_MESSAGES/app.mo` or `.../hu_HU/app.po`)
    if let Ok(rel) = path.strip_prefix(root) {
        for comp in rel.parent().into_iter().flat_map(|p| p.components()) {
            let s = comp.as_os_str().to_string_lossy();
            if dir_name_matches_lang(&s, target_lang) {
                return Some(true);
            }
        }
    }

    // Check filename stem (e.g. `hu.po`, `app_hu.po`, `app-hu.po`, `app.hu.po`)
    let stem = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_lowercase()
        .replace('-', "_");

    if stem == tgt_full || stem == tgt_base {
        return Some(true);
    }

    for sep in &['_', '.'] {
        let suffix_full = format!("{}{}", sep, tgt_full);
        let suffix_base = format!("{}{}", sep, tgt_base);
        if stem.ends_with(&suffix_full) || stem.ends_with(&suffix_base) {
            return Some(true);
        }
    }

    // Unknown from path alone (e.g., `messages.po` inside a project folder) -> inspect header
    None
}

fn normalize_for_match(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '&' {
            if chars.peek() == Some(&'&') {
                chars.next();
                out.push(' ');
            } else if chars.peek().map(|n| n.is_alphanumeric()).unwrap_or(false) {
                // Strip mnemonic accelerator '&' before alphanumeric
                continue;
            } else {
                out.push(c);
            }
        } else {
            out.push(c);
        }
    }
    out.trim().to_lowercase()
}

fn parse_po_or_mo(path: &Path) -> Option<TranslationFile> {
    let ext = path.extension()?.to_str()?;
    if ext.eq_ignore_ascii_case("mo") {
        let bytes = std::fs::read(path).ok()?;
        MoCompiler::decompile(&bytes, &path.to_string_lossy()).ok()
    } else if ext.eq_ignore_ascii_case("po") {
        let content = std::fs::read_to_string(path).ok()?;
        PoParser.parse(&content, &path.to_string_lossy()).ok()
    } else {
        None
    }
}

fn collect_files_recursive(dir: &Path, out: &mut Vec<PathBuf>, max_depth: usize) {
    if max_depth == 0 || !dir.is_dir() {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_files_recursive(&path, out, max_depth - 1);
        } else if path.is_file() {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if ext.eq_ignore_ascii_case("mo") || ext.eq_ignore_ascii_case("po") {
                    out.push(path);
                }
            }
        }
    }
}

fn installed_locale_roots() -> Vec<PathBuf> {
    let mut roots = vec![
        PathBuf::from("/usr/share/locale"),
        PathBuf::from("/usr/share/locale-langpack"),
        PathBuf::from("/usr/local/share/locale"),
    ];
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            roots.push(PathBuf::from(home).join(".local/share/locale"));
        }
    }
    roots
}

fn collect_installed_files(target_lang: &str) -> Vec<(PathBuf, String)> {
    let mut results = Vec::new();
    for root in installed_locale_roots() {
        if !root.is_dir() {
            continue;
        }
        let Ok(lang_dirs) = std::fs::read_dir(&root) else {
            continue;
        };
        for entry in lang_dirs.flatten() {
            let lang_dir = entry.path();
            if !lang_dir.is_dir() {
                continue;
            }
            let dir_name = lang_dir
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("");
            if !dir_name_matches_lang(dir_name, target_lang) {
                continue;
            }
            let mut found = Vec::new();
            collect_files_recursive(&lang_dir, &mut found, 3);
            for path in found {
                let origin = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("system.mo")
                    .to_string();
                results.push((path, origin));
            }
        }
    }
    results
}

fn collect_custom_dir_files(custom_dir: &Path, target_lang: &str) -> Vec<(PathBuf, String, bool)> {
    let mut raw_paths = Vec::new();
    collect_files_recursive(custom_dir, &mut raw_paths, 6);

    let mut results = Vec::new();
    for path in raw_paths {
        let path_match = path_matches_lang(&path, custom_dir, target_lang);
        if path_match == Some(false) {
            continue;
        }
        let needs_header_check = path_match.is_none();
        let origin = path
            .strip_prefix(custom_dir)
            .unwrap_or(&path)
            .to_string_lossy()
            .to_string();
        results.push((path, origin, needs_header_check));
    }
    results
}

pub fn build_index(
    target_lang: &str,
    installed_enabled: bool,
    custom_dir_enabled: bool,
    custom_dir: &str,
) -> LocalTmIndex {
    let mut index = LocalTmIndex {
        target_lang: target_lang.to_string(),
        installed_enabled,
        custom_dir_enabled,
        custom_dir: custom_dir.to_string(),
        ..Default::default()
    };

    if (!installed_enabled && !custom_dir_enabled) || target_lang.trim().is_empty() {
        return index;
    }

    let (_, tgt_base) = normalize_lang_parts(target_lang);
    let mut seen_pairs: HashSet<(String, String)> = HashSet::new();
    let mut file_count = 0usize;

    let mut ingest_file = |path: &Path, origin: String, source_kind: &str, check_header: bool| {
        let Some(tf) = parse_po_or_mo(path) else {
            return;
        };
        if check_header {
            if let Some(ref lang) = tf.target_lang {
                let (_, file_base) = normalize_lang_parts(lang);
                if !file_base.is_empty() && file_base != tgt_base {
                    return;
                }
            } else {
                return;
            }
        }
        file_count += 1;

        for entry in tf.entries {
            let src = entry.source.trim();
            let tgt = entry.target.trim();
            if src.is_empty() || tgt.is_empty() {
                continue;
            }
            let clean_lower = normalize_for_match(src);
            if clean_lower.is_empty() {
                continue;
            }
            let dedup_key = (clean_lower.clone(), tgt.to_string());
            if !seen_pairs.insert(dedup_key) {
                continue;
            }

            let idx = index.entries.len();
            index.exact_map.entry(clean_lower.clone()).or_default().push(idx);
            index.entries.push(IndexedEntry {
                source: src.to_string(),
                target: tgt.to_string(),
                origin: origin.clone(),
                source_kind: source_kind.to_string(),
                clean_lower,
            });
        }
    };

    if installed_enabled {
        for (path, origin) in collect_installed_files(target_lang) {
            ingest_file(&path, origin, "installed", false);
        }
    }

    if custom_dir_enabled && !custom_dir.trim().is_empty() {
        let dir_path = Path::new(custom_dir.trim());
        if dir_path.is_dir() {
            for (path, origin, check_header) in collect_custom_dir_files(dir_path, target_lang) {
                ingest_file(&path, origin, "custom_dir", check_header);
            }
        }
    }

    index.file_count = file_count;
    index
}

fn dice_similarity(a: &str, b: &str) -> f64 {
    if a == b {
        return 1.0;
    }
    let a_chars: Vec<char> = a.chars().collect();
    let b_chars: Vec<char> = b.chars().collect();
    if a_chars.len() < 2 || b_chars.len() < 2 {
        return 0.0;
    }

    let mut a_bigrams: HashMap<(char, char), usize> = HashMap::with_capacity(a_chars.len());
    for w in a_chars.windows(2) {
        *a_bigrams.entry((w[0], w[1])).or_insert(0) += 1;
    }

    let mut intersection = 0usize;
    for w in b_chars.windows(2) {
        if let Some(cnt) = a_bigrams.get_mut(&(w[0], w[1])) {
            if *cnt > 0 {
                intersection += 1;
                *cnt -= 1;
            }
        }
    }

    (2.0 * intersection as f64) / ((a_chars.len() - 1 + b_chars.len() - 1) as f64)
}

pub fn query_index(index: &LocalTmIndex, source: &str, limit: usize) -> Vec<LocalTmMatch> {
    let clean = normalize_for_match(source);
    if clean.is_empty() || index.entries.is_empty() {
        return Vec::new();
    }

    let mut results = Vec::new();
    let mut seen_targets: HashSet<String> = HashSet::new();

    // 1. Exact O(1) matches
    if let Some(indices) = index.exact_map.get(&clean) {
        for &idx in indices {
            let item = &index.entries[idx];
            if seen_targets.insert(item.target.clone()) {
                results.push(LocalTmMatch {
                    source: item.source.clone(),
                    target: item.target.clone(),
                    origin: item.origin.clone(),
                    source_kind: item.source_kind.clone(),
                    similarity: 100,
                });
                if results.len() >= limit {
                    return results;
                }
            }
        }
    }

    // 2. Fuzzy matches (bounded by length ratio for speed)
    let q_len = clean.chars().count();
    let mut fuzzy_candidates: Vec<(u32, &IndexedEntry)> = Vec::new();

    for item in &index.entries {
        if item.clean_lower == clean {
            continue;
        }
        let c_len = item.clean_lower.chars().count();
        let max_l = q_len.max(c_len) as f64;
        let min_l = q_len.min(c_len) as f64;
        if max_l == 0.0 || (min_l / max_l) < 0.6 {
            continue;
        }
        let sim = dice_similarity(&clean, &item.clean_lower);
        if sim >= 0.65 {
            fuzzy_candidates.push(((sim * 100.0).round() as u32, item));
        }
    }

    fuzzy_candidates.sort_by(|a, b| b.0.cmp(&a.0));

    for (sim, item) in fuzzy_candidates {
        if seen_targets.insert(item.target.clone()) {
            results.push(LocalTmMatch {
                source: item.source.clone(),
                target: item.target.clone(),
                origin: item.origin.clone(),
                source_kind: item.source_kind.clone(),
                similarity: sim,
            });
            if results.len() >= limit {
                break;
            }
        }
    }

    results
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{FileFormat, TranslationEntry, TranslationStatus};

    #[test]
    fn test_custom_dir_po_and_mo_indexing_and_query() {
        let temp_root = std::env::temp_dir().join(format!("tm_test_{}", uuid::Uuid::new_v4()));
        let proj_dir = temp_root.join("my_app");
        std::fs::create_dir_all(&proj_dir).unwrap();

        // 1. Create hu.po
        let hu_po = r#"msgid ""
msgstr ""
"Language: hu\n"

msgid "&Save File"
msgstr "Fájl &mentése"

msgid "Close Window"
msgstr "Ablak bezárása"
"#;
        std::fs::write(proj_dir.join("hu.po"), hu_po).unwrap();

        // 2. Create de.po (should be ignored when querying hu)
        let de_po = r#"msgid ""
msgstr ""
"Language: de\n"

msgid "&Save File"
msgstr "Datei speichern"
"#;
        std::fs::write(proj_dir.join("de.po"), de_po).unwrap();

        // 3. Create compiled app_hu.mo
        let mut mo_tf = TranslationFile::new("app_hu.mo".to_string(), FileFormat::Po);
        let mut e = TranslationEntry::new("Preferences".to_string(), "Preferences".to_string());
        e.target = "Beállítások".to_string();
        e.status = TranslationStatus::Translated;
        mo_tf.entries.push(e);
        let mo_bytes = MoCompiler::compile(&mo_tf);
        std::fs::write(proj_dir.join("app_hu.mo"), mo_bytes).unwrap();

        let index = build_index("hu", false, true, &temp_root.to_string_lossy());
        assert_eq!(index.file_count, 2);

        // Exact match ignoring '&' mnemonic
        let matches_save = query_index(&index, "Save File", 5);
        assert_eq!(matches_save.len(), 1);
        assert_eq!(matches_save[0].target, "Fájl &mentése");
        assert_eq!(matches_save[0].similarity, 100);
        assert!(matches_save[0].origin.ends_with("hu.po"));

        // Exact match from compiled .mo
        let matches_pref = query_index(&index, "Preferences", 5);
        assert_eq!(matches_pref.len(), 1);
        assert_eq!(matches_pref[0].target, "Beállítások");
        assert!(matches_pref[0].origin.ends_with("app_hu.mo"));

        // Fuzzy match
        let matches_fuzzy = query_index(&index, "Close Windows", 5);
        assert!(!matches_fuzzy.is_empty());
        assert_eq!(matches_fuzzy[0].target, "Ablak bezárása");

        let _ = std::fs::remove_dir_all(&temp_root);
    }
}
