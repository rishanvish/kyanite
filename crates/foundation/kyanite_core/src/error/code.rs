//! The stable `KYnnnn` error code.

use std::fmt;
use std::str::FromStr;

use super::ErrorDomain;

/// Base URL of the error reference page. Each code has an anchor, e.g. `#ky2001`.
pub const ERROR_DOCS_URL: &str = "https://github.com/rishanvish/kyanite/blob/dev/docs/errors.md";

/// A stable error identifier, displayed as `KY` followed by four digits (for example `KY2001`).
///
/// Codes never change meaning once released, so tools and AI agents can rely on them.
///
/// ```
/// use kyanite_core::ErrorCode;
///
/// let code = ErrorCode::new(2001);
/// assert_eq!(code.to_string(), "KY2001");
/// assert_eq!("KY2001".parse::<ErrorCode>(), Ok(code));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ErrorCode(u16);

impl ErrorCode {
    /// Creates a code from its number (`2001` for `KY2001`). Numbers must be below 10000.
    ///
    /// ```
    /// assert_eq!(kyanite_core::ErrorCode::new(42).to_string(), "KY0042");
    /// ```
    pub const fn new(number: u16) -> Self {
        assert!(number < 10_000, "error code numbers have four digits");
        Self(number)
    }

    /// Returns the numeric part of the code.
    ///
    /// ```
    /// assert_eq!(kyanite_core::ErrorCode::new(2001).number(), 2001);
    /// ```
    pub const fn number(self) -> u16 {
        self.0
    }

    /// Returns the engine domain this code belongs to (derived from its thousands digit).
    ///
    /// ```
    /// use kyanite_core::{ErrorCode, ErrorDomain};
    /// assert_eq!(ErrorCode::new(2001).domain(), ErrorDomain::Assets);
    /// ```
    pub const fn domain(self) -> ErrorDomain {
        ErrorDomain::from_thousands(self.0 / 1000)
    }

    /// Returns the URL of the documentation entry for this code.
    ///
    /// ```
    /// let url = kyanite_core::ErrorCode::new(2001).docs_url();
    /// assert!(url.ends_with("#ky2001"));
    /// ```
    pub fn docs_url(self) -> String {
        format!("{}#ky{:04}", ERROR_DOCS_URL, self.0)
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "KY{:04}", self.0)
    }
}

/// Error returned when a string is not a valid `KYnnnn` code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseErrorCodeError {
    /// The rejected input.
    pub input: String,
}

impl fmt::Display for ParseErrorCodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "`{}` is not an error code; expected `KY` followed by four digits, e.g. `KY2001`",
            self.input
        )
    }
}

impl std::error::Error for ParseErrorCodeError {}

impl FromStr for ErrorCode {
    type Err = ParseErrorCodeError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let reject = || ParseErrorCodeError { input: input.to_owned() };
        let digits = input.strip_prefix("KY").or_else(|| input.strip_prefix("ky")).ok_or_else(reject)?;
        if digits.len() != 4 || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(reject());
        }
        let number = digits.parse::<u16>().map_err(|_| reject())?;
        Ok(Self(number))
    }
}

impl serde::Serialize for ErrorCode {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}
