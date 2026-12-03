use crate::tags::STRING_MAX_LENGTH;
use std::fmt::{Display, Formatter, Result};

/// Type used as an Error for any Result returned from this crate
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Indicates that a negative id number is required, but the parameter was
    /// not negative.
    NonNegativeIdNum,

    /// Indicates a failure to parse data as OSM XML. The contained string will
    /// provide additional information.
    XmlParseError(String),

    /// Indicates an attempt to create a string from data that exceeds the limit
    /// defined by the OSM XML specification.
    TagTooLong,
}

impl std::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Error::NonNegativeIdNum => {
                write!(
                    f,
                    "Received non-negative ID value where negative value is required"
                )
            }
            Error::XmlParseError(message) => {
                write!(f, "Failed to parse OSM XML: {}", message)
            }
            Error::TagTooLong => {
                write!(
                    f,
                    "Exceeded max string length of {} characters",
                    STRING_MAX_LENGTH
                )
            }
        }
    }
}
