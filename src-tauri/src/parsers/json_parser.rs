/// JSON translation file parser.
///
/// Handles common i18n JSON formats:
/// - Flat key-value: `{"key": "value"}`
/// - Nested objects: `{"section": {"key": "value"}}`
/// - i18next style: `{"key": "value", "key_plural": "values"}`
///
/// Keys are flattened using dot notation for nested structures.

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile, TranslationStatus};
use serde_json::Value;

pub struct JsonParser;

impl JsonParser {
    /// Recursively flatten a JSON object into dot-separated key-value pairs.
    fn flatten_json(
        value: &Value,
        prefix: &str,
        entries: &mut Vec<TranslationEntry>,
    ) {
        match value {
            Value::Object(map) => {
                for (key, val) in map {
                    let full_key = if prefix.is_empty() {
                        key.clone()
                    } else {
                        format!("{}.{}", prefix, key)
                    };
                    Self::flatten_json(val, &full_key, entries);
                }
            }
            Value::String(s) => {
                let mut entry = TranslationEntry::new(prefix.to_string(), s.clone());
                // If the source has content, mark as translated (since JSON typically
                // stores translations directly)
                if !s.is_empty() {
                    entry.target = s.clone();
                    entry.status = TranslationStatus::Translated;
                }
                entries.push(entry);
            }
            Value::Array(arr) => {
                for (i, val) in arr.iter().enumerate() {
                    let full_key = format!("{}[{}]", prefix, i);
                    Self::flatten_json(val, &full_key, entries);
                }
            }
            // Skip null, bool, number for translation purposes
            _ => {}
        }
    }

    /// Rebuild a nested JSON object from flat dot-separated entries.
    fn unflatten_entries(entries: &[TranslationEntry]) -> Value {
        let mut root = serde_json::Map::new();

        for entry in entries {
            let value = if entry.target.is_empty() {
                Value::String(entry.source.clone())
            } else {
                Value::String(entry.target.clone())
            };

            let parts: Vec<&str> = entry.key.split('.').collect();
            Self::set_nested(&mut root, &parts, value);
        }

        Value::Object(root)
    }

    /// Set a value in a nested JSON structure using dot-separated path parts.
    fn set_nested(map: &mut serde_json::Map<String, Value>, parts: &[&str], value: Value) {
        if parts.len() == 1 {
            // Check for array notation like key[0]
            if let Some(idx) = parts[0].find('[') {
                let key = &parts[0][..idx];
                let arr = map
                    .entry(key.to_string())
                    .or_insert_with(|| Value::Array(Vec::new()));
                if let Value::Array(vec) = arr {
                    // Parse index
                    let index_str = &parts[0][idx + 1..parts[0].len() - 1];
                    if let Ok(index) = index_str.parse::<usize>() {
                        while vec.len() <= index {
                            vec.push(Value::Null);
                        }
                        vec[index] = value;
                    }
                }
            } else {
                map.insert(parts[0].to_string(), value);
            }
        } else {
            let child = map
                .entry(parts[0].to_string())
                .or_insert_with(|| Value::Object(serde_json::Map::new()));
            if let Value::Object(child_map) = child {
                Self::set_nested(child_map, &parts[1..], value);
            }
        }
    }
}

impl TranslationParser for JsonParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let value: Value = serde_json::from_str(content)
            .map_err(|e| ParseError::Parse(format!("Invalid JSON: {}", e)))?;

        let mut file = TranslationFile::new(path.to_string(), FileFormat::Json);
        let mut entries = Vec::new();

        Self::flatten_json(&value, "", &mut entries);

        file.entries = entries;
        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        let value = Self::unflatten_entries(&file.entries);
        serde_json::to_string_pretty(&value)
            .map_err(|e| ParseError::Serialize(format!("JSON serialization error: {}", e)))
    }
}
