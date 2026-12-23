/// Generic & Android XML (.xml) translation parser.
///
/// Supports:
/// - Android `strings.xml` (`<resources><string name="...">`, `<plurals>`, `<string-array>`)
/// - Generic XML localization files (any leaf element with translatable text content)
///
/// Preserves original formatting, comments, attributes, and CDATA sections on round-trip.

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile, TranslationStatus};
use regex::Regex;
use std::collections::HashMap;

pub struct XmlParser;

#[derive(Debug, Clone)]
struct XmlLeafSpan {
    key: String,
    value: String,
    inner_start: usize,
    inner_end: usize,
    is_cdata: bool,
    comment: Option<String>,
}

impl XmlParser {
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

    /// Scans the XML document for leaf elements with text content, skipping comments,
    /// processing instructions, and `translatable="false"` elements.
    fn scan_leaf_elements(content: &str) -> Vec<XmlLeafSpan> {
        let mut spans = Vec::new();
        let bytes = content.as_bytes();
        let len = bytes.len();
        let mut i = 0;

        let mut stack: Vec<(String, Option<String>)> = Vec::new();
        let mut array_counters: HashMap<String, usize> = HashMap::new();
        let mut seen_keys: HashMap<String, usize> = HashMap::new();
        let mut pending_comment: Option<String> = None;

        while i < len {
            if bytes[i] == b'<' {
                // Processing instruction <?...?>
                if content[i..].starts_with("<?") {
                    if let Some(end) = content[i + 2..].find("?>") {
                        i = i + 2 + end + 2;
                        continue;
                    }
                    break;
                }
                // Comment <!--...-->
                if content[i..].starts_with("<!--") {
                    if let Some(end) = content[i + 4..].find("-->") {
                        let comment_text = content[i + 4..i + 4 + end].trim();
                        if !comment_text.is_empty() {
                            pending_comment = Some(comment_text.to_string());
                        }
                        i = i + 4 + end + 3;
                        continue;
                    }
                    break;
                }
                // CDATA outside leaf (shouldn't normally happen at top level)
                if content[i..].starts_with("<![CDATA[") {
                    if let Some(end) = content[i + 9..].find("]]>") {
                        i = i + 9 + end + 3;
                        continue;
                    }
                    break;
                }
                // DOCTYPE or other <!...>
                if content[i..].starts_with("<!") {
                    if let Some(end) = content[i + 2..].find('>') {
                        i = i + 2 + end + 1;
                        continue;
                    }
                    break;
                }
                // Closing tag </...>
                if content[i..].starts_with("</") {
                    if let Some(end) = content[i + 2..].find('>') {
                        stack.pop();
                        pending_comment = None;
                        i = i + 2 + end + 1;
                        continue;
                    }
                    break;
                }

                // Opening tag <tag ...> or self-closing <tag .../>
                let tag_end = match Self::find_tag_end(content, i + 1) {
                    Some(pos) => pos,
                    None => break,
                };
                let tag_body = &content[i + 1..tag_end];
                let self_closing = tag_body.trim_end().ends_with('/');
                let clean_body = if self_closing {
                    tag_body.trim_end().trim_end_matches('/').trim()
                } else {
                    tag_body.trim()
                };

                let (tag_name, attrs) = match clean_body.find(|c: char| c.is_whitespace()) {
                    Some(ws) => (&clean_body[..ws], &clean_body[ws..]),
                    None => (clean_body, ""),
                };

                if self_closing {
                    pending_comment = None;
                    i = tag_end + 1;
                    continue;
                }

                let id_attr = Self::extract_attr(attrs, "name")
                    .or_else(|| Self::extract_attr(attrs, "id"))
                    .or_else(|| Self::extract_attr(attrs, "key"))
                    .or_else(|| Self::extract_attr(attrs, "quantity"));

                let translatable = Self::extract_attr(attrs, "translatable")
                    .map(|v| !v.eq_ignore_ascii_case("false"))
                    .unwrap_or(true);

                let inner_start = tag_end + 1;

                // Check if this element is a leaf (contains text/CDATA directly followed by </tag_name>)
                if let Some((inner_end, is_cdata, raw_text)) =
                    Self::try_read_leaf_inner(content, inner_start, tag_name)
                {
                    let trimmed = raw_text.trim();
                    if translatable && !trimmed.is_empty() {
                        let base_key = Self::build_key(&stack, tag_name, id_attr.as_deref(), &mut array_counters);
                        let count = seen_keys.entry(base_key.clone()).or_insert(0);
                        *count += 1;
                        let key = if *count > 1 {
                            format!("{}#{}", base_key, count)
                        } else {
                            base_key
                        };

                        let value = if is_cdata {
                            raw_text.to_string()
                        } else {
                            Self::unescape_xml(trimmed)
                        };

                        spans.push(XmlLeafSpan {
                            key,
                            value,
                            inner_start,
                            inner_end,
                            is_cdata,
                            comment: pending_comment.take(),
                        });
                    } else {
                        pending_comment = None;
                    }

                    // Advance past </tag_name>
                    if let Some(close_gt) = content[inner_end..].find('>') {
                        i = inner_end + close_gt + 1;
                        continue;
                    }
                }

                // Otherwise it's a container element
                stack.push((tag_name.to_string(), id_attr));
                pending_comment = None;
                i = inner_start;
            } else {
                i += 1;
            }
        }

        spans
    }

    fn find_tag_end(content: &str, start: usize) -> Option<usize> {
        let bytes = content.as_bytes();
        let mut quote: Option<u8> = None;
        let mut i = start;
        while i < bytes.len() {
            let b = bytes[i];
            if let Some(q) = quote {
                if b == q {
                    quote = None;
                }
            } else if b == b'"' || b == b'\'' {
                quote = Some(b);
            } else if b == b'>' {
                return Some(i);
            }
            i += 1;
        }
        None
    }

    fn try_read_leaf_inner<'a>(
        content: &'a str,
        inner_start: usize,
        tag_name: &str,
    ) -> Option<(usize, bool, &'a str)> {
        let rest = &content[inner_start..];
        let trimmed_start = rest.trim_start();
        let leading_ws = rest.len() - trimmed_start.len();

        if trimmed_start.starts_with("<![CDATA[") {
            let cdata_start = inner_start + leading_ws + 9;
            let cdata_rel_end = content[cdata_start..].find("]]>")?;
            let cdata_end = cdata_start + cdata_rel_end;
            let after_cdata = content[cdata_end + 3..].trim_start();
            let expected_close = format!("</{}", tag_name);
            if after_cdata.starts_with(&expected_close) {
                let close_offset = content.len() - after_cdata.len();
                return Some((close_offset, true, &content[cdata_start..cdata_end]));
            }
            return None;
        }

        // Plain text until next '<'
        let next_lt = rest.find('<')?;
        let after_lt = &rest[next_lt..];
        let expected_close = format!("</{}", tag_name);
        if after_lt.starts_with(&expected_close) {
            let after_name = &after_lt[expected_close.len()..];
            if after_name.trim_start().starts_with('>') {
                return Some((inner_start + next_lt, false, &rest[..next_lt]));
            }
        }

        None
    }

    fn build_key(
        stack: &[(String, Option<String>)],
        tag_name: &str,
        id_attr: Option<&str>,
        array_counters: &mut HashMap<String, usize>,
    ) -> String {
        // Android <string name="app_name">
        if tag_name == "string" {
            if let Some(name) = id_attr {
                return name.to_string();
            }
        }

        // Android <plurals name="items"><item quantity="one"> or <string-array name="arr"><item>
        if tag_name == "item" {
            if let Some((_, Some(parent_name))) = stack.last() {
                if let Some(qty) = id_attr {
                    return format!("{}[{}]", parent_name, qty);
                }
                let idx = array_counters.entry(parent_name.clone()).or_insert(0);
                let key = format!("{}[{}]", parent_name, *idx);
                *idx += 1;
                return key;
            }
        }

        // Generic XML: build path from stack (skipping root if there are deeper elements)
        let mut parts: Vec<String> = stack
            .iter()
            .skip(1)
            .map(|(t, id)| match id {
                Some(v) => format!("{}[{}]", t, v),
                None => t.clone(),
            })
            .collect();

        let leaf_part = match id_attr {
            Some(v) if stack.len() <= 1 => v.to_string(),
            Some(v) => format!("{}[{}]", tag_name, v),
            None => tag_name.to_string(),
        };
        parts.push(leaf_part);
        parts.join(".")
    }
}

impl TranslationParser for XmlParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Xml);
        let spans = Self::scan_leaf_elements(content);

        for span in spans {
            let mut entry = TranslationEntry::new(span.key, span.value.clone());
            entry.comment = span.comment;
            if !span.value.is_empty() {
                entry.target = span.value;
                entry.status = TranslationStatus::Translated;
            }
            file.entries.push(entry);
        }

        file.metadata
            .insert("raw_content".to_string(), content.to_string());

        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        if let Some(raw_content) = file.metadata.get("raw_content") {
            let spans = Self::scan_leaf_elements(raw_content);
            let entry_map: HashMap<&str, &TranslationEntry> = file
                .entries
                .iter()
                .map(|e| (e.key.as_str(), e))
                .collect();

            let mut out = String::with_capacity(raw_content.len());
            let mut last_end = 0;

            for span in spans {
                out.push_str(&raw_content[last_end..span.inner_start]);
                if let Some(entry) = entry_map.get(span.key.as_str()) {
                    let val = if entry.target.is_empty() {
                        &entry.source
                    } else {
                        &entry.target
                    };
                    if span.is_cdata {
                        out.push_str(&format!("<![CDATA[{}]]>", val));
                    } else {
                        out.push_str(&Self::escape_xml(val));
                    }
                } else {
                    out.push_str(&raw_content[span.inner_start..span.inner_end]);
                }
                last_end = span.inner_end;
            }
            out.push_str(&raw_content[last_end..]);
            return Ok(out);
        }

        // Fallback: generate clean XML document
        let mut out = String::from("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<resources>\n");
        for entry in &file.entries {
            let val = if entry.target.is_empty() {
                &entry.source
            } else {
                &entry.target
            };
            if let Some(ref comment) = entry.comment {
                out.push_str(&format!("    <!-- {} -->\n", comment));
            }
            out.push_str(&format!(
                "    <string name=\"{}\">{}</string>\n",
                Self::escape_xml(&entry.key),
                Self::escape_xml(val)
            ));
        }
        out.push_str("</resources>\n");
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_android_strings_xml_roundtrip() {
        let content = r#"<?xml version="1.0" encoding="utf-8"?>
<resources>
    <!-- App Name -->
    <string name="app_name">TranslatorAPP</string>
    <string name="non_translatable" translatable="false">API_KEY</string>
    <string name="greeting">Hello &amp; Welcome</string>
    <plurals name="items">
        <item quantity="one">%d item</item>
        <item quantity="other">%d items</item>
    </plurals>
    <string-array name="colors">
        <item>Red</item>
        <item>Blue</item>
    </string-array>
</resources>"#;

        let parser = XmlParser;
        let mut file = parser.parse(content, "strings.xml").unwrap();

        assert_eq!(file.entries.len(), 6);
        assert_eq!(file.entries[0].key, "app_name");
        assert_eq!(file.entries[0].source, "TranslatorAPP");
        assert_eq!(file.entries[0].comment.as_deref(), Some("App Name"));
        assert_eq!(file.entries[1].key, "greeting");
        assert_eq!(file.entries[1].source, "Hello & Welcome");
        assert_eq!(file.entries[2].key, "items[one]");
        assert_eq!(file.entries[3].key, "items[other]");
        assert_eq!(file.entries[4].key, "colors[0]");
        assert_eq!(file.entries[5].key, "colors[1]");

        file.entries[1].target = "Üdvözlet & Szia".to_string();
        file.entries[4].target = "Piros".to_string();

        let serialized = parser.serialize(&file).unwrap();
        assert!(serialized.contains("<string name=\"non_translatable\" translatable=\"false\">API_KEY</string>"));
        assert!(serialized.contains("<string name=\"greeting\">Üdvözlet &amp; Szia</string>"));
        assert!(serialized.contains("<item>Piros</item>"));
    }

    #[test]
    fn test_generic_xml_with_cdata() {
        let content = r#"<?xml version="1.0" encoding="utf-8"?>
<localization>
    <section id="menu">
        <title>Main Menu</title>
        <html_help><![CDATA[<b>Help</b> text]]></html_help>
    </section>
</localization>"#;

        let parser = XmlParser;
        let mut file = parser.parse(content, "ui.xml").unwrap();
        assert_eq!(file.entries.len(), 2);
        assert_eq!(file.entries[0].key, "section[menu].title");
        assert_eq!(file.entries[0].source, "Main Menu");
        assert_eq!(file.entries[1].source, "<b>Help</b> text");

        file.entries[0].target = "Főmenü".to_string();
        file.entries[1].target = "<b>Súgó</b> szöveg".to_string();

        let serialized = parser.serialize(&file).unwrap();
        assert!(serialized.contains("<title>Főmenü</title>"));
        assert!(serialized.contains("<html_help><![CDATA[<b>Súgó</b> szöveg]]></html_help>"));
    }
}
