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
///
pub type TagMap = HashMap<String, String>;

///
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FeatureType {
    ///
    Node,

    ///
    Way,

    ///
    Relation,
}

///
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FeatureId {
    ///
    pub ftype: FeatureType,

    ///
    pub val: i64,
}

///
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum FeatureState {
    ///
    Unmodified,

    ///
    Modified,

    ///
    Deleted,
}

///
#[derive(Clone, Debug)]
pub struct Metadata {
    ///
    pub version: u32,

    ///
    pub changeset: Option<u64>,

    ///
    pub user_id: Option<u64>,

    ///
    pub user_name: Option<String>,

    ///
    pub timestamp: Option<String>,

    /// A feature that has been "deleted" on the server will have visible=false, else true
    pub visible: bool,
}

// Common

///
#[derive(Clone, Debug)]
pub struct FeatureProperties {
    ///
    pub id_num: i64,

    ///
    pub metadata: Option<Metadata>,

    ///
    pub state: FeatureState,

    ///
    pub tags: TagMap,
}

//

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
    pub properties: FeatureProperties,

    ///
    pub location: LonLat,
}

impl Node {
    ///
    pub fn from(id_num: i64, metadata: Metadata, tags: TagMap, location: LonLat) -> Self {
        Self {
            properties: FeatureProperties {
                id_num,
                metadata: Some(metadata),
                state: FeatureState::Unmodified,
                tags,
            },
            location,
        }
    }

    ///
    pub fn new_from_coord(id_num: i64, location: LonLat) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }

        Ok(Self {
            properties: FeatureProperties {
                id_num,
                metadata: None,
                state: FeatureState::Modified,
                tags: TagMap::new(),
            },
            location,
        })
    }

    ///
    pub fn add_tag(&mut self, key: String, val: String) {
        self.properties.tags.insert(key, val);
    }
}

impl Identify for Node {
    fn get_id(&self) -> FeatureId {
        FeatureId {
            ftype: FeatureType::Node,
            val: self.properties.id_num,
        }
    }
}

// Way ///////////////////////////////////////////

///
#[derive(Clone, Debug)]
pub struct Way {
    ///
    pub properties: FeatureProperties,

    // FIXME max length 2000
    ///
    pub nodes: Vec<i64>,
}

impl Way {
    ///
    pub fn from(id_num: i64, metadata: Metadata, tags: TagMap, nodes: Vec<i64>) -> Self {
        Self {
            properties: FeatureProperties {
                id_num,
                metadata: Some(metadata),
                state: FeatureState::Unmodified,
                tags,
            },
            nodes,
        }
    }

    ///
    pub fn new_from_node_ids(id_num: i64, nodes: Vec<i64>) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }

        Ok(Self {
            properties: FeatureProperties {
                id_num,
                metadata: None,
                state: FeatureState::Modified,
                tags: TagMap::new(),
            },
            nodes,
        })
    }

    ///
    pub fn add_tag(&mut self, key: String, val: String) {
        self.properties.tags.insert(key, val);
    }
}

impl Identify for Way {
    fn get_id(&self) -> FeatureId {
        FeatureId {
            ftype: FeatureType::Way,
            val: self.properties.id_num,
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
    pub properties: FeatureProperties,

    ///
    pub members: Vec<(String, FeatureId)>,
}

impl Relation {
    /// Create a relation from
    pub fn from(
        id_num: i64,
        metadata: Metadata,
        tags: TagMap,
        members: Vec<(String, FeatureId)>,
    ) -> Self {
        Self {
            properties: FeatureProperties {
                id_num,
                metadata: Some(metadata),
                state: FeatureState::Unmodified,
                tags,
            },
            members,
        }
    }

    ///
    pub fn new_from_feature_ids(id_num: i64, feature_refs: &[FeatureId]) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }

        Ok(Self {
            properties: FeatureProperties {
                id_num,
                metadata: None,
                state: FeatureState::Modified,
                tags: TagMap::new(),
            },
            members: feature_refs
                .iter()
                .map(|&feat_ref| (String::new(), feat_ref))
                .collect(),
        })
    }

    ///
    pub fn add_tag(&mut self, key: String, val: String) {
        self.properties.tags.insert(key, val);
    }
}

impl Identify for Relation {
    fn get_id(&self) -> FeatureId {
        FeatureId {
            ftype: FeatureType::Relation,
            val: self.properties.id_num,
        }
    }
}

///
pub fn features_to_ids<T: Identify>(features: &[T]) -> Vec<FeatureId> {
    features.iter().map(Identify::get_id).collect()
}

// DataSet ///////////////////////////////////////

///
#[derive(Default)]
pub struct DataSet {
    ///
    pub nodes: HashMap<i64, Node>,

    ///
    pub ways: HashMap<i64, Way>,

    ///
    pub rels: HashMap<i64, Relation>,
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
        // https://overpass-turbo.eu/?q=bm9kZSgyNzU2NTEwNSk7CiguXzs-O8SNCm91dCBtZXRhOw
        let nairobi = Node::from(
            27565105,
            Metadata {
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
        assert_eq!(nairobi.properties.id_num, 27565105);
        assert_eq!(nairobi.properties.state, FeatureState::Unmodified);
        assert_eq!(nairobi.properties.tags["name"], String::from("Nairobi"));
        assert_eq!(nairobi.properties.tags["place"], String::from("city"));
        assert_eq!(nairobi.properties.tags["wikidata"], String::from("Q3870"));
    }
}
