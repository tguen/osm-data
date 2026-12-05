use crate::error::Error::{self, NonNegativeIdNum};
use crate::i32_geometry::I32LonLat;
use crate::tags::*;
use std::collections::HashMap;
use std::vec::Vec;

/// A unique identifier for an OSM feature. The values correspond to the three
/// OSM types, each containing an i64. These can be used to look up a feature
/// object in a [DataSet].
#[derive(Clone, Copy, Debug)]
pub enum FeatureId {
    Node(i64),
    Way(i64),
    Relation(i64),
}

/// Attributes shared by all OSM features. The id and version numbers are
/// required, and visible is assumed to be true unless specified otherwise.
#[derive(Clone, Debug)]
pub struct Metadata {
    /// A value that uniquely identifies a feature among features of the same
    /// type.
    ///
    /// This property is required for OSM XML data, and will be negative for
    /// newly created features.
    pub id_num: i64,

    /// This value is incremented each time the feature is uploaded to the
    /// database.
    ///
    /// This property is required for OSM XML data, and will be zero for
    /// newly created features.
    pub version: u32,

    /// The id number of the last changeset that touched the feature.
    ///
    /// This property may be missing from OSM XML data, and will be None for
    /// newly created features.
    pub changeset: Option<u64>,

    /// The id of the user who last modified the feature.
    ///
    /// This property may be missing from OSM XML data, and will be None for
    /// newly created features.
    pub user_id: Option<u64>,

    /// The name of the user who last modified the feature.
    ///
    /// This property may be missing from OSM XML data, and will be None for
    /// newly created features.
    pub user_name: Option<String>,

    /// The time at which the feature was last updated in the database.
    ///
    /// This property may be missing from OSM XML data, and will be None for
    /// newly created features.
    pub timestamp: Option<String>,

    /// A feature that has been "deleted" on the server will have visible=false,
    /// else true.
    ///
    /// This property may be missing from OSM XML data, and is assumed to be
    /// true. Also true for newly created features.
    pub visible: bool,
}

fn metadata_for_new_feature(id_num: i64) -> Metadata {
    Metadata {
        id_num,
        version: 0,
        changeset: None,
        user_id: None,
        user_name: None,
        timestamp: None,
        visible: true,
    }
}

/// Indicates that the object is an OSM feature. This means that it contains
/// metadata including a unique id, and a set of tags.
pub trait OsmFeature: Tagged {
    /// Get a [FeatureId] that uniquely identifies an OSM feature
    fn id(&self) -> FeatureId;

    /// Get an immutable reference to the feature's metadata.
    fn metadata(&self) -> &Metadata;
}

// Node //////////////////////////////////////////

/// An OSM feature with geometry consisting of a single coordinate pair.
///
/// [OSM wiki](https://wiki.openstreetmap.org/wiki/Node)
#[derive(Clone, Debug)]
pub struct Node {
    metadata: Metadata,

    tags: TagMap,

    ///
    pub location: I32LonLat,
}

impl Node {
    /// Create a node from metadata, a tag map, and a coordinate pair.
    ///
    /// This function is intended for creating features from a complete set of
    /// data, i.e. data from the database via the API.
    pub fn from(metadata: Metadata, tags: TagMap, location: I32LonLat) -> Self {
        Self {
            metadata,
            tags,
            location,
        }
    }

    /// Create a new node using a **negative** id number that is **unique among
    /// node features** and a coordinate.
    ///
    /// Returns [NonNegativeIdNum] if the value of the `id_num` parameter is >= 0.
    pub fn new(id_num: i64, location: I32LonLat) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }
        Ok(Self {
            metadata: metadata_for_new_feature(id_num),
            tags: TagMap::new(),
            location,
        })
    }
}

impl OsmFeature for Node {
    fn id(&self) -> FeatureId {
        FeatureId::Node(self.metadata.id_num)
    }

    fn metadata(&self) -> &Metadata {
        &self.metadata
    }
}

impl Tagged for Node {
    fn tags(&self) -> &TagMap {
        &self.tags
    }

    fn tags_mut(&mut self) -> &mut TagMap {
        &mut self.tags
    }
}

// Way ///////////////////////////////////////////

/// An OSM feature that connects a series of [Node]s.
///
/// [OSM wiki](https://wiki.openstreetmap.org/wiki/Way)
#[derive(Clone, Debug)]
pub struct Way {
    metadata: Metadata,

    tags: TagMap,

    // TODO max 2000
    pub nodes: Vec<i64>,
}

impl Way {
    /// Create a way from metadata, a tag map, and a list of node ids.
    ///
    /// This function is intended for creating features from a complete set of
    /// data, i.e. data from the database via the API.
    pub fn from(metadata: Metadata, tags: TagMap, nodes: Vec<i64>) -> Self {
        Self {
            metadata,
            tags,
            nodes,
        }
    }

    /// Create a new way using a **negative** id number that is **unique among
    /// way features** and a list of node ids.
    ///
    /// Returns [NonNegativeIdNum] if the value of the `id_num` parameter is >= 0.
    pub fn new(id_num: i64, nodes: Vec<i64>) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }
        Ok(Self {
            metadata: metadata_for_new_feature(id_num),
            tags: TagMap::new(),
            nodes,
        })
    }
}

impl OsmFeature for Way {
    fn id(&self) -> FeatureId {
        FeatureId::Way(self.metadata.id_num)
    }

    fn metadata(&self) -> &Metadata {
        &self.metadata
    }
}

impl Tagged for Way {
    fn tags(&self) -> &TagMap {
        &self.tags
    }

    fn tags_mut(&mut self) -> &mut TagMap {
        &mut self.tags
    }
}

// Relation //////////////////////////////////////

/// An OSM feature containing a list of other features, each paired with a
/// `role` string. It should have a tag with `type` key.
///
/// [OSM wiki](https://wiki.openstreetmap.org/wiki/Relation)
#[derive(Clone, Debug)]
pub struct Relation {
    metadata: Metadata,

    tags: TagMap,

    // TODO max 32000, /api/0.6/capabilities
    // TODO don't allow self-reference
    pub members: Vec<(OsmString, FeatureId)>,
}

impl Relation {
    /// Create a relation from metadata, a tag map, and a list of FeatureIds
    /// paired with `role` strings.
    ///
    /// This function is intended for creating features from a complete set of
    /// data, i.e. data from the database via the API.
    pub fn from(metadata: Metadata, tags: TagMap, members: Vec<(OsmString, FeatureId)>) -> Self {
        Self {
            metadata,
            tags,
            members,
        }
    }

    /// Create a new relation using a **negative** id number that is **unique
    /// among relation features** and a list of FeatureIds.
    ///
    /// Returns [NonNegativeIdNum] if the value of the `id_num` parameter is >= 0.
    pub fn new(id_num: i64, feature_refs: &[FeatureId]) -> Result<Self, Error> {
        if id_num >= 0 {
            return Err(NonNegativeIdNum);
        }
        Ok(Self {
            metadata: metadata_for_new_feature(id_num),
            tags: TagMap::new(),
            members: feature_refs
                .iter()
                .map(|&feat_ref| (OsmString::new(), feat_ref))
                .collect(),
        })
    }
}

impl OsmFeature for Relation {
    fn id(&self) -> FeatureId {
        FeatureId::Relation(self.metadata.id_num)
    }

    fn metadata(&self) -> &Metadata {
        &self.metadata
    }
}

impl Tagged for Relation {
    fn tags(&self) -> &TagMap {
        &self.tags
    }

    fn tags_mut(&mut self) -> &mut TagMap {
        &mut self.tags
    }
}

// DataSet ///////////////////////////////////////

// TODO R* tree? Will it work with ways/rels that don't contain geometry?
/// A set of features of any type; each type is stored in a map indexed by the
/// feature id
#[derive(Debug, Default)]
pub struct DataSet {
    /// A map of node features indexed by node id
    pub nodes: HashMap<i64, Node>,

    /// A map of way features indexed by way id
    pub ways: HashMap<i64, Way>,

    /// A map of relation features indexed by relation id
    pub rels: HashMap<i64, Relation>,
}

// FIXME confusing
#[derive(Debug, Default)]
pub struct RelationMemberSet<'a> {
    /// Maps a node id number from r.members to a tuple comprised of a role
    /// string and an Option which contains a reference to the corresponding
    /// node object in this data set, if present.
    pub nodes: HashMap<i64, (OsmString, Option<&'a Node>)>,

    /// Maps a way id number from r.members to a tuple comprised of a role
    /// string and an Option which contains a reference to the corresponding
    /// way object in this data set, if present.
    pub ways: HashMap<i64, (OsmString, Option<&'a Way>)>,

    /// Maps a relation id number from r.members to a tuple comprised of a role
    /// string and an Option which contains a reference to the corresponding
    /// relation object in this data set, if present.
    pub rels: HashMap<i64, (OsmString, Option<&'a Relation>)>,
}

impl DataSet {
    ///
    pub fn get_geometry_for_way(&self, w: &Way) -> HashMap<i64, Option<I32LonLat>> {
        w.nodes
            .iter()
            .map(|&id| {
                let Some(node) = self.nodes.get(&id) else {
                    return (id, None);
                };
                (id, Some(node.location))
            })
            .collect()
    }

    ///
    pub fn get_members_for_relation<'a>(&'a self, rel: &Relation) -> RelationMemberSet<'a> {
        let mut members = RelationMemberSet::default();

        for (role, feature_id) in &rel.members {
            let role = role.to_owned();
            match feature_id {
                FeatureId::Node(id) => {
                    let node = self.nodes.get(id);
                    members.nodes.insert(*id, (role, node));
                }
                FeatureId::Way(id) => {
                    let way = self.ways.get(id);
                    members.ways.insert(*id, (role, way));
                }
                FeatureId::Relation(id) => {
                    let rel = self.rels.get(id);
                    members.rels.insert(*id, (role, rel));
                }
            }
        }
        members
    }
}

// Tests /////////////////////////////////////////

#[cfg(test)]
mod tests {
    use super::*;

    fn tags_from_pairs(list: &[(&str, &str)]) -> TagMap {
        let mut tags = TagMap::with_capacity(list.len());
        for (key, val) in list {
            let (key, val) = (OsmString::assert_from(*key), OsmString::assert_from(*val));
            tags.insert(key, val);
        }
        tags
    }

    #[test]
    fn new_positive_id() {
        let n = Node::new(1, I32LonLat::from_ints(0, 0));
        assert!(n.is_err());
    }

    #[test]
    fn create() {
        let nodes = vec![
            Node::new(-1, I32LonLat::from_ints(-122_6700000, 45_5200000)).unwrap(),
            Node::new(-2, I32LonLat::from_floats(-122.67, 45.53)).unwrap(),
            Node::new(-3, I32LonLat::from_floats(-122.67, 45.55)).unwrap(),
        ];
        let way = Way::new(-1, nodes.iter().map(|n| n.metadata.id_num).collect()).unwrap();
        assert_eq!(way.nodes.len(), 3);

        let mut ids = nodes.iter().map(OsmFeature::id).collect::<Vec<FeatureId>>();
        ids.push(way.id());
        let rel = Relation::new(-1, &ids).unwrap();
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
            I32LonLat::from_ints(-1_2890006, 36_8172812),
        );
        assert_eq!(nairobi.metadata.id_num, 27565105);
        assert_eq!(nairobi.tags["name"], OsmString::assert_from("Nairobi"));
        assert_eq!(nairobi.tags["place"], OsmString::assert_from("city"));
        assert_eq!(nairobi.tags["wikidata"], OsmString::assert_from("Q3870"));
    }
}
