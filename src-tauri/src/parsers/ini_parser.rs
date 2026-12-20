/// INI configuration translation file parser.
///
/// Handles INI, CFG, and CONF formats:
/// - Sections: `[SectionName]`
/// - Key-value pairs: `key = value` or `key=value` or `key: value`
/// - Comments: lines starting with `;` or `#`
/// - Blank lines and comment preservation

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile, TranslationStatus};

pub struct IniParser;


impl TranslationParser for IniParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Ini);
        let mut current_section: Option<String> = None;
        let mut pending_comments: Vec<String> = Vec::new();

        for (line_idx, line) in content.lines().enumerate() {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                continue;
            }

            // Comment line
            if trimmed.starts_with(';') || trimmed.starts_with('#') {
                let comment_text = if trimmed.len() > 1 {
                    trimmed[1..].trim().to_string()
                } else {
                    String::new()
                };
                pending_comments.push(comment_text);
                continue;
            }

            // Section header
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                let section_name = trimmed[1..trimmed.len() - 1].trim().to_string();
                current_section = Some(section_name);
                continue;
            }

            // Key-value pair
            let delimiter = if let Some(pos) = trimmed.find('=') {
                Some((pos, '='))
            } else if let Some(pos) = trimmed.find(':') {
                Some((pos, ':'))
            } else {
                None
            };

            if let Some((pos, _delim_char)) = delimiter {
                let raw_key = trimmed[..pos].trim().to_string();
                let raw_val = trimmed[pos + 1..].trim().to_string();

                let full_key = match &current_section {
                    Some(sec) => format!("[{}] {}", sec, raw_key),
                    None => raw_key.clone(),
                };

                let mut entry = TranslationEntry::new(full_key, raw_val.clone());
                entry.location = Some(format!("Line {}", line_idx + 1));
                entry.context = current_section.clone();

                if !pending_comments.is_empty() {
                    entry.comment = Some(pending_comments.join("\n"));
                    pending_comments.clear();
                }

                if !raw_val.is_empty() {
                    entry.target = raw_val;
                    entry.status = TranslationStatus::Translated;
                }

                file.entries.push(entry);
            }
        }

        // Store original content in metadata for reconstruction
        file.metadata
            .insert("raw_content".to_string(), content.to_string());

        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        // If we have raw content, we can update it in-place preserving formatting
        if let Some(raw_content) = file.metadata.get("raw_content") {
            let mut out = String::new();
            let mut current_section: Option<String> = None;

            for line in raw_content.lines() {
                let trimmed = line.trim();

                if trimmed.starts_with('[') && trimmed.ends_with(']') {
                    current_section = Some(trimmed[1..trimmed.len() - 1].trim().to_string());
                    out.push_str(line);
                    out.push('\n');
                    continue;
                }

                let is_comment = trimmed.starts_with(';') || trimmed.starts_with('#');
                if is_comment || trimmed.is_empty() {
                    out.push_str(line);
                    out.push('\n');
                    continue;
                }

                let delim_pos = trimmed.find('=').or_else(|| trimmed.find(':'));
                if let Some(pos) = delim_pos {
                    let raw_key = trimmed[..pos].trim();
                    let delim_char = trimmed.as_bytes()[pos] as char;

                    let full_key = match &current_section {
                        Some(sec) => format!("[{}] {}", sec, raw_key),
                        None => raw_key.to_string(),
                    };

                    if let Some(entry) = file.entries.iter().find(|e| e.key == full_key) {
                        let val = if entry.target.is_empty() {
                            &entry.source
                        } else {
                            &entry.target
                        };
                        out.push_str(&format!("{} {} {}\n", raw_key, delim_char, val));
                    } else {
                        out.push_str(line);
                        out.push('\n');
                    }
                } else {
                    out.push_str(line);
                    out.push('\n');
                }
            }
            return Ok(out);
        }

        // Otherwise generate fresh INI output
        let mut out = String::new();
        let mut last_section: Option<String> = None;

        for entry in &file.entries {
            if entry.context != last_section {
                last_section = entry.context.clone();
                if let Some(ref sec) = last_section {
                    if !out.is_empty() {
                        out.push('\n');
                    }
                    out.push_str(&format!("[{}]\n", sec));
                }
            }

            if let Some(ref comment) = entry.comment {
                for c_line in comment.lines() {
                    out.push_str(&format!("; {}\n", c_line));
                }
            }

            let key_name = if let Some(ref sec) = entry.context {
                let prefix = format!("[{}] ", sec);
                if entry.key.starts_with(&prefix) {
                    &entry.key[prefix.len()..]
                } else {
                    &entry.key
                }
            } else {
                &entry.key
            };

            let val = if entry.target.is_empty() {
                &entry.source
            } else {
                &entry.target
            };

            out.push_str(&format!("{} = {}\n", key_name, val));
        }

        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ini_parse_and_serialize() {
        let content = "; Configuration\n[Settings]\nAppName = TranslatorAPP\nVersion = 1.0.0\n\n[Messages]\nWelcome = Hello World\n";
        let parser = IniParser;
        let file = parser.parse(content, "test.ini").unwrap();

        assert_eq!(file.entries.len(), 3);
        assert_eq!(file.entries[0].key, "[Settings] AppName");
        assert_eq!(file.entries[0].source, "TranslatorAPP");
        assert_eq!(file.entries[2].key, "[Messages] Welcome");
        assert_eq!(file.entries[2].source, "Hello World");

        let serialized = parser.serialize(&file).unwrap();
        assert!(serialized.contains("AppName = TranslatorAPP"));
        assert!(serialized.contains("[Messages]"));
    }
}
