use crate::error::Error::{self, NonNegativeIdNum};

use std::collections::HashMap;
use std::vec::Vec;

/// The numeric type used for a coordinate's longitude and latitude
pub type CoordNum = i32;

/// A geographic coordinate comprised of longitude and latitude values
#[derive(Clone, Copy, Debug)]
pub struct LonLat {
    pub longitude: CoordNum,
    pub latitude: CoordNum,
}

impl LonLat {
    /// Create a LonLat from a pair of i32 representing longitude and latitude
    pub fn from_ints(longitude: i32, latitude: i32) -> Self {
        LonLat {
            longitude,
            latitude,
        }
    }

    /// Create a LonLat from a pair of f64 representing longitude and latitude
    pub fn from_floats(longitude: f64, latitude: f64) -> Self {
        LonLat {
            longitude: (longitude * 1e7) as CoordNum,
            latitude: (latitude * 1e7) as CoordNum,
        }
    }
}

// FIXME make TagString w max 255 chars
/// A set of OSM tags; key-value pairs; each key on a feature is a unique
/// string with a corresponding value string (which semantically may contain
/// multiple values, usually separated by semicolons)
pub type TagMap = HashMap<String, String>;

///
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FeatureType {
    /// Indicates the paired id number refers to a [Node] object
    Node,

    /// Indicates the paired id number refers to a [Way] object
    Way,

    /// Indicates the paired id number refers to a [Relation] object
    Relation,
}

/// A unique identifier for an OSM feature
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FeatureId {
    /// Feature type; node, way, or relation
    pub ftype: FeatureType,

    /// A numeric identifier; the value is unique among features of the same type
    pub val: i64,
}

///
#[derive(Clone, Debug)]
pub struct Metadata {
    ///
    pub id_num: i64,

    ///
    pub version: u32,

    ///
    pub changeset: Option<u64>,

    /// The id of the user who last modified the feature
    pub user_id: Option<u64>,

    /// The name of the user who last modified the feature
    pub user_name: Option<String>,

    /// The time at which the feature was last updated in the database
    pub timestamp: Option<String>,

    /// A feature that has been "deleted" on the server will have visible=false, else true
    pub visible: bool,
}

// Common

///
pub trait Identify {
    /// Get a FeatureId that uniquely identifies a feature
    fn get_id(&self) -> FeatureId;
}

// Node //////////////////////////////////////////

///
#[derive(Clone, Debug)]
pub struct Node {
    ///
    pub metadata: Metadata,

    ///
    pub tags: TagMap,

    ///
    pub location: LonLat,
}

impl Node {
    /// Create a node using data from the database, e.g. when parsing API response
    pub fn from(metadata: Metadata, tags: TagMap, location: LonLat) -> Self {
        Self {
            metadata: metadata,
            tags,
            location,
        }
    }

    ///
    pub fn new_from_coord(id_num: i64, location: LonLat) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }

        Ok(Self {
            metadata: Metadata {
                id_num,
                version: 0,
                changeset: None,
                user_id: None,
                user_name: None,
                timestamp: None,
                visible: true,
            },
            tags: TagMap::new(),
            location,
        })
    }

    ///
    pub fn add_tag(&mut self, key: String, val: String) {
        self.tags.insert(key, val);
    }
}

impl Identify for Node {
    fn get_id(&self) -> FeatureId {
        FeatureId {
            ftype: FeatureType::Node,
            val: self.metadata.id_num,
        }
    }
}

// Way ///////////////////////////////////////////

///
#[derive(Clone, Debug)]
pub struct Way {
    ///
    pub metadata: Metadata,

    ///
    pub tags: TagMap,

    // FIXME max length 2000
    ///
    pub nodes: Vec<i64>,
}

impl Way {
    ///
    pub fn from(metadata: Metadata, tags: TagMap, nodes: Vec<i64>) -> Self {
        Self {
            metadata: metadata,
            tags,
            nodes,
        }
    }

    ///
    pub fn new_from_node_ids(id_num: i64, nodes: Vec<i64>) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }

        Ok(Self {
            metadata: Metadata {
                id_num,
                version: 0,
                changeset: None,
                user_id: None,
                user_name: None,
                timestamp: None,
                visible: true,
            },
            tags: TagMap::new(),
            nodes,
        })
    }

    ///
    pub fn add_tag(&mut self, key: String, val: String) {
        self.tags.insert(key, val);
    }
}

impl Identify for Way {
    fn get_id(&self) -> FeatureId {
        FeatureId {
            ftype: FeatureType::Way,
            val: self.metadata.id_num,
        }
    }
}

pub fn nodes_to_refs(nodes: &[Node]) -> Vec<i64> {
    nodes.iter().map(|n| n.get_id().val).collect()
}

// Relation //////////////////////////////////////

///
#[derive(Clone, Debug)]
pub struct Relation {
    ///
    pub metadata: Metadata,

    ///
    pub tags: TagMap,

    // FIXME max 32000? get max from API?
    ///
    pub members: Vec<(String, FeatureId)>,
}

impl Relation {
    /// Create a relation from
    pub fn from(metadata: Metadata, tags: TagMap, members: Vec<(String, FeatureId)>) -> Self {
        Self {
            metadata: metadata,
            tags,
            members,
        }
    }

    ///
    pub fn new_from_feature_ids(id_num: i64, feature_refs: &[FeatureId]) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }

        Ok(Self {
            metadata: Metadata {
                id_num,
                version: 0,
                changeset: None,
                user_id: None,
                user_name: None,
                timestamp: None,
                visible: true,
            },
            tags: TagMap::new(),
            members: feature_refs
                .iter()
                .map(|&feat_ref| (String::new(), feat_ref))
                .collect(),
        })
    }

    ///
    pub fn add_tag(&mut self, key: String, val: String) {
        self.tags.insert(key, val);
    }
}

impl Identify for Relation {
    fn get_id(&self) -> FeatureId {
        FeatureId {
            ftype: FeatureType::Relation,
            val: self.metadata.id_num,
        }
    }
}

///
pub fn features_to_ids<T: Identify>(features: &[T]) -> Vec<FeatureId> {
    features.iter().map(Identify::get_id).collect()
}

// DataSet ///////////////////////////////////////

// TODO R* tree? Will it work with ways/rels that don't contain geometry?
/// A set of features of any type; each type is stored in a map indexed by the
/// feature id
#[derive(Default)]
pub struct DataSet {
    /// A map of node features indexed by node id
    pub nodes: HashMap<i64, Node>,

    /// A map of way features indexed by way id
    pub ways: HashMap<i64, Way>,

    /// A map of relation features indexed by relation id
    pub rels: HashMap<i64, Relation>,
    // TODO get nodes from way(s)
    // TODO get members from rel(s)
}

// Tests /////////////////////////////////////////

#[cfg(test)]
mod tests {
    use super::*;

    fn tags_from_pairs(list: &[(&str, &str)]) -> TagMap {
        let mut tags = TagMap::with_capacity(list.len());
        for (key, val) in list {
            tags.insert(String::from(*key), String::from(*val));
        }
        tags
    }

    #[test]
    fn new_positive_id() {
        let n = Node::new_from_coord(1, LonLat::from_ints(0, 0));
        assert!(n.is_err());
    }

    #[test]
    fn create() {
        let nodes = vec![
            Node::new_from_coord(-1, LonLat::from_ints(-122_6700000, 45_5200000)).unwrap(),
            Node::new_from_coord(-2, LonLat::from_floats(-122.67, 45.53)).unwrap(),
            Node::new_from_coord(-3, LonLat::from_floats(-122.67, 45.55)).unwrap(),
        ];
        let way = Way::new_from_node_ids(-1, nodes_to_refs(&nodes)).unwrap();
        assert_eq!(way.nodes.len(), 3);

        let mut ids = nodes.iter().map(|n| n.get_id()).collect::<Vec<FeatureId>>();
        ids.push(way.get_id());
        let rel = Relation::new_from_feature_ids(-1, &ids).unwrap();
        assert_eq!(rel.members.len(), nodes.len() + 1);
    }

    #[test]
    fn existing_node() {
        // https://www.openstreetmap.org/api/0.6/node/27565105
        let nairobi = Node::from(
            Metadata {
                id_num: 27565105,
                version: 48,
                timestamp: Some("2026-10-14T09:46:23Z".into()),
                changeset: Some(190496250),
                user_id: Some(24636355),
                user_name: Some("L Leung".into()),
                visible: true,
            },
            tags_from_pairs(&[
                // some subset of real tags
                ("capital", "yes"),
                ("name", "Nairobi"),
                ("place", "city"),
                ("wikidata", "Q3870"),
                ("wikipedia", "en:Nairobi"),
            ]),
            LonLat::from_ints(-1_2890006, 36_8172812),
        );
        assert_eq!(nairobi.metadata.id_num, 27565105);
        assert_eq!(nairobi.tags["name"], String::from("Nairobi"));
        assert_eq!(nairobi.tags["place"], String::from("city"));
        assert_eq!(nairobi.tags["wikidata"], String::from("Q3870"));
    }
}
