use crate::tags::STRING_MAX_LENGTH;
use std::fmt::{Display, Formatter, Result};

/// Type used as an Error for any Result returned from this crate
#[derive(Clone, Debug, PartialEq)]
pub enum Error {
    /// Indicates that a feature referenced by a way or relation could not be
    /// found in the data set.
    MissingFeatureError,

    /// Indicates an attempt to create a string from data that exceeds the limit
    /// defined by the OSM XML specification.
    TagTooLongError,

    /// Indicates a coordinate was given invalid values, e.g. latitude outside
    /// of the [-90, 90] degree range or NaN / Inf float values.
    LonLatBoundsError(String),

    /// Indicates a failure to parse data as OSM XML. The contained string will
    /// provide additional information.
    XmlParseError(String),

    /// Indicates a failure to convert an OSM feature into an OGC simple
    /// feature.
    OgcConvertError(String),
}

impl std::error::Error for Error {}

impl Display for Error {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Self::MissingFeatureError => {
                write!(f, "Referenced a feature that was not found in the data set")
            }
            Self::TagTooLongError => {
                write!(
                    f,
                    "Exceeded max string length of {} characters",
                    STRING_MAX_LENGTH
                )
            }
            Self::LonLatBoundsError(message) => {
                write!(f, "Failed coordinate bounds check: {}", message)
            }
            Self::XmlParseError(message) => {
                write!(f, "Failed to parse OSM XML: {}", message)
            }
            Self::OgcConvertError(message) => {
                write!(f, "Failed to convert to OGC geometry: {}", message)
            }
        }
    }
}
