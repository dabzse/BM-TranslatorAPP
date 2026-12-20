/// GNU gettext binary MO file compiler.
///
/// Implements full specification of the GNU gettext .mo file format.
/// Produces binaries completely compatible with msgfmt / msgunfmt and GNU gettext runtime:
/// - Little-endian 0x950412de magic number
/// - Lexicographically sorted original strings table (using BTreeMap)
/// - Empty string "" header metadata at index 0
/// - Context separation using ASCII \x04
/// - Plural forms separation using NUL \0
/// - Skips fuzzy entries and empty translations

use crate::models::{TranslationFile, TranslationStatus};
use std::collections::BTreeMap;

pub struct MoCompiler;

impl MoCompiler {
    /// Compiles a TranslationFile into binary GNU gettext .mo format bytes.
    pub fn compile(file: &TranslationFile) -> Vec<u8> {
        // Collect all translatable string pairs (original_key_bytes, translated_value_bytes)
        // BTreeMap ensures strict lexicographical sorting by original byte sequences,
        // which is required for gettext runtime binary search.
        let mut string_map: BTreeMap<Vec<u8>, Vec<u8>> = BTreeMap::new();

        // 1. Header entry (msgid is empty string "")
        let header_bytes = Self::build_header_string(file);
        string_map.insert(Vec::new(), header_bytes);

        // 2. Translation entries
        for entry in &file.entries {
            // Standard msgfmt behavior: skip fuzzy entries
            if entry.status == TranslationStatus::Fuzzy {
                continue;
            }

            // Check if there is any translated content
            let has_target = !entry.target.is_empty();
            let has_plurals = entry
                .plural_targets
                .as_ref()
                .map_or(false, |p| p.iter().any(|s| !s.is_empty()));

            if !has_target && !has_plurals {
                continue;
            }

            // Construct original string
            // Format for context: <msgctxt>\x04<msgid>
            // Format for plurals: <msgid>\0<msgid_plural>
            let mut orig = Vec::new();
            if let Some(ref ctx) = entry.context {
                orig.extend_from_slice(ctx.as_bytes());
                orig.push(0x04);
            }
            orig.extend_from_slice(entry.source.as_bytes());
            if let Some(ref plural_source) = entry.plural_source {
                orig.push(0x00);
                orig.extend_from_slice(plural_source.as_bytes());
            }

            // Construct translated string
            // For plurals: <msgstr[0]>\0<msgstr[1]>\0...
            let mut trans = Vec::new();
            if let Some(ref plurals) = entry.plural_targets {
                for (i, p) in plurals.iter().enumerate() {
                    if i > 0 {
                        trans.push(0x00);
                    }
                    trans.extend_from_slice(p.as_bytes());
                }
            } else {
                trans.extend_from_slice(entry.target.as_bytes());
            }

            string_map.insert(orig, trans);
        }

        let num_strings = string_map.len() as u32;

        // GNU MO Header:
        // 0: magic: 0x950412de (little-endian)
        // 4: format revision: 0
        // 8: number of strings (N)
        // 12: offset of table with original strings (O = 28)
        // 16: offset of table with translation strings (T = 28 + 8 * N)
        // 20: size of hashing table (0)
        // 24: offset of hashing table (0)
        let orig_table_offset: u32 = 28;
        let trans_table_offset: u32 = orig_table_offset + 8 * num_strings;
        let pool_start_offset: u32 = trans_table_offset + 8 * num_strings;

        let mut output = Vec::new();

        // Magic number 0x950412de
        output.extend_from_slice(&0x950412de_u32.to_le_bytes());
        // Revision 0
        output.extend_from_slice(&0_u32.to_le_bytes());
        // Number of strings
        output.extend_from_slice(&num_strings.to_le_bytes());
        // Offset of table with original strings
        output.extend_from_slice(&orig_table_offset.to_le_bytes());
        // Offset of table with translation strings
        output.extend_from_slice(&trans_table_offset.to_le_bytes());
        // Hashing table size (0)
        output.extend_from_slice(&0_u32.to_le_bytes());
        // Hashing table offset (0)
        output.extend_from_slice(&0_u32.to_le_bytes());

        // Calculate string pool and tables
        let mut orig_table = Vec::with_capacity((num_strings * 8) as usize);
        let mut trans_table = Vec::with_capacity((num_strings * 8) as usize);
        let mut string_pool = Vec::new();

        let mut current_pool_offset = pool_start_offset;

        // First pass: put original strings in string pool and fill orig_table
        let mut trans_entries = Vec::with_capacity(num_strings as usize);

        for (orig, trans) in &string_map {
            let orig_len = orig.len() as u32;
            orig_table.extend_from_slice(&orig_len.to_le_bytes());
            orig_table.extend_from_slice(&current_pool_offset.to_le_bytes());

            string_pool.extend_from_slice(orig);
            string_pool.push(0); // NUL terminator
            current_pool_offset += orig_len + 1;

            trans_entries.push(trans);
        }

        // Second pass: put translated strings in string pool and fill trans_table
        for trans in trans_entries {
            let trans_len = trans.len() as u32;
            trans_table.extend_from_slice(&trans_len.to_le_bytes());
            trans_table.extend_from_slice(&current_pool_offset.to_le_bytes());

            string_pool.extend_from_slice(trans);
            string_pool.push(0); // NUL terminator
            current_pool_offset += trans_len + 1;
        }

        output.extend_from_slice(&orig_table);
        output.extend_from_slice(&trans_table);
        output.extend_from_slice(&string_pool);

        output
    }

    /// Formats the header metadata string matching GNU gettext PO standards.
    fn build_header_string(file: &TranslationFile) -> Vec<u8> {
        let mut header = String::new();
        header.push_str("Project-Id-Version: TranslatorAPP\n");
        if let Some(ref target) = file.target_lang {
            header.push_str(&format!("Language: {}\n", target));
        }
        header.push_str("MIME-Version: 1.0\n");
        header.push_str("Content-Type: text/plain; charset=UTF-8\n");
        header.push_str("Content-Transfer-Encoding: 8bit\n");

        for (k, v) in &file.metadata {
            if k != "Language"
                && k != "Content-Type"
                && k != "MIME-Version"
                && k != "Content-Transfer-Encoding"
                && k != "Project-Id-Version"
            {
                header.push_str(&format!("{}:{}\n", k, v));
            }
        }
        header.into_bytes()
    }

    /// Decompiles binary GNU gettext .mo bytes into a TranslationFile (.mo -> .po).
    /// Supports both little-endian (0x950412de) and big-endian (0xde120495) MO files.
    pub fn decompile(bytes: &[u8], path: &str) -> Result<TranslationFile, String> {
        if bytes.len() < 28 {
            return Err("Invalid .mo file: smaller than 28-byte header".to_string());
        }

        let magic_le = u32::from_le_bytes(bytes[0..4].try_into().unwrap());
        let is_le = match magic_le {
            0x950412de => true,
            0xde120495 => false,
            _ => return Err("Invalid .mo file: unrecognized magic number".to_string()),
        };

        let read_u32 = |offset: usize| -> Result<u32, String> {
            let slice = bytes
                .get(offset..offset + 4)
                .ok_or_else(|| "Corrupted .mo file: unexpected EOF reading table".to_string())?;
            let arr: [u8; 4] = slice.try_into().unwrap();
            Ok(if is_le {
                u32::from_le_bytes(arr)
            } else {
                u32::from_be_bytes(arr)
            })
        };

        let num_strings = read_u32(8)? as usize;
        let orig_table_offset = read_u32(12)? as usize;
        let trans_table_offset = read_u32(16)? as usize;

        let mut file = TranslationFile::new(path.to_string(), crate::models::FileFormat::Po);

        for i in 0..num_strings {
            let o_entry = orig_table_offset + i * 8;
            let t_entry = trans_table_offset + i * 8;

            let orig_len = read_u32(o_entry)? as usize;
            let orig_off = read_u32(o_entry + 4)? as usize;
            let trans_len = read_u32(t_entry)? as usize;
            let trans_off = read_u32(t_entry + 4)? as usize;

            let orig_bytes = bytes
                .get(orig_off..orig_off + orig_len)
                .ok_or_else(|| "Corrupted .mo file: original string out of bounds".to_string())?;
            let trans_bytes = bytes
                .get(trans_off..trans_off + trans_len)
                .ok_or_else(|| "Corrupted .mo file: translated string out of bounds".to_string())?;

            // Header entry (msgid == "")
            if orig_bytes.is_empty() {
                let header_text = String::from_utf8_lossy(trans_bytes).replace("\\n", "\n");
                for line in header_text.lines() {
                    if let Some((k, v)) = line.split_once(':') {
                        let key = k.trim().to_string();
                        let val = v.trim();
                        if key.eq_ignore_ascii_case("Language") && !val.is_empty() {
                            file.target_lang = Some(val.to_string());
                        }
                        file.metadata.insert(key, format!(" {}", val));
                    }
                }
                continue;
            }

            let orig_str = String::from_utf8_lossy(orig_bytes).to_string();
            let (context, rest) = if let Some((ctx, rem)) = orig_str.split_once('\x04') {
                (Some(ctx.to_string()), rem.to_string())
            } else {
                (None, orig_str)
            };

            let (source, plural_source) = if let Some((sing, plur)) = rest.split_once('\0') {
                (sing.to_string(), Some(plur.to_string()))
            } else {
                (rest, None)
            };

            let key = if let Some(ref ctx) = context {
                format!("{}::{}", ctx, source)
            } else {
                source.clone()
            };

            let mut entry = crate::models::TranslationEntry::new(key, source);
            entry.context = context;
            entry.plural_source = plural_source.clone();

            let trans_str = String::from_utf8_lossy(trans_bytes).to_string();
            if plural_source.is_some() {
                let forms: Vec<String> = trans_str.split('\0').map(|s| s.to_string()).collect();
                entry.target = forms.first().cloned().unwrap_or_default();
                let any_filled = forms.iter().any(|s| !s.is_empty());
                entry.plural_targets = Some(forms);
                entry.status = if any_filled {
                    TranslationStatus::Translated
                } else {
                    TranslationStatus::Untranslated
                };
            } else {
                entry.target = trans_str;
                entry.status = if entry.target.is_empty() {
                    TranslationStatus::Untranslated
                } else {
                    TranslationStatus::Translated
                };
            }

            file.entries.push(entry);
        }

        Ok(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{FileFormat, TranslationEntry};

    #[test]
    fn test_decompile_mo_roundtrip() {
        let mut file = TranslationFile::new("messages.po".to_string(), FileFormat::Po);
        file.target_lang = Some("hu".to_string());

        let mut entry1 = TranslationEntry::new("menu::Open".to_string(), "Open".to_string());
        entry1.context = Some("menu".to_string());
        entry1.target = "Megnyitás".to_string();
        entry1.status = TranslationStatus::Translated;
        file.entries.push(entry1);

        let mut entry2 = TranslationEntry::new("%d file".to_string(), "%d file".to_string());
        entry2.plural_source = Some("%d files".to_string());
        entry2.plural_targets = Some(vec!["%d fájl".to_string(), "%d fájlok".to_string()]);
        entry2.target = "%d fájl".to_string();
        entry2.status = TranslationStatus::Translated;
        file.entries.push(entry2);

        let mo_bytes = MoCompiler::compile(&file);
        let decompiled = MoCompiler::decompile(&mo_bytes, "messages.mo").expect("decompile MO");

        assert_eq!(decompiled.target_lang.as_deref(), Some("hu"));
        assert_eq!(decompiled.entries.len(), 2);

        let open_entry = decompiled.entries.iter().find(|e| e.source == "Open").unwrap();
        assert_eq!(open_entry.context.as_deref(), Some("menu"));
        assert_eq!(open_entry.target, "Megnyitás");

        let plural_entry = decompiled.entries.iter().find(|e| e.source == "%d file").unwrap();
        assert_eq!(plural_entry.plural_source.as_deref(), Some("%d files"));
        assert_eq!(
            plural_entry.plural_targets.as_ref().unwrap(),
            &vec!["%d fájl".to_string(), "%d fájlok".to_string()]
        );
    }

    #[test]
    fn test_compile_mo_basic() {
        let mut file = TranslationFile::new("messages.po".to_string(), FileFormat::Po);
        file.target_lang = Some("hu".to_string());

        let mut entry1 = TranslationEntry::new("Hello".to_string(), "Hello".to_string());
        entry1.target = "Helló".to_string();
        entry1.status = TranslationStatus::Translated;
        file.entries.push(entry1);

        let mut entry2 = TranslationEntry::new("World".to_string(), "World".to_string());
        entry2.target = "Világ".to_string();
        entry2.status = TranslationStatus::Translated;
        file.entries.push(entry2);

        let mo_bytes = MoCompiler::compile(&file);
        assert!(mo_bytes.len() > 28);

        // Magic number check
        let magic = u32::from_le_bytes(mo_bytes[0..4].try_into().unwrap());
        assert_eq!(magic, 0x950412de);

        // Number of strings: 1 header + 2 entries = 3
        let n = u32::from_le_bytes(mo_bytes[8..12].try_into().unwrap());
        assert_eq!(n, 3);

        // Verify with system msgunfmt if available
        let temp_dir = std::env::temp_dir();
        let mo_path = temp_dir.join("test_output.mo");
        let _ = std::fs::write(&mo_path, &mo_bytes);

        if let Ok(output) = std::process::Command::new("msgunfmt").arg(&mo_path).output() {
            if output.status.success() {
                let text = String::from_utf8_lossy(&output.stdout);
                assert!(text.contains("msgid \"Hello\""));
                assert!(text.contains("msgstr \"Helló\""));
                assert!(text.contains("msgid \"World\""));
                assert!(text.contains("msgstr \"Világ\""));
            }
        }
        let _ = std::fs::remove_file(&mo_path);
    }
}
