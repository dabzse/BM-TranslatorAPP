/// Qt Linguist (.ts) XML translation parser.
///
/// Handles standard Qt Linguist `.ts` files:
/// ```xml
/// <?xml version="1.0" encoding="utf-8"?>
/// <!DOCTYPE TS>
/// <TS version="2.1" language="hu_HU" sourcelanguage="en_US">
/// <context>
///     <name>MainWindow</name>
///     <message>
///         <location filename="mainwindow.cpp" line="42"/>
///         <source>Open File</source>
///         <comment>Menu action</comment>
///         <translation type="unfinished">Fájl megnyitása</translation>
///     </message>
/// </context>
/// </TS>
/// ```

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile, TranslationStatus};
use regex::Regex;
use std::collections::HashMap;

pub struct TsParser;

impl TsParser {
    fn unescape_xml(s: &str) -> String {
        s.replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .replace("&amp;", "&")
    }

    fn escape_xml(s: &str) -> String {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('"', "&quot;")
            .replace('\'', "&apos;")
    }

    fn extract_attr(attrs: &str, name: &str) -> Option<String> {
        let pattern = format!(r#"(?i)\b{}\s*=\s*["']([^"']*)["']"#, regex::escape(name));
        Regex::new(&pattern)
            .ok()
            .and_then(|re| re.captures(attrs))
            .and_then(|cap| cap.get(1))
            .map(|m| Self::unescape_xml(m.as_str()))
    }

    fn strip_type_attr(attrs: &str) -> String {
        if let Ok(re) = Regex::new(r#"(?i)\s*\btype\s*=\s*["'][^"']*["']"#) {
            re.replace_all(attrs, "").to_string()
        } else {
            attrs.to_string()
        }
    }

    fn set_type_attr(attrs: &str, new_type: Option<&str>) -> String {
        let cleaned = Self::strip_type_attr(attrs);
        let trimmed = cleaned.trim();
        match new_type {
            Some(t) => {
                if trimmed.is_empty() {
                    format!(" type=\"{}\"", t)
                } else {
                    format!(" {} type=\"{}\"", trimmed, t)
                }
            }
            None => {
                if trimmed.is_empty() {
                    String::new()
                } else {
                    format!(" {}", trimmed)
                }
            }
        }
    }

    fn extract_tag_inner(block: &str, tag: &str) -> Option<String> {
        let pattern = format!(r#"(?is)<{}\b[^>]*>(.*?)</{}>"#, tag, tag);
        Regex::new(&pattern)
            .ok()
            .and_then(|re| re.captures(block))
            .and_then(|cap| cap.get(1))
            .map(|m| Self::unescape_xml(m.as_str()))
    }

    fn extract_locations(block: &str) -> Option<String> {
        let loc_re = Regex::new(r#"(?is)<location\b([^>]*)/?>"#).ok()?;
        let mut locs = Vec::new();
        for cap in loc_re.captures_iter(block) {
            let attrs = cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let filename = Self::extract_attr(attrs, "filename").unwrap_or_default();
            let line = Self::extract_attr(attrs, "line").unwrap_or_default();
            if !filename.is_empty() && !line.is_empty() {
                locs.push(format!("{}:{}", filename, line));
            } else if !filename.is_empty() {
                locs.push(filename);
            }
        }
        if locs.is_empty() {
            None
        } else {
            Some(locs.join(", "))
        }
    }

    fn parse_message_block(
        msg_block: &str,
        context_name: Option<&str>,
        seen_keys: &mut HashMap<String, usize>,
    ) -> Option<TranslationEntry> {
        let source = Self::extract_tag_inner(msg_block, "source")?;

        let base_key = match context_name {
            Some(ctx) if !ctx.is_empty() => format!("{}::{}", ctx, source),
            _ => source.clone(),
        };
        let count = seen_keys.entry(base_key.clone()).or_insert(0);
        *count += 1;
        let key = if *count > 1 {
            format!("{}#{}", base_key, count)
        } else {
            base_key
        };

        let mut entry = TranslationEntry::new(key, source.clone());
        entry.context = context_name.map(|s| s.to_string()).filter(|s| !s.is_empty());
        entry.location = Self::extract_locations(msg_block);

        // Combine <comment>, <extracomment>, and <translatorcomment> if present
        let comment_parts: Vec<String> = ["comment", "extracomment", "translatorcomment"]
            .iter()
            .filter_map(|tag| Self::extract_tag_inner(msg_block, tag))
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        entry.comment = if comment_parts.is_empty() {
            None
        } else {
            Some(comment_parts.join("\n"))
        };

        let trans_re = Regex::new(r#"(?is)<translation\b([^>]*)>(.*?)</translation>"#).ok()?;
        let self_closing_trans_re = Regex::new(r#"(?is)<translation\b([^>]*)/>"#).ok()?;

        let (trans_attrs, trans_inner) = if let Some(cap) = trans_re.captures(msg_block) {
            (
                cap.get(1).map(|m| m.as_str()).unwrap_or("").to_string(),
                cap.get(2).map(|m| m.as_str()).unwrap_or("").to_string(),
            )
        } else if let Some(cap) = self_closing_trans_re.captures(msg_block) {
            (
                cap.get(1).map(|m| m.as_str()).unwrap_or("").to_string(),
                String::new(),
            )
        } else {
            (String::new(), String::new())
        };

        let trans_type = Self::extract_attr(&trans_attrs, "type").map(|t| t.to_lowercase());

        // Check for <numerusform> plural forms
        let numerus_re = Regex::new(r#"(?is)<numerusform\b[^>]*>(.*?)</numerusform>"#).ok()?;
        let numerus_forms: Vec<String> = numerus_re
            .captures_iter(&trans_inner)
            .map(|c| Self::unescape_xml(c.get(1).map(|m| m.as_str()).unwrap_or("")))
            .collect();

        if !numerus_forms.is_empty() {
            entry.plural_source = Some(source);
            entry.target = numerus_forms.first().cloned().unwrap_or_default();
            entry.plural_targets = Some(numerus_forms);
        } else {
            entry.target = Self::unescape_xml(&trans_inner);
        }

        let has_text = !entry.target.is_empty()
            || entry
                .plural_targets
                .as_ref()
                .map(|v| v.iter().any(|s| !s.is_empty()))
                .unwrap_or(false);

        entry.status = match trans_type.as_deref() {
            Some("vanished") | Some("obsolete") => TranslationStatus::Obsolete,
            Some("unfinished") => {
                if has_text {
                    TranslationStatus::Fuzzy
                } else {
                    TranslationStatus::Untranslated
                }
            }
            _ => {
                if has_text {
                    TranslationStatus::Translated
                } else {
                    TranslationStatus::Untranslated
                }
            }
        };

        Some(entry)
    }

    fn format_translation_tag(attrs: &str, entry: &TranslationEntry, indent: &str) -> String {
        let new_type = match entry.status {
            TranslationStatus::Obsolete => {
                let existing = Self::extract_attr(attrs, "type");
                match existing.as_deref() {
                    Some("vanished") => Some("vanished"),
                    _ => Some("obsolete"),
                }
            }
            TranslationStatus::Fuzzy => Some("unfinished"),
            TranslationStatus::Untranslated => {
                if entry.target.is_empty() {
                    Some("unfinished")
                } else {
                    None
                }
            }
            TranslationStatus::Translated | TranslationStatus::Reviewed => None,
        };

        let attr_str = Self::set_type_attr(attrs, new_type);

        if let Some(ref forms) = entry.plural_targets {
            if !forms.is_empty() {
                let mut inner = String::from("\n");
                for (i, form) in forms.iter().enumerate() {
                    let val = if i == 0 && !entry.target.is_empty() {
                        &entry.target
                    } else {
                        form
                    };
                    inner.push_str(&format!(
                        "{}    <numerusform>{}</numerusform>\n",
                        indent,
                        Self::escape_xml(val)
                    ));
                }
                inner.push_str(indent);
                return format!("<translation{}>{}</translation>", attr_str, inner);
            }
        }

        format!(
            "<translation{}>{}</translation>",
            attr_str,
            Self::escape_xml(&entry.target)
        )
    }
}

impl TranslationParser for TsParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Ts);

        // Extract <TS ...> attributes for language and sourcelanguage
        if let Ok(ts_re) = Regex::new(r#"(?is)<TS\b([^>]*)>"#) {
            if let Some(cap) = ts_re.captures(content) {
                let attrs = cap.get(1).map(|m| m.as_str()).unwrap_or("");
                if let Some(lang) = Self::extract_attr(attrs, "language") {
                    if !lang.trim().is_empty() {
                        file.target_lang = Some(lang.trim().to_string());
                    }
                }
                if let Some(src_lang) = Self::extract_attr(attrs, "sourcelanguage") {
                    if !src_lang.trim().is_empty() {
                        file.source_lang = Some(src_lang.trim().to_string());
                    }
                }
            }
        }

        let ctx_re = Regex::new(r#"(?is)<context\b[^>]*>(.*?)</context>"#)
            .map_err(|e| ParseError::Parse(e.to_string()))?;
        let msg_re = Regex::new(r#"(?is)<message\b[^>]*>(.*?)</message>"#)
            .map_err(|e| ParseError::Parse(e.to_string()))?;

        let mut seen_keys: HashMap<String, usize> = HashMap::new();
        let mut found_in_context = false;

        for ctx_cap in ctx_re.captures_iter(content) {
            found_in_context = true;
            let ctx_block = ctx_cap.get(1).map(|m| m.as_str()).unwrap_or("");
            let ctx_name = Self::extract_tag_inner(ctx_block, "name");

            for msg_cap in msg_re.captures_iter(ctx_block) {
                let msg_block = msg_cap.get(1).map(|m| m.as_str()).unwrap_or("");
                if let Some(entry) =
                    Self::parse_message_block(msg_block, ctx_name.as_deref(), &mut seen_keys)
                {
                    file.entries.push(entry);
                }
            }
        }

        // Fallback if <message> tags exist without <context>
        if !found_in_context {
            for msg_cap in msg_re.captures_iter(content) {
                let msg_block = msg_cap.get(1).map(|m| m.as_str()).unwrap_or("");
                if let Some(entry) = Self::parse_message_block(msg_block, None, &mut seen_keys) {
                    file.entries.push(entry);
                }
            }
        }

        file.metadata
            .insert("raw_content".to_string(), content.to_string());

        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        if let Some(raw_content) = file.metadata.get("raw_content") {
            let msg_re = Regex::new(r#"(?is)<message\b[^>]*>.*?</message>"#)
                .map_err(|e| ParseError::Serialize(e.to_string()))?;
            let trans_re = Regex::new(
                r#"(?is)(<translation\b([^>]*)>.*?</translation>|<translation\b([^>]*)/>)"#,
            )
            .map_err(|e| ParseError::Serialize(e.to_string()))?;

            let mut out = String::with_capacity(raw_content.len());
            let mut last_end = 0;
            let mut entry_idx = 0;

            for msg_match in msg_re.find_iter(raw_content) {
                let msg_str = msg_match.as_str();
                // Check if this message has a <source> (so it corresponds to a parsed entry)
                if Self::extract_tag_inner(msg_str, "source").is_some()
                    && entry_idx < file.entries.len()
                {
                    out.push_str(&raw_content[last_end..msg_match.start()]);
                    let entry = &file.entries[entry_idx];
                    entry_idx += 1;

                    if let Some(t_cap) = trans_re.captures(msg_str) {
                        if let Some(t_match) = t_cap.get(0) {
                            let attrs = t_cap
                                .get(2)
                                .or_else(|| t_cap.get(3))
                                .map(|m| m.as_str())
                                .unwrap_or("");

                            // Determine indentation before <translation>
                            let before = &msg_str[..t_match.start()];
                            let indent = before
                                .rsplit('\n')
                                .next()
                                .unwrap_or("        ")
                                .chars()
                                .take_while(|c| c.is_whitespace())
                                .collect::<String>();

                            let replacement = Self::format_translation_tag(attrs, entry, &indent);
                            out.push_str(before);
                            out.push_str(&replacement);
                            out.push_str(&msg_str[t_match.end()..]);
                        } else {
                            out.push_str(msg_str);
                        }
                    } else {
                        out.push_str(msg_str);
                    }
                    last_end = msg_match.end();
                }
            }
            out.push_str(&raw_content[last_end..]);
            return Ok(out);
        }

        // Fallback: generate full valid Qt Linguist .ts document
        let mut out = String::new();
        out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
        out.push_str("<!DOCTYPE TS>\n");
        let lang_attr = file
            .target_lang
            .as_deref()
            .map(|l| format!(" language=\"{}\"", Self::escape_xml(l)))
            .unwrap_or_default();
        let src_attr = file
            .source_lang
            .as_deref()
            .map(|l| format!(" sourcelanguage=\"{}\"", Self::escape_xml(l)))
            .unwrap_or_default();
        out.push_str(&format!("<TS version=\"2.1\"{}{}>\n", lang_attr, src_attr));

        let mut by_context: Vec<(String, Vec<&TranslationEntry>)> = Vec::new();
        for entry in &file.entries {
            let ctx = entry
                .context
                .clone()
                .unwrap_or_else(|| "Default".to_string());
            if let Some((_, list)) = by_context.iter_mut().find(|(c, _)| c == &ctx) {
                list.push(entry);
            } else {
                by_context.push((ctx, vec![entry]));
            }
        }

        for (ctx, entries) in by_context {
            out.push_str("<context>\n");
            out.push_str(&format!("    <name>{}</name>\n", Self::escape_xml(&ctx)));
            for entry in entries {
                let numerus_attr = if entry.plural_targets.is_some() {
                    " numerus=\"yes\""
                } else {
                    ""
                };
                out.push_str(&format!("    <message{}>\n", numerus_attr));
                out.push_str(&format!(
                    "        <source>{}</source>\n",
                    Self::escape_xml(&entry.source)
                ));
                if let Some(ref comment) = entry.comment {
                    out.push_str(&format!(
                        "        <comment>{}</comment>\n",
                        Self::escape_xml(comment)
                    ));
                }
                let trans_tag = Self::format_translation_tag("", entry, "        ");
                out.push_str(&format!("        {}\n", trans_tag));
                out.push_str("    </message>\n");
            }
            out.push_str("</context>\n");
        }

        out.push_str("</TS>\n");
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ts_parse_and_roundtrip() {
        let content = r#"<?xml version="1.0" encoding="utf-8"?>
<!DOCTYPE TS>
<TS version="2.1" language="hu_HU" sourcelanguage="en_US">
<context>
    <name>MainWindow</name>
    <message>
        <location filename="mainwindow.cpp" line="42"/>
        <source>Open File</source>
        <comment>Menu action</comment>
        <translation type="unfinished">Fájl megnyitása</translation>
    </message>
    <message>
        <source>Save</source>
        <translation>Mentés</translation>
    </message>
    <message numerus="yes">
        <source>%n item(s)</source>
        <translation>
            <numerusform>%n elem</numerusform>
        </translation>
    </message>
</context>
</TS>"#;

        let parser = TsParser;
        let mut file = parser.parse(content, "app_hu.ts").unwrap();

        assert_eq!(file.target_lang.as_deref(), Some("hu_HU"));
        assert_eq!(file.source_lang.as_deref(), Some("en_US"));
        assert_eq!(file.entries.len(), 3);

        assert_eq!(file.entries[0].context.as_deref(), Some("MainWindow"));
        assert_eq!(file.entries[0].source, "Open File");
        assert_eq!(file.entries[0].target, "Fájl megnyitása");
        assert_eq!(file.entries[0].status, TranslationStatus::Fuzzy);
        assert_eq!(file.entries[0].location.as_deref(), Some("mainwindow.cpp:42"));
        assert_eq!(file.entries[0].comment.as_deref(), Some("Menu action"));

        assert_eq!(file.entries[1].status, TranslationStatus::Translated);
        assert_eq!(file.entries[2].plural_targets.as_ref().unwrap()[0], "%n elem");

        // Mark first entry as Translated and update text
        file.entries[0].target = "Fájl megnyitása...".to_string();
        file.entries[0].status = TranslationStatus::Translated;

        let serialized = parser.serialize(&file).unwrap();
        assert!(serialized.contains("<translation>Fájl megnyitása...</translation>"));
        assert!(serialized.contains("<translation>Mentés</translation>"));
        assert!(serialized.contains("<numerusform>%n elem</numerusform>"));
    }
}
