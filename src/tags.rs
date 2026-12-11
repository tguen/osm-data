use crate::error::Error::TagTooLongError;

use std::collections::HashMap;
use std::collections::hash_map;
use std::fmt;
use std::hash::Hash;
use std::ops;
use std::str;
use std::str::FromStr;

/// A string with a maximum length of [STRING_MAX_LENGTH] characters. Used
/// for tag keys and values, and relation member roles.
#[derive(Clone, Debug, Default, Hash, PartialEq, Eq)]
pub struct OsmString(String);

impl OsmString {
    /// The maximum number of characters (UTF-8 code points) that a string may
    /// contain, as defined by the OpenStreetMap API.
    pub const MAX_LENGTH: usize = 255;

    /// Creates an empty OsmString object.
    pub fn new() -> Self {
        Self(String::new())
    }

    /// Creates an OsmString object containing the string passed as argument.
    /// Panics if str contains more than [STRING_MAX_LENGTH] chars
    pub fn assert_from(str: &str) -> Self {
        Self::try_from(str).unwrap()
    }
}

impl str::FromStr for OsmString {
    type Err = crate::error::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::try_from(s.to_string())
    }
}

impl TryFrom<String> for OsmString {
    type Error = crate::error::Error;

    fn try_from(str: String) -> Result<Self, Self::Error> {
        if str.chars().count() > OsmString::MAX_LENGTH {
            return Err(TagTooLongError);
        }
        Ok(OsmString(str))
    }
}

impl TryFrom<&str> for OsmString {
    type Error = crate::error::Error;

    fn try_from(str: &str) -> Result<Self, Self::Error> {
        Self::try_from(str.to_string())
    }
}

impl From<OsmString> for String {
    fn from(value: OsmString) -> Self {
        value.0
    }
}

impl<'a> From<&'a OsmString> for &'a String {
    fn from(value: &'a OsmString) -> Self {
        &value.0
    }
}

impl<'a> From<&'a OsmString> for &'a str {
    fn from(value: &'a OsmString) -> Self {
        &value.0
    }
}

impl fmt::Display for OsmString {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

//

/// A set of OSM tags, i.e. key-value pairs. Each key on a feature is a unique
/// string with a corresponding value string (which semantically may contain
/// multiple values, usually separated by semicolons).
#[derive(Clone, Debug, Default)]
pub struct TagMap(HashMap<OsmString, OsmString>);

impl TagMap {
    /// Creates an empty tag set.
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    /// Creates an empty tag set that can hold the specified number of key-value pairs.
    pub fn with_capacity(capacity: usize) -> Self {
        Self(HashMap::with_capacity(capacity))
    }

    /// Returns the number of key-value pairs in the tag set.
    pub fn len(&self) -> usize {
        self.0.len()
    }

    /// Indicates whether any key-value pairs exist in the tag set.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Indicates whether a key exists in the tag set with any value.
    pub fn has_key(&self, key: &OsmString) -> bool {
        self.0.contains_key(key)
    }

    /// Indicates whether a key exists in the tag set with the specified value.
    pub fn has_tag(&self, key: &OsmString, value: &OsmString) -> bool {
        let Some(v) = self.0.get(key) else {
            return false;
        };
        v == value
    }

    /// Returns the value associated with the specified key.
    pub fn get_value(&self, key: &OsmString) -> Option<&OsmString> {
        self.0.get(key)
    }

    /// Adds a key and value to the tag set.
    pub fn insert(&mut self, key: OsmString, value: OsmString) -> Option<OsmString> {
        self.0.insert(key, value)
    }

    /// Removes a key and its associated value from the tag set.
    pub fn remove(&mut self, key: &OsmString) -> Option<OsmString> {
        self.0.remove(key)
    }
}

impl ops::Index<&OsmString> for TagMap {
    type Output = OsmString;

    fn index(&self, index: &OsmString) -> &Self::Output {
        &self.0[index]
    }
}

impl ops::Index<&String> for TagMap {
    type Output = OsmString;

    fn index(&self, index: &String) -> &Self::Output {
        &self.0[&OsmString::from_str(index).unwrap()]
    }
}

impl ops::Index<&str> for TagMap {
    type Output = OsmString;

    fn index(&self, index: &str) -> &Self::Output {
        &self.0[&OsmString::from_str(index).unwrap()]
    }
}

impl ops::IndexMut<&OsmString> for TagMap {
    fn index_mut(&mut self, index: &OsmString) -> &mut Self::Output {
        self.0.get_mut(index).unwrap()
    }
}

impl ops::IndexMut<&String> for TagMap {
    fn index_mut(&mut self, index: &String) -> &mut Self::Output {
        self.0
            .get_mut(&OsmString::from_str(index).unwrap())
            .unwrap()
    }
}

impl ops::IndexMut<&str> for TagMap {
    fn index_mut(&mut self, index: &str) -> &mut Self::Output {
        self.0
            .get_mut(&OsmString::from_str(index).unwrap())
            .unwrap()
    }
}

impl IntoIterator for TagMap {
    type Item = (OsmString, OsmString);
    type IntoIter = hash_map::IntoIter<OsmString, OsmString>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a TagMap {
    type Item = (&'a OsmString, &'a OsmString);
    type IntoIter = hash_map::Iter<'a, OsmString, OsmString>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

//

/// Indicates that the object contains a TagMap.
pub trait Tagged {
    /// Returns a reference to the feature's [TagMap].
    fn tags(&self) -> &TagMap;

    /// Returns a mutable reference to the feature's [TagMap].
    fn tags_mut(&mut self) -> &mut TagMap;
}
