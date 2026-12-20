/// Markdown translation file parser.
///
/// Extracts translatable content from Markdown files:
/// - Headings (h1-h6)
/// - Paragraphs
/// - List items
/// - Blockquotes
/// - Table cells
///
/// Preserves structure markers (code blocks, HTML, front matter) as non-translatable.

use super::{ParseError, TranslationParser};
use crate::models::{FileFormat, TranslationEntry, TranslationFile};
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

pub struct MarkdownParser;

impl MarkdownParser {
    /// Determine a meaningful key from markdown structure context.
    fn make_key(section: &str, index: usize, kind: &str) -> String {
        if section.is_empty() {
            format!("{}_{}", kind, index)
        } else {
            let slug: String = section
                .to_lowercase()
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect();
            let slug = slug.trim_matches('_').to_string();
            format!("{}.{}_{}", slug, kind, index)
        }
    }
}

impl TranslationParser for MarkdownParser {
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError> {
        let mut file = TranslationFile::new(path.to_string(), FileFormat::Markdown);

        // Store original content for reconstruction
        file.metadata
            .insert("_original".to_string(), content.to_string());

        let options = Options::all();
        let parser = Parser::new_ext(content, options);

        let mut entries = Vec::new();
        let mut current_text = String::new();
        let mut current_section = String::new();
        let mut entry_index: usize = 0;
        let mut heading_level = 0u8;
        let mut in_code_block = false;
        let mut in_blockquote = false;

        for event in parser {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    // Flush any pending text
                    if !current_text.trim().is_empty() {
                        let key =
                            Self::make_key(&current_section, entry_index, "p");
                        let mut entry =
                            TranslationEntry::new(key, current_text.trim().to_string());
                        entry.context = Some("paragraph".to_string());
                        entries.push(entry);
                        entry_index += 1;
                    }
                    current_text.clear();
                    heading_level = level as u8;
                }
                Event::End(TagEnd::Heading(_)) => {
                    if !current_text.trim().is_empty() {
                        let key = Self::make_key(
                            &current_section,
                            entry_index,
                            &format!("h{}", heading_level),
                        );
                        let mut entry =
                            TranslationEntry::new(key, current_text.trim().to_string());
                        entry.context =
                            Some(format!("heading level {}", heading_level));
                        current_section = current_text.trim().to_string();
                        entries.push(entry);
                        entry_index += 1;
                    }
                    current_text.clear();
                }
                Event::Start(Tag::Paragraph) => {
                    current_text.clear();
                }
                Event::End(TagEnd::Paragraph) => {
                    if !current_text.trim().is_empty() && !in_code_block {
                        let kind = if in_blockquote {
                            "blockquote"
                        } else {
                            "p"
                        };
                        let key =
                            Self::make_key(&current_section, entry_index, kind);
                        let mut entry =
                            TranslationEntry::new(key, current_text.trim().to_string());
                        entry.context = Some(kind.to_string());
                        entries.push(entry);
                        entry_index += 1;
                    }
                    current_text.clear();
                }
                Event::Start(Tag::Item) => {
                    current_text.clear();
                }
                Event::End(TagEnd::Item) => {
                    if !current_text.trim().is_empty() {
                        let key =
                            Self::make_key(&current_section, entry_index, "li");
                        let mut entry =
                            TranslationEntry::new(key, current_text.trim().to_string());
                        entry.context = Some("list item".to_string());
                        entries.push(entry);
                        entry_index += 1;
                    }
                    current_text.clear();
                }
                Event::Start(Tag::BlockQuote(_)) => {
                    in_blockquote = true;
                }
                Event::End(TagEnd::BlockQuote(_)) => {
                    in_blockquote = false;
                }
                Event::Start(Tag::CodeBlock(_)) => {
                    in_code_block = true;
                }
                Event::End(TagEnd::CodeBlock) => {
                    in_code_block = false;
                }
                Event::Text(text) => {
                    if !in_code_block {
                        current_text.push_str(&text);
                    }
                }
                Event::SoftBreak => {
                    if !in_code_block {
                        current_text.push(' ');
                    }
                }
                Event::HardBreak => {
                    if !in_code_block {
                        current_text.push('\n');
                    }
                }
                Event::Code(code) => {
                    // Inline code — include as-is in text
                    current_text.push('`');
                    current_text.push_str(&code);
                    current_text.push('`');
                }
                _ => {}
            }
        }

        // Flush remaining text
        if !current_text.trim().is_empty() {
            let key = Self::make_key(&current_section, entry_index, "p");
            let entry = TranslationEntry::new(key, current_text.trim().to_string());
            entries.push(entry);
        }

        file.entries = entries;
        Ok(file)
    }

    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError> {
        // If we have the original content, try to do a source-replacement approach
        if let Some(original) = file.metadata.get("_original") {
            let mut result = original.clone();
            for entry in &file.entries {
                if !entry.target.is_empty() && entry.target != entry.source {
                    result = result.replace(&entry.source, &entry.target);
                }
            }
            return Ok(result);
        }

        // Fallback: reconstruct from entries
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
                    output.push_str(&"#".repeat(level));
                    output.push(' ');
                    output.push_str(text);
                    output.push_str("\n\n");
                }
                Some("list item") => {
                    output.push_str("- ");
                    output.push_str(text);
                    output.push('\n');
                }
                Some("blockquote") => {
                    output.push_str("> ");
                    output.push_str(text);
                    output.push_str("\n\n");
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
