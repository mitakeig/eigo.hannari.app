//! Question files: parsing, validation and content-rule warnings (spec §7).
//!
//! Pure like `learning/`: no framework, no database. The caller passes the known topic names, and
//! gets back either a list of valid questions or the exact place of every problem. Nothing here
//! saves anything; `crate::actions::import` does that after the admin has seen the preview.

pub mod checks;
pub mod parse;

pub use parse::{Issue, ParsedBatch, ValidQuestion, parse_batch};

/// A content warning. Never blocks an import; the admin decides.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Warning {
    /// The question's id from the file (or `#3`, its position, when it has none).
    pub question: String,
    pub message: String,
}
