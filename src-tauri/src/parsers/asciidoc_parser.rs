/// AsciiDoc translation file parser.
///
/// Extracts translatable content from AsciiDoc files:
/// - Document title and section titles (= Title, == Section, etc.)
/// - Paragraphs
/// - List items (unordered *, ordered ., description ::)
/// - Admonitions (NOTE:, TIP:, WARNING:, CAUTION:, IMPORTANT:)
/// - Table cells
///
/// Preserves:
/// - Source/listing blocks (----/...., [source,lang])
/// - Passthrough blocks (++++, pass:[])
/// - Comment blocks (////)
/// - Attributes (:key: value)

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile};
use regex::Regex;

pub struct AsciidocParser;

impl AsciidocParser {
    fn make_key(section: &str, index: usize, kind: &str) -> String {
        if section.is_empty() {
            format!("{}_{}", kind, index)
        } else {
            let slug: String = section
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect();
            let slug = slug.trim_matches('_');
            format!("{}.{}_{}", slug, kind, index)
        }
    }
}

impl TranslationParser for AsciidocParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Asciidoc);
        file.metadata
            .insert("_original".to_string(), content.to_string());

        let lines: Vec<&str> = content.lines().collect();
        let mut entries = Vec::new();
        let mut entry_index: usize = 0;
        let mut current_section = String::new();
        let mut i = 0;

        let heading_re = Regex::new(r"^(={1,6})\s+(.+)$").unwrap();
        let unordered_list_re = Regex::new(r"^(\*{1,5})\s+(.+)$").unwrap();
        let ordered_list_re = Regex::new(r"^(\.{1,5})\s+(.+)$").unwrap();
        let desc_list_re = Regex::new(r"^(.+)::(\s+(.+))?$").unwrap();
        let admonition_re =
            Regex::new(r"^(NOTE|TIP|WARNING|CAUTION|IMPORTANT):\s+(.+)$").unwrap();
        let attribute_re = Regex::new(r"^:([^:]+):\s*(.*)$").unwrap();

        // Block delimiters
        let block_delimiters = ["----", "....", "++++", "////", "====", "****", "--"];

        while i < lines.len() {
            let line = lines[i];
            let trimmed = line.trim();

            // Skip empty lines
            if trimmed.is_empty() {
                i += 1;
                continue;
            }

            // Block delimiters — skip until matching close
            let is_block = block_delimiters.iter().any(|d| trimmed == *d);
            if is_block {
                let delimiter = trimmed.to_string();
                i += 1;
                while i < lines.len() {
                    if lines[i].trim() == delimiter {
                        i += 1;
                        break;
                    }
                    i += 1;
                }
                continue;
            }

            // Block anchor/role/option lines
            if trimmed.starts_with('[') && trimmed.ends_with(']') {
                // Skip block attribute lines like [source,rust] or [#id]
                i += 1;
                continue;
            }

            // Document attributes
            if let Some(caps) = attribute_re.captures(trimmed) {
                let key = caps.get(1).unwrap().as_str();
                let value = caps.get(2).map_or("", |m| m.as_str());
                file.metadata
                    .insert(key.to_string(), value.to_string());
                i += 1;
                continue;
            }

            // Conditional directives
            if trimmed.starts_with("ifdef::") || trimmed.starts_with("ifndef::") || trimmed.starts_with("ifeval::") || trimmed == "endif::[]" {
                i += 1;
                continue;
            }

            // Include directives
            if trimmed.starts_with("include::") {
                i += 1;
                continue;
            }

            // Headings
            if let Some(caps) = heading_re.captures(trimmed) {
                let level = caps.get(1).unwrap().as_str().len();
                let title = caps.get(2).unwrap().as_str().trim().to_string();
                let key = Self::make_key(
                    &current_section,
                    entry_index,
                    &format!("h{}", level),
                );
                let mut entry = TranslationEntry::new(key, title.clone());
                entry.context = Some(format!("heading level {}", level));
                entries.push(entry);
                current_section = title;
                entry_index += 1;
                i += 1;
                continue;
            }

            // Admonitions
            if let Some(caps) = admonition_re.captures(trimmed) {
                let kind = caps.get(1).unwrap().as_str().to_lowercase();
                let text = caps.get(2).unwrap().as_str().to_string();
                let key =
                    Self::make_key(&current_section, entry_index, &kind);
                let mut entry = TranslationEntry::new(key, text);
                entry.context = Some(format!("admonition: {}", kind));
                entries.push(entry);
                entry_index += 1;
                i += 1;
                continue;
            }

            // Unordered list items
            if let Some(caps) = unordered_list_re.captures(trimmed) {
                let text = caps.get(2).unwrap().as_str().to_string();
                let key = Self::make_key(&current_section, entry_index, "li");
                let mut entry = TranslationEntry::new(key, text);
                entry.context = Some("list item".to_string());
                entries.push(entry);
                entry_index += 1;
                i += 1;
                continue;
            }

            // Ordered list items
            if let Some(caps) = ordered_list_re.captures(trimmed) {
                let text = caps.get(2).unwrap().as_str().to_string();
                let key = Self::make_key(&current_section, entry_index, "oli");
                let mut entry = TranslationEntry::new(key, text);
                entry.context = Some("ordered list item".to_string());
                entries.push(entry);
                entry_index += 1;
                i += 1;
                continue;
            }

            // Description list items
            if let Some(caps) = desc_list_re.captures(trimmed) {
                let term = caps.get(1).unwrap().as_str().trim().to_string();
                let key =
                    Self::make_key(&current_section, entry_index, "dt");
                let mut entry = TranslationEntry::new(key, term);
                entry.context = Some("description list term".to_string());
                entries.push(entry);
                entry_index += 1;

                if let Some(desc) = caps.get(3) {
                    let desc_text = desc.as_str().trim().to_string();
                    if !desc_text.is_empty() {
                        let key = Self::make_key(
                            &current_section,
                            entry_index,
                            "dd",
                        );
                        let mut entry =
                            TranslationEntry::new(key, desc_text);
                        entry.context =
                            Some("description list description".to_string());
                        entries.push(entry);
                        entry_index += 1;
                    }
                }
                i += 1;
                continue;
            }

            // Paragraph — collect continuous non-empty lines
            let mut para = String::new();
            while i < lines.len() && !lines[i].trim().is_empty() {
                let l = lines[i].trim();
                // Stop if we hit a structural element
                if heading_re.is_match(l)
                    || block_delimiters.iter().any(|d| l == *d)
                    || (l.starts_with('[') && l.ends_with(']'))
                    || attribute_re.is_match(l)
                {
                    break;
                }
                if !para.is_empty() {
                    para.push(' ');
                }
                para.push_str(l);
                i += 1;
            }
            if !para.is_empty() {
                let key = Self::make_key(&current_section, entry_index, "p");
                let mut entry = TranslationEntry::new(key, para);
                entry.context = Some("paragraph".to_string());
                entries.push(entry);
                entry_index += 1;
            } else {
                i += 1;
            }
        }

        file.entries = entries;
        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        if let Some(original) = file.metadata.get("_original") {
            let mut result = original.clone();
            for entry in &file.entries {
                if !entry.target.is_empty() && entry.target != entry.source {
                    result = result.replace(&entry.source, &entry.target);
                }
            }
            return Ok(result);
        }

        let mut output = String::new();
        for entry in &file.entries {
            let text = if entry.target.is_empty() {
                &entry.source
            } else {
                &entry.target
            };

            match entry.context.as_deref() {
                Some(ctx) if ctx.starts_with("heading level") => {
                    let level: usize = ctx
                        .strip_prefix("heading level ")
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(1);
                    output.push_str(&"=".repeat(level));
                    output.push(' ');
                    output.push_str(text);
                    output.push_str("\n\n");
                }
                Some("list item") => {
                    output.push_str("* ");
                    output.push_str(text);
                    output.push('\n');
                }
                Some("ordered list item") => {
                    output.push_str(". ");
                    output.push_str(text);
                    output.push('\n');
                }
                Some(ctx) if ctx.starts_with("admonition:") => {
                    let kind = ctx
                        .strip_prefix("admonition: ")
                        .unwrap_or("note")
                        .to_uppercase();
                    output.push_str(&format!("{}: {}\n\n", kind, text));
                }
                _ => {
                    output.push_str(text);
                    output.push_str("\n\n");
                }
            }
        }

        Ok(output)
    }
}
