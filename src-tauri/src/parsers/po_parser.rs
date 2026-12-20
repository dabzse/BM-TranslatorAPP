/// PO/Gettext file parser.
///
/// Handles the standard PO format used by GNU gettext:
/// - msgid / msgstr pairs
/// - msgctxt (context)
/// - msgid_plural / msgstr[N] (plural forms)
/// - Translator comments (#), extracted comments (#.), references (#:)
/// - Flags (#, fuzzy, c-format, etc.)
/// - File header with metadata

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile, TranslationStatus};
use regex::Regex;

pub struct PoParser;

/// State machine for PO file parsing.
#[derive(Debug, PartialEq)]
enum PoState {
    Initial,
    InComment,
    InMsgctxt,
    InMsgid,
    InMsgidPlural,
    InMsgstr,
    InMsgstrPlural(usize),
}

struct PoBlock {
    translator_comments: Vec<String>,
    extracted_comments: Vec<String>,
    references: Vec<String>,
    flags: Vec<String>,
    msgctxt: Option<String>,
    msgid: String,
    msgid_plural: Option<String>,
    msgstr: String,
    msgstr_plurals: Vec<String>,
}

impl PoBlock {
    fn new() -> Self {
        Self {
            translator_comments: Vec::new(),
            extracted_comments: Vec::new(),
            references: Vec::new(),
            flags: Vec::new(),
            msgctxt: None,
            msgid: String::new(),
            msgid_plural: None,
            msgstr: String::new(),
            msgstr_plurals: Vec::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.msgid.is_empty()
            && self.msgstr.is_empty()
            && self.translator_comments.is_empty()
    }

    fn is_header(&self) -> bool {
        self.msgid.is_empty() && !self.msgstr.is_empty()
    }

    fn is_fuzzy(&self) -> bool {
        self.flags.iter().any(|f| f.contains("fuzzy"))
    }
}

impl PoParser {
    /// Unquote a PO string value: remove surrounding quotes and unescape.
    fn unquote(s: &str) -> String {
        let s = s.trim();
        if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
            let inner = &s[1..s.len() - 1];
            inner
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\")
        } else {
            s.to_string()
        }
    }

    /// Quote a string for PO output.
    fn quote(s: &str) -> String {
        let escaped = s
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
            .replace('\t', "\\t");

        // Split multi-line strings
        if escaped.contains('\n') {
            let parts: Vec<&str> = escaped.split('\n').collect();
            let mut result = String::from("\"\"\n");
            for (i, part) in parts.iter().enumerate() {
                if i < parts.len() - 1 {
                    result.push_str(&format!("\"{}\\n\"\n", part));
                } else if !part.is_empty() {
                    result.push_str(&format!("\"{}\"", part));
                }
            }
            result
        } else {
            format!("\"{}\"", escaped)
        }
    }

    /// Parse header metadata from the PO header msgstr.
    fn parse_header(
        header_str: &str,
    ) -> std::collections::HashMap<String, String> {
        let mut map = std::collections::HashMap::new();
        for line in header_str.lines() {
            if let Some(pos) = line.find(':') {
                let key = line[..pos].trim().to_string();
                let value = line[pos + 1..].trim().to_string();
                if !key.is_empty() {
                    map.insert(key, value);
                }
            }
        }
        map
    }

    /// Parse all blocks from PO file content.
    fn parse_blocks(content: &str) -> Vec<PoBlock> {
        let mut blocks: Vec<PoBlock> = Vec::new();
        let mut current = PoBlock::new();
        let mut state = PoState::Initial;

        let msgstr_plural_re =
            Regex::new(r#"^msgstr\[(\d+)\]\s+"#).unwrap();

        for line in content.lines() {
            let trimmed = line.trim();

            // Empty line: commit current block
            if trimmed.is_empty() {
                if !current.is_empty() || !current.msgstr.is_empty() {
                    blocks.push(current);
                    current = PoBlock::new();
                    state = PoState::Initial;
                }
                continue;
            }

            // Translator comment
            if trimmed.starts_with("# ") || trimmed == "#" {
                current
                    .translator_comments
                    .push(trimmed.trim_start_matches("# ").to_string());
                state = PoState::InComment;
                continue;
            }

            // Extracted comment
            if trimmed.starts_with("#.") {
                current
                    .extracted_comments
                    .push(trimmed[2..].trim().to_string());
                continue;
            }

            // Reference
            if trimmed.starts_with("#:") {
                current.references.push(trimmed[2..].trim().to_string());
                continue;
            }

            // Flags
            if trimmed.starts_with("#,") {
                current.flags.push(trimmed[2..].trim().to_string());
                continue;
            }

            // Previous string comment (skip)
            if trimmed.starts_with("#|") || trimmed.starts_with("#~") {
                continue;
            }

            // msgctxt
            if trimmed.starts_with("msgctxt ") {
                let val = &trimmed[8..];
                current.msgctxt = Some(Self::unquote(val));
                state = PoState::InMsgctxt;
                continue;
            }

            // msgid_plural
            if trimmed.starts_with("msgid_plural ") {
                let val = &trimmed[13..];
                current.msgid_plural = Some(Self::unquote(val));
                state = PoState::InMsgidPlural;
                continue;
            }

            // msgid
            if trimmed.starts_with("msgid ") {
                let val = &trimmed[6..];
                current.msgid = Self::unquote(val);
                state = PoState::InMsgid;
                continue;
            }

            // msgstr[N]
            if let Some(caps) = msgstr_plural_re.captures(trimmed) {
                let n: usize = caps[1].parse().unwrap_or(0);
                let val_start = caps.get(0).unwrap().end() - 1;
                let val = &trimmed[val_start..];
                let unquoted = Self::unquote(val);

                while current.msgstr_plurals.len() <= n {
                    current.msgstr_plurals.push(String::new());
                }
                current.msgstr_plurals[n] = unquoted;
                state = PoState::InMsgstrPlural(n);
                continue;
            }

            // msgstr
            if trimmed.starts_with("msgstr ") {
                let val = &trimmed[7..];
                current.msgstr = Self::unquote(val);
                state = PoState::InMsgstr;
                continue;
            }

            // Continuation line (quoted string)
            if trimmed.starts_with('"') {
                let val = Self::unquote(trimmed);
                match state {
                    PoState::InMsgctxt => {
                        if let Some(ref mut ctx) = current.msgctxt {
                            ctx.push_str(&val);
                        }
                    }
                    PoState::InMsgid => {
                        current.msgid.push_str(&val);
                    }
                    PoState::InMsgidPlural => {
                        if let Some(ref mut p) = current.msgid_plural {
                            p.push_str(&val);
                        }
                    }
                    PoState::InMsgstr => {
                        current.msgstr.push_str(&val);
                    }
                    PoState::InMsgstrPlural(n) => {
                        if n < current.msgstr_plurals.len() {
                            current.msgstr_plurals[n].push_str(&val);
                        }
                    }
                    _ => {}
                }
            }
        }

        // Don't forget the last block
        if !current.is_empty() || !current.msgstr.is_empty() {
            blocks.push(current);
        }

        blocks
    }
}

impl TranslationParser for PoParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let blocks = Self::parse_blocks(content);
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Po);

        for block in blocks {
            // Header block
            if block.is_header() {
                file.metadata = Self::parse_header(&block.msgstr);
                if let Some(lang) = file.metadata.get("Language") {
                    file.target_lang = Some(lang.clone());
                }
                continue;
            }

            // Skip empty msgid (shouldn't happen after header check, but just in case)
            if block.msgid.is_empty() {
                continue;
            }

            let key = if let Some(ref ctx) = block.msgctxt {
                format!("{}|{}", ctx, block.msgid)
            } else {
                block.msgid.clone()
            };

            let mut entry = TranslationEntry::new(key, block.msgid.clone());
            entry.target = block.msgstr.clone();
            entry.context = block.msgctxt.clone();
            entry.plural_source = block.msgid_plural.clone();

            if !block.msgstr_plurals.is_empty() {
                entry.plural_targets = Some(block.msgstr_plurals.clone());
            }

            // Determine status
            if block.is_fuzzy() {
                entry.status = TranslationStatus::Fuzzy;
            } else if entry.target.is_empty()
                && entry.plural_targets.as_ref().map_or(true, |p| p.iter().all(|s| s.is_empty()))
            {
                entry.status = TranslationStatus::Untranslated;
            } else {
                entry.status = TranslationStatus::Translated;
            }

            // Comments
            if !block.translator_comments.is_empty() {
                entry.comment = Some(block.translator_comments.join("\n"));
            }
            if !block.extracted_comments.is_empty() {
                let existing = entry.comment.unwrap_or_default();
                entry.comment = Some(if existing.is_empty() {
                    format!("[extracted] {}", block.extracted_comments.join("\n"))
                } else {
                    format!("{}\n[extracted] {}", existing, block.extracted_comments.join("\n"))
                });
            }

            // References
            if !block.references.is_empty() {
                entry.location = Some(block.references.join(", "));
            }

            file.entries.push(entry);
        }

        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        let mut output = String::new();

        // Write header
        output.push_str("# Translation file generated by TranslatorAPP\n");
        output.push_str("#\n");
        output.push_str("msgid \"\"\n");
        output.push_str("msgstr \"\"\n");

        // Default headers
        let default_headers = vec![
            ("Project-Id-Version", ""),
            ("Report-Msgid-Bugs-To", ""),
            ("POT-Creation-Date", ""),
            ("PO-Revision-Date", ""),
            ("Last-Translator", ""),
            ("Language-Team", ""),
            ("Language", file.target_lang.as_deref().unwrap_or("")),
            ("MIME-Version", "1.0"),
            ("Content-Type", "text/plain; charset=UTF-8"),
            ("Content-Transfer-Encoding", "8bit"),
            ("X-Generator", concat!("TranslatorAPP ", env!("CARGO_PKG_VERSION"))),
        ];

        for (key, default) in &default_headers {
            let value = file
                .metadata
                .get(*key)
                .map(|s| s.as_str())
                .unwrap_or(default);
            output.push_str(&format!("\"{}:{}\\n\"\n", key, value));
        }

        for (key, value) in &file.metadata {
            if !default_headers.iter().any(|(k, _)| k == key) {
                output.push_str(&format!("\"{}:{}\\n\"\n", key, value));
            }
        }
        output.push('\n');

        // Write entries
        for entry in &file.entries {
            // Translator comments
            if let Some(ref comment) = entry.comment {
                for line in comment.lines() {
                    if !line.starts_with("[extracted]") {
                        output.push_str(&format!("# {}\n", line));
                    }
                }
                // Extracted comments
                for line in comment.lines() {
                    if let Some(text) = line.strip_prefix("[extracted] ") {
                        output.push_str(&format!("#. {}\n", text));
                    }
                }
            }

            // References
            if let Some(ref location) = entry.location {
                output.push_str(&format!("#: {}\n", location));
            }

            // Flags
            if entry.status == TranslationStatus::Fuzzy {
                output.push_str("#, fuzzy\n");
            }

            // Context
            if let Some(ref ctx) = entry.context {
                output.push_str(&format!("msgctxt {}\n", Self::quote(ctx)));
            }

            // msgid
            output.push_str(&format!("msgid {}\n", Self::quote(&entry.source)));

            // Plural forms
            if let Some(ref plural) = entry.plural_source {
                output.push_str(&format!("msgid_plural {}\n", Self::quote(plural)));
                if let Some(ref plurals) = entry.plural_targets {
                    for (i, p) in plurals.iter().enumerate() {
                        output.push_str(&format!("msgstr[{}] {}\n", i, Self::quote(p)));
                    }
                } else {
                    output.push_str("msgstr[0] \"\"\n");
                    output.push_str("msgstr[1] \"\"\n");
                }
            } else {
                output.push_str(&format!("msgstr {}\n", Self::quote(&entry.target)));
            }

            output.push('\n');
        }

        Ok(output)
    }
}
