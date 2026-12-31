use std::ffi::CStr;
use std::fmt;
use std::os::raw::c_char;

use thiserror::Error;

use crate::bindings::PgQueryError;

/// Error structure representing the basic error scenarios for `pg_query`.
#[derive(Debug, Error, Eq, PartialEq)]
pub enum Error {
    #[error("Invalid statement format: {0}")]
    Conversion(#[from] std::ffi::NulError),
    #[error("Error decoding result: {0}")]
    Decode(#[from] prost::DecodeError),
    #[error("Invalid statement: {0}")]
    Parse(ParseError),
    #[error("Error parsing JSON: {0}")]
    InvalidJson(String),
    #[error("Invalid pointer")]
    InvalidPointer,
    #[error("Error scanning: {0}")]
    Scan(ParseError),
    #[error("Error determining utility statements: {0}")]
    IsUtility(ParseError),
    #[error("Error splitting: {0}")]
    Split(ParseError),
}

/// Details of an error reported by libpg_query.
///
/// # Example
///
/// ```rust
/// let error = pg_query::parse("SELECT 1 FROM WHERE", 0).err().unwrap();
/// let pg_query::Error::Parse(error) = error else { panic!("unexpected error: {error:?}") };
/// assert_eq!(error.message, "syntax error at or near \"WHERE\"");
/// assert_eq!(error.cursorpos, Some(15));
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParseError {
    /// The error message.
    pub message: String,
    /// The Postgres function that raised the error, e.g. `scanner_yyerror`.
    pub funcname: Option<String>,
    /// The Postgres source file that raised the error, e.g. `scan.l`.
    pub filename: Option<String>,
    /// The line in `filename` that raised the error. This is not a line of the query.
    pub lineno: i32,
    /// The position of the error in the query, if known. It starts at 1 and counts characters, not bytes.
    pub cursorpos: Option<usize>,
    /// Additional context, if any.
    pub context: Option<String>,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

impl ParseError {
    /// # Safety
    ///
    /// `error` must point to a valid `PgQueryError`.
    pub(crate) unsafe fn from_raw(error: *const PgQueryError) -> Self {
        let error = &*error;
        Self {
            message: optional_string(error.message).unwrap_or_default(),
            funcname: optional_string(error.funcname),
            filename: optional_string(error.filename),
            lineno: error.lineno,
            cursorpos: usize::try_from(error.cursorpos).ok().filter(|&position| position > 0),
            context: optional_string(error.context),
        }
    }
}

unsafe fn optional_string(value: *const c_char) -> Option<String> {
    (!value.is_null()).then(|| CStr::from_ptr(value).to_string_lossy().into_owned())
}

/// Convenient Result alias for returning `pg_query::Error`.
pub type Result<T> = core::result::Result<T, Error>;
