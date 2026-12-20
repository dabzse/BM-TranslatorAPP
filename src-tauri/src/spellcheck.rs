use crate::models::{AppSettings, SpellCheckError, SpellCheckResponse, SpellEngineInfo};
use std::collections::HashSet;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

/// Discovers dictionary files in given directory.
fn collect_dictionaries_from_dir(dir: &Path, dicts: &mut HashSet<String>) {
    if !dir.is_dir() {
        return;
    }
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()).unwrap_or("") == "dic" {
                if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                    dicts.insert(stem.to_string());
                }
            }
        }
    }
}

/// Standard paths to search for Hunspell / Myspell dictionaries on Linux and Unix.
const HUNSPELL_SEARCH_PATHS: &[&str] = &[
    "/usr/share/hunspell",
    "/usr/share/myspell",
    "/usr/share/myspell/dicts",
    "/var/lib/dictionaries-common/hunspell",
    "/Library/Spelling",
];

/// Collects all available Hunspell dictionaries.
pub fn get_available_hunspell_dicts(custom_path: &str) -> Vec<String> {
    let mut dicts = HashSet::new();

    if !custom_path.is_empty() {
        collect_dictionaries_from_dir(Path::new(custom_path), &mut dicts);
    }

    for dir_path in HUNSPELL_SEARCH_PATHS {
        collect_dictionaries_from_dir(Path::new(dir_path), &mut dicts);
    }

    let mut list: Vec<String> = dicts.into_iter().collect();
    list.sort();
    list
}

/// Collects all available Aspell dictionaries using `aspell dump dicts`.
pub fn get_available_aspell_dicts() -> Vec<String> {
    let mut dicts = Vec::new();
    if let Ok(output) = Command::new("aspell").arg("dump").arg("dicts").output() {
        if output.status.success() {
            let out_str = String::from_utf8_lossy(&output.stdout);
            for line in out_str.lines() {
                let trimmed = line.trim();
                // Filter out verbose variants to keep list clean (e.g. keep 'hu', 'en', 'en_US', 'en_GB')
                if !trimmed.is_empty()
                    && !trimmed.contains("variant")
                    && !trimmed.contains("-w_")
                    && !trimmed.contains("-wo_")
                    && !trimmed.contains("-ise")
                    && !trimmed.contains("-ize")
                {
                    if !dicts.contains(&trimmed.to_string()) {
                        dicts.push(trimmed.to_string());
                    }
                }
            }
        }
    }
    dicts.sort();
    dicts
}

/// Checks if an executable command is present in PATH.
pub fn is_command_available(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

/// Discovers all available spellcheck engines and their dictionaries.
pub fn get_available_engines(settings: &AppSettings) -> Vec<SpellEngineInfo> {
    let mut engines = Vec::new();

    // 1. Hunspell
    let hunspell_installed = is_command_available("hunspell");
    let hunspell_dicts = get_available_hunspell_dicts(&settings.spellcheck_custom_dict_path);
    engines.push(SpellEngineInfo {
        id: "hunspell".to_string(),
        name: "Hunspell (Offline szótárak)".to_string(),
        available: hunspell_installed && !hunspell_dicts.is_empty(),
        dictionaries: hunspell_dicts,
        description: "Gyors, megbízható offline helyesírás-ellenőrző (.aff/.dic szótárakkal)".to_string(),
    });

    // 2. Aspell
    let aspell_installed = is_command_available("aspell");
    let aspell_dicts = if aspell_installed {
        get_available_aspell_dicts()
    } else {
        Vec::new()
    };
    engines.push(SpellEngineInfo {
        id: "aspell".to_string(),
        name: "GNU Aspell".to_string(),
        available: aspell_installed && !aspell_dicts.is_empty(),
        dictionaries: aspell_dicts,
        description: "Klasszikus GNU helyesírás-ellenőrző intelligens fonetikai javaslatokkal".to_string(),
    });

    // 3. LanguageTool
    let lt_langs = vec![
        "en-US".to_string(),
        "en-GB".to_string(),
        "de-DE".to_string(),
        "fr".to_string(),
        "es".to_string(),
        "pl-PL".to_string(),
        "pt-BR".to_string(),
        "nl".to_string(),
        "it".to_string(),
        "ru-RU".to_string(),
        "uk-UA".to_string(),
        "ro-RO".to_string(),
        "sk-SK".to_string(),
        "sl-SI".to_string(),
    ];
    engines.push(SpellEngineInfo {
        id: "languagetool".to_string(),
        name: "LanguageTool (API)".to_string(),
        available: !settings.spellcheck_languagetool_url.is_empty(),
        dictionaries: lt_langs,
        description: "Felhőalapú vagy helyi szerver nyelvtani, stilisztikai és helyesírás-ellenőrzéshez".to_string(),
    });

    // 4. Webview
    engines.push(SpellEngineInfo {
        id: "webview".to_string(),
        name: "Böngésző / Webview beépített".to_string(),
        available: true,
        dictionaries: vec!["hu".to_string(), "en".to_string(), "de".to_string()],
        description: "A renderelő motor natív beépített helyesírás-ellenőrzője".to_string(),
    });

    // 5. Disabled
    engines.push(SpellEngineInfo {
        id: "disabled".to_string(),
        name: "Kikapcsolva".to_string(),
        available: true,
        dictionaries: Vec::new(),
        description: "Helyesírás-ellenőrzés kikapcsolása".to_string(),
    });

    engines
}

/// Maps an ISO language code (e.g. "hu", "en", "de") to the best available Hunspell dictionary name.
fn resolve_hunspell_dict(lang: &str, available: &[String]) -> String {
    let lower = lang.to_lowercase().replace('-', "_");

    // Exact match
    for d in available {
        if d.to_lowercase() == lower {
            return d.clone();
        }
    }

    // Prefix match: e.g. "hu" -> "hu_HU", "en" -> "en_US"
    let prefix = format!("{}_", lower);
    for d in available {
        if d.to_lowercase().starts_with(&prefix) {
            return d.clone();
        }
    }

    // Fallbacks
    if lower == "hu" && available.iter().any(|d| d == "hu_HU") {
        return "hu_HU".to_string();
    }
    if lower == "en" {
        if available.iter().any(|d| d == "en_US") {
            return "en_US".to_string();
        }
        if available.iter().any(|d| d == "en_GB") {
            return "en_GB".to_string();
        }
    }

    // Default to first or exact
    available.first().cloned().unwrap_or_else(|| lang.to_string())
}

/// Maps an ISO language code to an Aspell dictionary name.
fn resolve_aspell_dict(lang: &str, available: &[String]) -> String {
    let lower = lang.to_lowercase();
    if available.contains(&lower) {
        return lower;
    }
    let parts: Vec<&str> = lower.split(&['_', '-']).collect();
    if !parts.is_empty() && available.contains(&parts[0].to_string()) {
        return parts[0].to_string();
    }
    lang.to_string()
}

/// Token with position in source text.
#[derive(Debug)]
struct WordToken {
    word: String,
    char_offset: usize,
    char_length: usize,
}

/// Tokenizes text into checkable words, stripping punctuation and skipping translation placeholders.
fn tokenize_text(text: &str, user_dict: &[String]) -> Vec<WordToken> {
    let user_set: HashSet<String> = user_dict.iter().map(|w| w.trim().to_lowercase()).collect();
    let mut tokens = Vec::new();

    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let total_chars = chars.len();
    let mut i = 0;

    while i < total_chars {
        let (_byte_idx, c) = chars[i];

        // 1. Skip curly brace placeholders like {0}, {count}, {name}
        if c == '{' {
            let mut j = i + 1;
            while j < total_chars && chars[j].1 != '}' {
                j += 1;
            }
            if j < total_chars {
                i = j + 1;
                continue;
            }
        }

        // 2. Skip XML / HTML tags like <tag>, </tag>, <tag />
        if c == '<' {
            let mut j = i + 1;
            while j < total_chars && chars[j].1 != '>' {
                j += 1;
            }
            if j < total_chars {
                i = j + 1;
                continue;
            }
        }

        // 3. Skip printf placeholders like %s, %d, %1$s, %2$d
        if c == '%' {
            let mut j = i + 1;
            while j < total_chars && (chars[j].1.is_alphanumeric() || chars[j].1 == '$') {
                j += 1;
            }
            i = j;
            continue;
        }

        // 4. Check for alphabetic word start
        if c.is_alphabetic() {
            let start_char_idx = i;
            let mut word = String::new();
            word.push(c);

            let mut j = i + 1;
            while j < total_chars {
                let next_char = chars[j].1;
                if next_char.is_alphabetic() {
                    word.push(next_char);
                    j += 1;
                } else if (next_char == '\'' || next_char == '-' || next_char == '’')
                    && j + 1 < total_chars
                    && chars[j + 1].1.is_alphabetic()
                {
                    // Contractions or hyphenated words: don't, cross-platform
                    word.push(next_char);
                    j += 1;
                } else {
                    break;
                }
            }

            let char_len = j - start_char_idx;
            let lower_word = word.to_lowercase();

            // Ignore 1-letter words, pure numbers, or words in user custom dictionary
            if word.chars().count() > 1 && !user_set.contains(&lower_word) {
                tokens.push(WordToken {
                    word,
                    char_offset: start_char_idx,
                    char_length: char_len,
                });
            }

            i = j;
        } else {
            i += 1;
        }
    }

    tokens
}

/// Runs Hunspell check on candidate words.
fn check_with_hunspell(
    tokens: &[WordToken],
    dict: &str,
    custom_path: &str,
) -> Result<Vec<SpellCheckError>, String> {
    if tokens.is_empty() {
        return Ok(Vec::new());
    }

    let mut cmd = Command::new("hunspell");
    cmd.arg("-a").arg("-d").arg(dict);

    if !custom_path.is_empty() {
        let p = Path::new(custom_path);
        if p.is_dir() {
            // Add custom directory to search path
            cmd.arg("-p").arg(p.join("custom.dic"));
        }
    }

    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn hunspell: {}", e))?;

    let mut stdin_content = String::new();
    for token in tokens {
        stdin_content.push('^');
        stdin_content.push_str(&token.word);
        stdin_content.push('\n');
    }

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(stdin_content.as_bytes());
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Hunspell execution failed: {}", e))?;

    let out_str = String::from_utf8_lossy(&output.stdout);
    let mut errors = Vec::new();

    // Parse Ispell protocol response lines
    let mut token_idx = 0;
    for line in out_str.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('@') || trimmed.is_empty() {
            continue;
        }

        if token_idx >= tokens.len() {
            break;
        }

        let current_token = &tokens[token_idx];

        if trimmed.starts_with('&') {
            // Misspelled with suggestions: & <word> <count> <offset>: sug1, sug2, ...
            let mut suggestions = Vec::new();
            if let Some(colon_pos) = trimmed.find(':') {
                let sugs_part = &trimmed[colon_pos + 1..];
                for s in sugs_part.split(',') {
                    let st = s.trim();
                    if !st.is_empty() {
                        suggestions.push(st.to_string());
                    }
                }
            }

            errors.push(SpellCheckError {
                word: current_token.word.clone(),
                offset: current_token.char_offset,
                length: current_token.char_length,
                suggestions,
                message: Some(format!("Elírás: „{}”", current_token.word)),
            });
            token_idx += 1;
        } else if trimmed.starts_with('#') {
            // Misspelled with no suggestions: # <word> <offset>
            errors.push(SpellCheckError {
                word: current_token.word.clone(),
                offset: current_token.char_offset,
                length: current_token.char_length,
                suggestions: Vec::new(),
                message: Some(format!("Ismeretlen szó: „{}”", current_token.word)),
            });
            token_idx += 1;
        } else if trimmed.starts_with('*') || trimmed.starts_with('+') || trimmed.starts_with('-') {
            // Word is correct or derived
            token_idx += 1;
        }
    }

    Ok(errors)
}

/// Runs Aspell check on candidate words.
fn check_with_aspell(tokens: &[WordToken], dict: &str) -> Result<Vec<SpellCheckError>, String> {
    if tokens.is_empty() {
        return Ok(Vec::new());
    }

    let mut cmd = Command::new("aspell");
    cmd.arg("-a").arg("-l").arg(dict);

    cmd.stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());

    let mut child = cmd.spawn().map_err(|e| format!("Failed to spawn aspell: {}", e))?;

    let mut stdin_content = String::new();
    for token in tokens {
        stdin_content.push('^');
        stdin_content.push_str(&token.word);
        stdin_content.push('\n');
    }

    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(stdin_content.as_bytes());
    }

    let output = child
        .wait_with_output()
        .map_err(|e| format!("Aspell execution failed: {}", e))?;

    let out_str = String::from_utf8_lossy(&output.stdout);
    let mut errors = Vec::new();

    let mut token_idx = 0;
    for line in out_str.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with('@') || trimmed.is_empty() {
            continue;
        }

        if token_idx >= tokens.len() {
            break;
        }

        let current_token = &tokens[token_idx];

        if trimmed.starts_with('&') {
            let mut suggestions = Vec::new();
            if let Some(colon_pos) = trimmed.find(':') {
                let sugs_part = &trimmed[colon_pos + 1..];
                for s in sugs_part.split(',') {
                    let st = s.trim();
                    if !st.is_empty() {
                        suggestions.push(st.to_string());
                    }
                }
            }

            errors.push(SpellCheckError {
                word: current_token.word.clone(),
                offset: current_token.char_offset,
                length: current_token.char_length,
                suggestions,
                message: Some(format!("Elírás: „{}”", current_token.word)),
            });
            token_idx += 1;
        } else if trimmed.starts_with('#') {
            errors.push(SpellCheckError {
                word: current_token.word.clone(),
                offset: current_token.char_offset,
                length: current_token.char_length,
                suggestions: Vec::new(),
                message: Some(format!("Ismeretlen szó: „{}”", current_token.word)),
            });
            token_idx += 1;
        } else if trimmed.starts_with('*') || trimmed.starts_with('+') || trimmed.starts_with('-') {
            token_idx += 1;
        }
    }

    Ok(errors)
}

/// Runs LanguageTool check via HTTP POST using curl.
fn check_with_languagetool(
    text: &str,
    lang: &str,
    endpoint: &str,
    user_dict: &[String],
) -> Result<Vec<SpellCheckError>, String> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }

    let lang_lower = lang.to_lowercase();
    let lt_lang = match lang_lower.as_str() {
        "en" => "en-US",
        "de" => "de-DE",
        "pt" => "pt-BR",
        "pl" => "pl-PL",
        "ro" => "ro-RO",
        "sk" => "sk-SK",
        "sl" => "sl-SI",
        "uk" => "uk-UA",
        "ru" => "ru-RU",
        other => other,
    };

    let user_set: HashSet<String> = user_dict.iter().map(|w| w.trim().to_lowercase()).collect();

    let output = Command::new("curl")
        .arg("-s")
        .arg("--max-time")
        .arg("5")
        .arg("-X")
        .arg("POST")
        .arg(endpoint)
        .arg("--data-urlencode")
        .arg(format!("text={}", text))
        .arg("--data-urlencode")
        .arg(format!("language={}", lt_lang))
        .output()
        .map_err(|e| format!("LanguageTool request failed: {}", e))?;

    if !output.status.success() {
        return Err("LanguageTool request failed".to_string());
    }

    let out_str = String::from_utf8_lossy(&output.stdout);
    let json: serde_json::Value =
        serde_json::from_str(&out_str).map_err(|e| format!("Failed to parse LT JSON: {}", e))?;

    let mut errors = Vec::new();
    if let Some(matches) = json.get("matches").and_then(|m| m.as_array()) {
        for m in matches {
            let offset = m.get("offset").and_then(|o| o.as_u64()).unwrap_or(0) as usize;
            let length = m.get("length").and_then(|l| l.as_u64()).unwrap_or(0) as usize;
            let message = m.get("message").and_then(|s| s.as_str()).map(|s| s.to_string());

            let mut word = String::new();
            if let Some(chars) = text.get(offset..offset + length) {
                word = chars.to_string();
            }

            if user_set.contains(&word.to_lowercase()) {
                continue;
            }

            let mut suggestions = Vec::new();
            if let Some(reps) = m.get("replacements").and_then(|r| r.as_array()) {
                for r in reps.iter().take(6) {
                    if let Some(val) = r.get("value").and_then(|v| v.as_str()) {
                        suggestions.push(val.to_string());
                    }
                }
            }

            errors.push(SpellCheckError {
                word,
                offset,
                length,
                suggestions,
                message,
            });
        }
    }

    Ok(errors)
}

/// Primary entrypoint: Performs spell-checking on given text using active AppSettings.
pub fn perform_spell_check(
    text: &str,
    target_lang: Option<&str>,
    settings: &AppSettings,
) -> Result<SpellCheckResponse, String> {
    if !settings.spellcheck_enabled || settings.spellcheck_engine == "disabled" {
        return Ok(SpellCheckResponse {
            engine: "disabled".to_string(),
            language: String::new(),
            errors: Vec::new(),
        });
    }

    if settings.spellcheck_engine == "webview" {
        return Ok(SpellCheckResponse {
            engine: "webview".to_string(),
            language: target_lang.unwrap_or("").to_string(),
            errors: Vec::new(),
        });
    }

    // Determine target language
    let active_lang = if settings.spellcheck_lang_mode == "fixed" {
        &settings.spellcheck_fixed_lang
    } else {
        target_lang
            .filter(|l| !l.is_empty())
            .unwrap_or(&settings.default_target_lang)
    };

    let tokens = tokenize_text(text, &settings.spellcheck_user_dictionary);

    match settings.spellcheck_engine.as_str() {
        "hunspell" => {
            let available_dicts = get_available_hunspell_dicts(&settings.spellcheck_custom_dict_path);
            let resolved_dict = resolve_hunspell_dict(active_lang, &available_dicts);
            let errors = check_with_hunspell(&tokens, &resolved_dict, &settings.spellcheck_custom_dict_path)?;
            Ok(SpellCheckResponse {
                engine: "hunspell".to_string(),
                language: resolved_dict,
                errors,
            })
        }
        "aspell" => {
            let available_dicts = get_available_aspell_dicts();
            let resolved_dict = resolve_aspell_dict(active_lang, &available_dicts);
            let errors = check_with_aspell(&tokens, &resolved_dict)?;
            Ok(SpellCheckResponse {
                engine: "aspell".to_string(),
                language: resolved_dict,
                errors,
            })
        }
        "languagetool" => {
            let endpoint = if settings.spellcheck_languagetool_url.is_empty() {
                "https://api.languagetool.org/v2/check"
            } else {
                &settings.spellcheck_languagetool_url
            };
            let errors = check_with_languagetool(
                text,
                active_lang,
                endpoint,
                &settings.spellcheck_user_dictionary,
            )?;
            Ok(SpellCheckResponse {
                engine: "languagetool".to_string(),
                language: active_lang.to_string(),
                errors,
            })
        }
        _ => Ok(SpellCheckResponse {
            engine: "disabled".to_string(),
            language: active_lang.to_string(),
            errors: Vec::new(),
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenize_text_ignores_placeholders() {
        let text = "Hello {user}, you have %d new <message> items!";
        let tokens = tokenize_text(text, &[]);
        let words: Vec<&str> = tokens.iter().map(|t| t.word.as_str()).collect();
        assert_eq!(words, vec!["Hello", "you", "have", "new", "items"]);
    }

    #[test]
    fn test_tokenize_text_with_hungarian_accents() {
        let text = "Ez egy árvíztűrő tükörfúrógép tesztelése.";
        let tokens = tokenize_text(text, &[]);
        let words: Vec<&str> = tokens.iter().map(|t| t.word.as_str()).collect();
        assert_eq!(words, vec!["Ez", "egy", "árvíztűrő", "tükörfúrógép", "tesztelése"]);
    }

    #[test]
    fn test_tokenize_user_dictionary_filtering() {
        let text = "Ez a TranslatorAPP egy speciális szakszóval kiegészítve.";
        let user_dict = vec!["TranslatorAPP".to_string(), "szakszóval".to_string()];
        let tokens = tokenize_text(text, &user_dict);
        let words: Vec<&str> = tokens.iter().map(|t| t.word.as_str()).collect();
        assert!(!words.contains(&"TranslatorAPP"));
        assert!(!words.contains(&"szakszóval"));
        assert!(words.contains(&"speciális"));
    }

    #[test]
    fn test_resolve_hunspell_dict() {
        let available = vec!["en_US".to_string(), "en_GB".to_string(), "hu_HU".to_string()];
        assert_eq!(resolve_hunspell_dict("hu", &available), "hu_HU");
        assert_eq!(resolve_hunspell_dict("en", &available), "en_US");
        assert_eq!(resolve_hunspell_dict("en_GB", &available), "en_GB");
    }

    #[test]
    fn test_hunspell_spellcheck_integration() {
        let settings = AppSettings::default(); // hunspell, hu
        if is_command_available("hunspell") && !get_available_hunspell_dicts("").is_empty() {
            let res = perform_spell_check("Ez egy hibásx szöveg.", Some("hu"), &settings);
            assert!(res.is_ok());
            let resp = res.unwrap();
            assert_eq!(resp.engine, "hunspell");
            assert!(resp.errors.iter().any(|e| e.word == "hibásx"));
        }
    }
}

