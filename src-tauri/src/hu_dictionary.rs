/// External Hungarian CSV/TSV dictionary & translation guidance loader.
///
/// Reads `*.csv` and `*.tsv` files from an external `dictionaries/` folder next
/// to the application (or in the user config / workspace directory in dev mode).
/// Supports 5-column TSV/CSV files (with or without a header row):
/// `en | pos | hu | domain | note`

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

pub const DEFAULT_DICTIONARY_FILENAME: &str = "openscope-dict-eng-hun.csv";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HuDictionaryEntry {
    pub en: String,
    pub pos: String,
    pub hu: String,
    pub domain: String,
    pub note: String,
    pub source_file: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuDictionaryStatus {
    pub directory: String,
    pub files: Vec<String>,
    pub entries: Vec<HuDictionaryEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HuDictionaryUpdateResult {
    pub updated: bool,
    pub entry_count: usize,
    pub file_path: String,
    pub message: String,
}

/// Detects delimiter (`\t`, `;`, or `,`) from the first non-empty line.
fn detect_delimiter(first_line: &str) -> char {
    let tab_count = first_line.matches('\t').count();
    let semi_count = first_line.matches(';').count();
    let comma_count = first_line.matches(',').count();

    if tab_count >= semi_count && tab_count >= comma_count && tab_count > 0 {
        '\t'
    } else if semi_count >= comma_count && semi_count > 0 {
        ';'
    } else {
        ','
    }
}

/// Parses a single delimited line respecting double-quoted fields and `""` escapes.
fn parse_delimited_line(line: &str, delimiter: char) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;
    let mut chars = line.chars().peekable();

    while let Some(c) = chars.next() {
        if in_quotes {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    in_quotes = false;
                }
            } else {
                current.push(c);
            }
        } else if c == '"' && current.is_empty() {
            in_quotes = true;
        } else if c == delimiter {
            fields.push(current.trim().to_string());
            current.clear();
        } else {
            current.push(c);
        }
    }
    fields.push(current.trim().to_string());
    fields
}

/// Returns true if the first row looks like a header rather than actual data.
fn is_header_row(fields: &[String]) -> bool {
    let first = fields.first().map(|s| s.to_lowercase()).unwrap_or_default();
    matches!(first.as_str(), "en" | "english" | "angol" | "source" | "term")
}

/// Parses TSV/CSV content into `HuDictionaryEntry` items.
pub fn parse_dictionary_content(content: &str, source_file: &str) -> Vec<HuDictionaryEntry> {
    let clean = content.strip_prefix('\u{feff}').unwrap_or(content);
    let lines: Vec<&str> = clean
        .lines()
        .map(|l| l.trim_end_matches('\r'))
        .filter(|l| !l.trim().is_empty())
        .collect();

    if lines.is_empty() {
        return Vec::new();
    }

    let delimiter = detect_delimiter(lines[0]);
    let mut entries = Vec::new();

    for (idx, line) in lines.iter().enumerate() {
        let fields = parse_delimited_line(line, delimiter);
        if idx == 0 && is_header_row(&fields) {
            continue;
        }

        let en = fields.first().cloned().unwrap_or_default();
        if en.is_empty() {
            continue;
        }

        let pos = fields.get(1).cloned().unwrap_or_default();
        let hu = fields.get(2).cloned().unwrap_or_default();
        let domain = fields.get(3).cloned().unwrap_or_default();
        let note = fields.get(4).cloned().unwrap_or_default();

        entries.push(HuDictionaryEntry {
            en,
            pos,
            hu,
            domain,
            note,
            source_file: source_file.to_string(),
        });
    }

    entries
}

/// Resolves candidate `dictionaries/` directories in priority order.
pub fn candidate_dictionary_dirs(
    app_data_dir: &Path,
    config_dir: Option<&Path>,
) -> Vec<PathBuf> {
    let mut dirs = vec![app_data_dir.join("dictionaries")];

    if let Some(cfg) = config_dir {
        let cfg_dict = cfg.join("dictionaries");
        if !dirs.contains(&cfg_dict) {
            dirs.push(cfg_dict);
        }
    }

    // Dev mode fallbacks (when running from src-tauri or workspace root)
    for rel in &["dictionaries", "../dictionaries"] {
        let p = PathBuf::from(rel);
        if let Ok(canon) = std::fs::canonicalize(&p) {
            if !dirs.contains(&canon) {
                dirs.push(canon);
            }
        } else if !dirs.contains(&p) {
            dirs.push(p);
        }
    }

    dirs
}

/// Picks the active `dictionaries/` directory (the first existing one with files,
/// or the first existing directory, or the primary `app_data_dir/dictionaries`).
pub fn resolve_active_dictionary_dir(
    app_data_dir: &Path,
    config_dir: Option<&Path>,
) -> PathBuf {
    let candidates = candidate_dictionary_dirs(app_data_dir, config_dir);

    for dir in &candidates {
        if dir.is_dir() && list_dictionary_files(dir).map(|f| !f.is_empty()).unwrap_or(false) {
            return dir.clone();
        }
    }

    for dir in &candidates {
        if dir.is_dir() {
            return dir.clone();
        }
    }

    candidates
        .into_iter()
        .next()
        .unwrap_or_else(|| PathBuf::from("dictionaries"))
}

fn list_dictionary_files(dir: &Path) -> Result<Vec<PathBuf>, std::io::Error> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                if ext.eq_ignore_ascii_case("csv") || ext.eq_ignore_ascii_case("tsv") {
                    files.push(path);
                }
            }
        }
    }
    files.sort();
    Ok(files)
}

/// Loads all external Hungarian dictionary CSV/TSV files from the active directory.
pub fn load_from_dir(dir: &Path) -> HuDictionaryStatus {
    let mut loaded_files = Vec::new();
    let mut all_entries = Vec::new();

    if dir.is_dir() {
        if let Ok(paths) = list_dictionary_files(dir) {
            for path in paths {
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("dictionary.csv")
                    .to_string();
                if let Ok(content) = std::fs::read_to_string(&path) {
                    let parsed = parse_dictionary_content(&content, &file_name);
                    if !parsed.is_empty() {
                        loaded_files.push(file_name);
                        all_entries.extend(parsed);
                    }
                }
            }
        }
    }

    HuDictionaryStatus {
        directory: dir.to_string_lossy().to_string(),
        files: loaded_files,
        entries: all_entries,
    }
}

/// Downloads a dictionary file from `url` and saves it as `openscope-dict-eng-hun.csv`
/// in `target_dir` if the content is valid and differs from the local file.
pub fn update_from_url(url: &str, target_dir: &Path) -> Result<HuDictionaryUpdateResult, String> {
    let clean_url = url.trim();
    if clean_url.is_empty() {
        return Err("Nincs megadva szótárfrissítési URL.".to_string());
    }

    let output = Command::new("curl")
        .args(["-sSL", "--fail-with-body", "-m", "30", clean_url])
        .output()
        .map_err(|e| format!("Nem sikerült elindítani a curl-t: {}", e))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        let stdout = String::from_utf8_lossy(&output.stdout).to_string();
        let detail = if !stderr.trim().is_empty() { stderr } else { stdout };
        return Err(format!("Letöltési hiba: {}", detail.trim()));
    }

    let remote_content = String::from_utf8(output.stdout)
        .map_err(|e| format!("A letöltött fájl nem érvényes UTF-8 szöveg: {}", e))?;

    let parsed = parse_dictionary_content(&remote_content, DEFAULT_DICTIONARY_FILENAME);
    if parsed.is_empty() {
        return Err("A letöltött fájl nem tartalmaz érvényes szótárbejegyzést.".to_string());
    }

    if !target_dir.exists() {
        std::fs::create_dir_all(target_dir)
            .map_err(|e| format!("Nem sikerült létrehozni a mappát: {}", e))?;
    }

    let dest_path = target_dir.join(DEFAULT_DICTIONARY_FILENAME);
    let existing = std::fs::read_to_string(&dest_path).ok();
    let changed = existing.as_deref() != Some(remote_content.as_str());

    if changed {
        std::fs::write(&dest_path, &remote_content)
            .map_err(|e| format!("Nem sikerült menteni a szótárfájlt: {}", e))?;
    }

    let msg = if changed {
        format!(
            "A szótár frissítve ({} bejegyzés): {}",
            parsed.len(),
            DEFAULT_DICTIONARY_FILENAME
        )
    } else {
        format!(
            "A szótár már naprakész ({} bejegyzés).",
            parsed.len()
        )
    };

    Ok(HuDictionaryUpdateResult {
        updated: changed,
        entry_count: parsed.len(),
        file_path: dest_path.to_string_lossy().to_string(),
        message: msg,
    })
}

/// Opens the given directory in the OS file manager.
pub fn open_directory_in_file_manager(dir: &Path) -> Result<(), String> {
    if !dir.exists() {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("Nem sikerült létrehozni a mappát: {}", e))?;
    }

    let dir_str = dir.to_string_lossy().to_string();

    #[cfg(target_os = "windows")]
    let status = Command::new("explorer").arg(&dir_str).status();

    #[cfg(target_os = "macos")]
    let status = Command::new("open").arg(&dir_str).status();

    #[cfg(all(unix, not(target_os = "macos")))]
    let status = Command::new("xdg-open").arg(&dir_str).status();

    status
        .map_err(|e| format!("Nem sikerült megnyitni a mappát: {}", e))
        .and_then(|s| {
            if s.success() {
                Ok(())
            } else {
                Err(format!("A fájlkezelő hibakóddal tért vissza: {}", s))
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_headerless_5col_tsv() {
        let tsv = "\
achievement\tnoun\tteljesítmény\tjáték\t
encode\tverb\tkódolni\tPGP\tpéldául karakterkódolás vagy base64 kapcsán, **nem** titkosítani
feature of interest\t\tmegfigyelés tárgya\thardver\t\"OGC IoT \"\"FOI\"\"\"
";
        let entries = parse_dictionary_content(tsv, "openscope-dict-eng-hun.csv");
        assert_eq!(entries.len(), 3);

        assert_eq!(entries[0].en, "achievement");
        assert_eq!(entries[0].pos, "noun");
        assert_eq!(entries[0].hu, "teljesítmény");
        assert_eq!(entries[0].domain, "játék");
        assert_eq!(entries[0].note, "");

        assert_eq!(entries[1].en, "encode");
        assert_eq!(entries[1].domain, "PGP");
        assert!(entries[1].note.contains("**nem** titkosítani"));

        assert_eq!(entries[2].en, "feature of interest");
        assert_eq!(entries[2].pos, "");
        assert_eq!(entries[2].note, "OGC IoT \"FOI\"");
    }

    #[test]
    fn test_parse_semicolon_csv_with_header_and_bom() {
        let csv = "\u{feff}en;pos;hu;domain;note\nSave;verb;Mentés;UI;Fájl mentésekor\n";
        let entries = parse_dictionary_content(csv, "custom.csv");
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].en, "Save");
        assert_eq!(entries[0].pos, "verb");
        assert_eq!(entries[0].hu, "Mentés");
        assert_eq!(entries[0].domain, "UI");
        assert_eq!(entries[0].note, "Fájl mentésekor");
    }
}
