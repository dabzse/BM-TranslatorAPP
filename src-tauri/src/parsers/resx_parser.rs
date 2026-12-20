/// .NET XML Resource (.resx) translation parser.
///
/// Handles standard Visual Studio / .NET RESX files:
/// ```xml
/// <data name="AppTitle" xml:space="preserve">
///   <value>TranslatorAPP</value>
///   <comment>Main window title</comment>
/// </data>
/// ```

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile, TranslationStatus};
use regex::Regex;

pub struct ResxParser;

impl ResxParser {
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
}

impl TranslationParser for ResxParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Resx);

        // Regex to capture each <data name="..."> ... </data>
        let data_regex = Regex::new(r#"(?is)<data\s+name="(?P<name>[^"]+)"[^>]*>(?P<content>.*?)</data>"#)
            .map_err(|e| ParseError::Parse(e.to_string()))?;

        let value_regex = Regex::new(r#"(?is)<value>(?P<val>.*?)</value>"#)
            .map_err(|e| ParseError::Parse(e.to_string()))?;

        let comment_regex = Regex::new(r#"(?is)<comment>(?P<com>.*?)</comment>"#)
            .map_err(|e| ParseError::Parse(e.to_string()))?;

        for cap in data_regex.captures_iter(content) {
            let name = cap.name("name").map(|m| m.as_str()).unwrap_or("").to_string();
            let block_content = cap.name("content").map(|m| m.as_str()).unwrap_or("");

            let value_text = if let Some(vcap) = value_regex.captures(block_content) {
                Self::unescape_xml(vcap.name("val").map(|m| m.as_str()).unwrap_or("").trim())
            } else {
                String::new()
            };

            let comment_text = comment_regex.captures(block_content).map(|ccap| {
                Self::unescape_xml(ccap.name("com").map(|m| m.as_str()).unwrap_or("").trim())
            });

            let mut entry = TranslationEntry::new(name, value_text.clone());
            entry.comment = comment_text;

            if !value_text.is_empty() {
                entry.target = value_text;
                entry.status = TranslationStatus::Translated;
            }

            file.entries.push(entry);
        }

        // Store raw content for round-trip serialization
        file.metadata.insert("raw_content".to_string(), content.to_string());

        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        if let Some(raw_content) = file.metadata.get("raw_content") {
            let mut result = raw_content.clone();

            for entry in &file.entries {
                let val = if entry.target.is_empty() {
                    &entry.source
                } else {
                    &entry.target
                };
                let escaped_val = Self::escape_xml(val);

                // Match specific <data name="KEY" ...><value>...</value>
                let pattern = format!(
                    r#"(?is)(<data\s+name="{}"[^>]*>.*?<value>)(.*?)(</value>)"#,
                    regex::escape(&entry.key)
                );

                if let Ok(re) = Regex::new(&pattern) {
                    let replacement = format!("${{1}}{}${{3}}", escaped_val);
                    result = re.replace(&result, replacement.as_str()).to_string();
                }
            }

            return Ok(result);
        }

        // Fallback: Generate full valid .resx document
        let mut out = String::new();
        out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>\n");
        out.push_str("<root>\n");
        out.push_str("  <resheader name=\"resmimetype\">\n    <value>text/microsoft-resx</value>\n  </resheader>\n");
        out.push_str("  <resheader name=\"version\">\n    <value>2.0</value>\n  </resheader>\n");
        out.push_str("  <resheader name=\"reader\">\n    <value>System.Resources.ResXResourceReader, System.Windows.Forms, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089</value>\n  </resheader>\n");
        out.push_str("  <resheader name=\"writer\">\n    <value>System.Resources.ResXResourceWriter, System.Windows.Forms, Version=4.0.0.0, Culture=neutral, PublicKeyToken=b77a5c561934e089</value>\n  </resheader>\n");

        for entry in &file.entries {
            let val = if entry.target.is_empty() {
                &entry.source
            } else {
                &entry.target
            };
            out.push_str(&format!(
                "  <data name=\"{}\" xml:space=\"preserve\">\n    <value>{}</value>\n",
                Self::escape_xml(&entry.key),
                Self::escape_xml(val)
            ));
            if let Some(ref comment) = entry.comment {
                out.push_str(&format!(
                    "    <comment>{}</comment>\n",
                    Self::escape_xml(comment)
                ));
            }
            out.push_str("  </data>\n");
        }

        out.push_str("</root>\n");

        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_resx_parse_and_serialize() {
        let content = r#"<?xml version="1.0" encoding="utf-8"?>
<root>
  <data name="AppTitle" xml:space="preserve">
    <value>TranslatorAPP</value>
    <comment>App title</comment>
  </data>
  <data name="MsgGreeting" xml:space="preserve">
    <value>Hello &amp; Welcome &lt;User&gt;</value>
  </data>
</root>"#;
        let parser = ResxParser;
        let file = parser.parse(content, "test.resx").unwrap();

        assert_eq!(file.entries.len(), 2);
        assert_eq!(file.entries[0].key, "AppTitle");
        assert_eq!(file.entries[0].source, "TranslatorAPP");
        assert_eq!(file.entries[0].comment.as_deref(), Some("App title"));
        assert_eq!(file.entries[1].source, "Hello & Welcome <User>");

        let serialized = parser.serialize(&file).unwrap();
        assert!(serialized.contains("AppTitle"));
        assert!(serialized.contains("TranslatorAPP"));
    }
}
