use std::fmt::{Display, Formatter, Result};

/// Type used as an Error for any Result returned from this crate
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    XmlParseError(String),
    NonNegativeIdNum,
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
                write!(f, "Failed to parse OSM XML: {}", message,)
            }
        }
    }
}
