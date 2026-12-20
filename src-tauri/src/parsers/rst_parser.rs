/// reStructuredText (RST) translation file parser.
///
/// Extracts translatable content from RST files:
/// - Section titles (underlined/overlined with =, -, ~, ^, etc.)
/// - Paragraphs (blocks of text separated by blank lines)
/// - List items (bulleted and numbered)
/// - Admonitions (note, warning, tip, etc.)
/// - Field list values
///
/// Preserves directives, code blocks, and raw blocks as non-translatable.

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile};
use regex::Regex;

pub struct RstParser;

impl RstParser {
    /// Check if a line is a section underline/overline character.
    fn is_section_marker(line: &str) -> bool {
        if line.len() < 2 {
            return false;
        }
        let chars: Vec<char> = line.chars().collect();
        let first = chars[0];
        if !"=-~^`+#*:.\"'_".contains(first) {
            return false;
        }
        chars.iter().all(|c| *c == first)
    }

    /// Check if we're entering a code/literal block.
    fn is_code_block_start(line: &str) -> bool {
        let trimmed = line.trim();
        trimmed.ends_with("::")
            || trimmed.starts_with(".. code-block::")
            || trimmed.starts_with(".. code::")
            || trimmed.starts_with(".. sourcecode::")
            || trimmed.starts_with(".. literalinclude::")
            || trimmed.starts_with(".. raw::")
    }

    /// Check if a line starts a directive we should skip.
    fn is_skip_directive(line: &str) -> bool {
        let trimmed = line.trim();
        trimmed.starts_with(".. image::")
            || trimmed.starts_with(".. figure::")
            || trimmed.starts_with(".. include::")
            || trimmed.starts_with(".. toctree::")
            || trimmed.starts_with(".. contents::")
            || trimmed.starts_with(".. math::")
    }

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

impl TranslationParser for RstParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Rst);
        file.metadata
            .insert("_original".to_string(), content.to_string());

        let lines: Vec<&str> = content.lines().collect();
        let mut entries = Vec::new();
        let mut entry_index: usize = 0;
        let mut current_section = String::new();
        let mut i = 0;
        let mut in_code_block = false;
        let mut code_indent: Option<usize> = None;

        let list_re = Regex::new(r"^(\s*)([-*+]|\d+[.)]) (.+)$").unwrap();

        while i < lines.len() {
            let line = lines[i];

            // Handle code block state
            if in_code_block {
                if line.trim().is_empty() {
                    i += 1;
                    continue;
                }
                let indent = line.len() - line.trim_start().len();
                if let Some(ci) = code_indent {
                    if indent < ci && !line.trim().is_empty() {
                        in_code_block = false;
                        code_indent = None;
                        // Don't skip — reprocess this line
                        continue;
                    }
                } else if !line.trim().is_empty() {
                    code_indent = Some(indent);
                }
                i += 1;
                continue;
            }

            // Check for code blocks
            if Self::is_code_block_start(line) {
                in_code_block = true;
                code_indent = None;
                i += 1;
                continue;
            }

            // Skip directives
            if Self::is_skip_directive(line) {
                // Skip until we find a non-indented, non-empty line
                i += 1;
                while i < lines.len() {
                    if lines[i].trim().is_empty() {
                        i += 1;
                        continue;
                    }
                    if !lines[i].starts_with(' ') && !lines[i].starts_with('\t') {
                        break;
                    }
                    i += 1;
                }
                continue;
            }

            // Section title detection: line followed by underline
            if i + 1 < lines.len()
                && !line.trim().is_empty()
                && Self::is_section_marker(lines[i + 1])
                && lines[i + 1].len() >= line.trim().len()
            {
                let title = line.trim().to_string();
                let key = Self::make_key(&current_section, entry_index, "title");
                let mut entry = TranslationEntry::new(key, title.clone());
                entry.context = Some("section title".to_string());
                entries.push(entry);
                current_section = title;
                entry_index += 1;
                i += 2; // Skip title + underline
                continue;
            }

            // Also handle overline + title + underline
            if Self::is_section_marker(line)
                && i + 2 < lines.len()
                && !lines[i + 1].trim().is_empty()
                && Self::is_section_marker(lines[i + 2])
            {
                let title = lines[i + 1].trim().to_string();
                let key = Self::make_key(&current_section, entry_index, "title");
                let mut entry = TranslationEntry::new(key, title.clone());
                entry.context = Some("section title".to_string());
                entries.push(entry);
                current_section = title;
                entry_index += 1;
                i += 3; // Skip overline + title + underline
                continue;
            }

            // List items
            if let Some(caps) = list_re.captures(line) {
                let text = caps.get(3).unwrap().as_str().to_string();
                let key = Self::make_key(&current_section, entry_index, "li");
                let mut entry = TranslationEntry::new(key, text);
                entry.context = Some("list item".to_string());
                entries.push(entry);
                entry_index += 1;
                i += 1;
                continue;
            }

            // Paragraph: collect continuous non-empty lines
            if !line.trim().is_empty() && !line.starts_with(".. ") {
                let mut para = String::new();
                while i < lines.len() && !lines[i].trim().is_empty() {
                    if Self::is_section_marker(lines[i]) {
                        break;
                    }
                    if !para.is_empty() {
                        para.push(' ');
                    }
                    para.push_str(lines[i].trim());
                    i += 1;
                }
                if !para.is_empty() {
                    let key = Self::make_key(&current_section, entry_index, "p");
                    let mut entry = TranslationEntry::new(key, para);
                    entry.context = Some("paragraph".to_string());
                    entries.push(entry);
                    entry_index += 1;
                }
                continue;
            }

            i += 1;
        }

        file.entries = entries;
        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        // Use source-replacement approach if original is available
        if let Some(original) = file.metadata.get("_original") {
            let mut result = original.clone();
            for entry in &file.entries {
                if !entry.target.is_empty() && entry.target != entry.source {
                    result = result.replace(&entry.source, &entry.target);
                }
            }
            return Ok(result);
        }

        // Fallback reconstruction
        let mut output = String::new();
        for entry in &file.entries {
            let text = if entry.target.is_empty() {
                &entry.source
            } else {
                &entry.target
            };

            match entry.context.as_deref() {
                Some("section title") => {
                    let underline = "=".repeat(text.len());
                    output.push_str(text);
                    output.push('\n');
                    output.push_str(&underline);
                    output.push_str("\n\n");
                }
                Some("list item") => {
                    output.push_str("- ");
                    output.push_str(text);
                    output.push('\n');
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
