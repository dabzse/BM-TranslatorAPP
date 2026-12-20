/// Java Properties (.properties) translation file parser.
///
/// Handles standard Java ResourceBundle property files:
/// - Key-value pairs: `key = value`, `key: value`, or `key value`
/// - Comments: lines starting with `#` or `!`
/// - Multiline values ending with `\`

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile, TranslationStatus};

pub struct PropertiesParser;

impl PropertiesParser {
    fn unescape_property(s: &str) -> String {
        s.replace("\\n", "\n")
            .replace("\\t", "\t")
            .replace("\\r", "\r")
            .replace("\\=", "=")
            .replace("\\:", ":")
    }

    fn escape_property(s: &str) -> String {
        s.replace('\\', "\\\\")
            .replace('\n', "\\n")
            .replace('\r', "\\r")
            .replace('\t', "\\t")
    }
}

impl TranslationParser for PropertiesParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Properties);
        let mut pending_comments: Vec<String> = Vec::new();

        let mut lines_iter = content.lines().enumerate().peekable();

        while let Some((line_idx, line)) = lines_iter.next() {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                continue;
            }

            // Comment line
            if trimmed.starts_with('#') || trimmed.starts_with('!') {
                let comment_text = if trimmed.len() > 1 {
                    trimmed[1..].trim().to_string()
                } else {
                    String::new()
                };
                pending_comments.push(comment_text);
                continue;
            }

            // Find key-value delimiter (= or :)
            let delim_pos = trimmed.find('=').or_else(|| trimmed.find(':'));

            if let Some(pos) = delim_pos {
                let key = trimmed[..pos].trim().to_string();
                let mut val = trimmed[pos + 1..].trim().to_string();

                // Check for multiline continuation (`\`)
                while val.ends_with('\\') {
                    val.pop(); // remove trailing backslash
                    if let Some((_, next_line)) = lines_iter.next() {
                        val.push_str(next_line.trim());
                    } else {
                        break;
                    }
                }

                let unescaped_val = Self::unescape_property(&val);
                let mut entry = TranslationEntry::new(key, unescaped_val.clone());
                entry.location = Some(format!("Line {}", line_idx + 1));

                if !pending_comments.is_empty() {
                    entry.comment = Some(pending_comments.join("\n"));
                    pending_comments.clear();
                }

                if !unescaped_val.is_empty() {
                    entry.target = unescaped_val;
                    entry.status = TranslationStatus::Translated;
                }

                file.entries.push(entry);
            }
        }

        // Store raw content for accurate serialization
        file.metadata.insert("raw_content".to_string(), content.to_string());

        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        if let Some(raw_content) = file.metadata.get("raw_content") {
            let mut out = String::new();

            for line in raw_content.lines() {
                let trimmed = line.trim();

                if trimmed.starts_with('#') || trimmed.starts_with('!') || trimmed.is_empty() {
                    out.push_str(line);
                    out.push('\n');
                    continue;
                }

                let delim_pos = trimmed.find('=').or_else(|| trimmed.find(':'));
                if let Some(pos) = delim_pos {
                    let key = trimmed[..pos].trim();
                    let delim_char = trimmed.as_bytes()[pos] as char;

                    if let Some(entry) = file.entries.iter().find(|e| e.key == key) {
                        let val = if entry.target.is_empty() {
                            &entry.source
                        } else {
                            &entry.target
                        };
                        out.push_str(&format!("{} {} {}\n", key, delim_char, Self::escape_property(val)));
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

        // Fallback: Generate clean properties file
        let mut out = String::new();
        for entry in &file.entries {
            if let Some(ref comment) = entry.comment {
                for c_line in comment.lines() {
                    out.push_str(&format!("# {}\n", c_line));
                }
            }
            let val = if entry.target.is_empty() {
                &entry.source
            } else {
                &entry.target
            };
            out.push_str(&format!("{} = {}\n", entry.key, Self::escape_property(val)));
        }

        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_properties_parse_and_serialize() {
        let content = "# Application strings\napp.title = TranslatorAPP\napp.greeting = Hello, World!\n";
        let parser = PropertiesParser;
        let file = parser.parse(content, "messages.properties").unwrap();

        assert_eq!(file.entries.len(), 2);
        assert_eq!(file.entries[0].key, "app.title");
        assert_eq!(file.entries[0].source, "TranslatorAPP");
        assert_eq!(file.entries[0].comment.as_deref(), Some("Application strings"));

        let serialized = parser.serialize(&file).unwrap();
        assert!(serialized.contains("app.title = TranslatorAPP"));
    }
}
