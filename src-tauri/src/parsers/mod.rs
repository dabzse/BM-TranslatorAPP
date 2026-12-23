/// Parser module — handles reading and writing all supported translation file formats.
///
/// Each parser implements the `TranslationParser` trait, providing a unified interface
/// for loading, saving, and round-tripping translation files.

pub mod asciidoc_parser;
pub mod ini_parser;
pub mod json_parser;
pub mod markdown_parser;
pub mod mo_compiler;
pub mod po_parser;
pub mod properties_parser;
pub mod rc_parser;
pub mod resx_parser;
pub mod rst_parser;
pub mod ts_parser;
pub mod xml_parser;

use crate::models::{FileFormat, TranslationFile};

/// Errors that can occur during parsing or serialization.
#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Parse error: {0}")]
    Parse(String),
    #[error("Unsupported format: {0}")]
    UnsupportedFormat(String),
    #[error("Serialization error: {0}")]
    Serialize(String),
}

/// Unified trait for all translation file parsers.
pub trait TranslationParser {
    /// Parse file content into a TranslationFile.
    fn parse(&self, content: &str, path: &str) -> Result<TranslationFile, ParseError>;

    /// Serialize a TranslationFile back to string content.
    fn serialize(&self, file: &TranslationFile) -> Result<String, ParseError>;
}

/// Get the appropriate parser for a file format.
pub fn get_parser(format: &FileFormat) -> Box<dyn TranslationParser> {
    match format {
        FileFormat::Json => Box::new(json_parser::JsonParser),
        FileFormat::Po => Box::new(po_parser::PoParser),
        FileFormat::Markdown => Box::new(markdown_parser::MarkdownParser),
        FileFormat::Rst => Box::new(rst_parser::RstParser),
        FileFormat::Asciidoc => Box::new(asciidoc_parser::AsciidocParser),
        FileFormat::Ini => Box::new(ini_parser::IniParser),
        FileFormat::Rc => Box::new(rc_parser::RcParser),
        FileFormat::Resx => Box::new(resx_parser::ResxParser),
        FileFormat::Properties => Box::new(properties_parser::PropertiesParser),
        FileFormat::Ts => Box::new(ts_parser::TsParser),
        FileFormat::Xml => Box::new(xml_parser::XmlParser),
    }
}
