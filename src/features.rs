use crate::error::Error::{self, MissingFeatureError};
use crate::i32_geometry::I32LonLat;
use crate::tags::*;
use std::collections::HashMap;
use std::vec::Vec;

/// A unique identifier for an OSM feature. The values correspond to the three
/// OSM types, each containing an i64. These can be used to look up a feature
/// object in a [DataSet].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    /// A coordinate using i32 longitude and latitude values which represent
    /// degrees divided by 1e7.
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

    /// Create a new node using an id number that is **unique among node
    /// features** and a coordinate.
    pub fn new(id_num: i64, location: I32LonLat) -> Self {
        Self {
            metadata: metadata_for_new_feature(id_num),
            tags: TagMap::new(),
            location,
        }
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

    /// Create a new way using an id number that is **unique among way
    /// features** and a list of node ids.
    pub fn new(id_num: i64, nodes: Vec<i64>) -> Self {
        Self {
            metadata: metadata_for_new_feature(id_num),
            tags: TagMap::new(),
            nodes,
        }
    }

    /// Returns true if it contains at least 4 node ids and the first is equal
    /// to the last, else false.
    pub fn is_closed(&self) -> bool {
        let size = self.nodes.len();
        size > 3 && self.nodes[0] == self.nodes[size - 1]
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

//
#[derive(Clone, Debug)]
pub struct Member {
    /// An identifier for another feature.
    pub feature_id: FeatureId,

    /// A string that indicates the feature's role within the relation. The
    /// content depends on the value of the relation's `type` tag.
    pub role: OsmString,
}

impl Member {
    pub fn new(feature_id: FeatureId) -> Self {
        Self {
            feature_id,
            role: OsmString::new(),
        }
    }

    pub fn with_role(feature_id: FeatureId, role: OsmString) -> Self {
        Self { feature_id, role }
    }
}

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
    pub members: Vec<Member>,
}

impl Relation {
    /// Create a relation from metadata, a tag map, and a list of FeatureIds
    /// paired with `role` strings.
    ///
    /// This function is intended for creating features from a complete set of
    /// data, i.e. data from the database via the API.
    pub fn from(metadata: Metadata, tags: TagMap, members: Vec<Member>) -> Self {
        Self {
            metadata,
            tags,
            members,
        }
    }

    /// Create a new relation using an id number that is **unique among relation
    /// features** and a list of FeatureIds paired with `role` strings.
    pub fn new(id_num: i64, members: Vec<Member>) -> Self {
        Self {
            metadata: metadata_for_new_feature(id_num),
            tags: TagMap::new(),
            members,
        }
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

/// Enables converting members of a relation from ids to references if they are
/// in the data set.
pub enum FeatureRef<'a> {
    Node(&'a Node),
    Way(&'a Way),
    Relation(&'a Relation),
    Missing(FeatureId),
}

/// Enables converting members of a relation from ids to mutable references if
/// they are in the data set.
pub enum FeatureRefMut<'a> {
    Node(&'a mut Node),
    Way(&'a mut Way),
    Relation(&'a mut Relation),
    Missing(FeatureId),
}

/// A [FeatureRef] paired with a `role` [OsmString].
pub struct MemberRef<'a> {
    /// A reference to another feature.
    pub feature_ref: FeatureRef<'a>,

    /// A string that indicates the feature's role within the relation. The
    /// content depends on the value of the relation's `type` tag.
    pub role: OsmString,
}

impl<'a> MemberRef<'a> {
    pub fn from(feature_ref: FeatureRef<'a>, role: OsmString) -> Self {
        Self { feature_ref, role }
    }
}

// TODO check what implication HashMap has in terms of heap chunk size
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

impl DataSet {
    /// Create a data set with no features.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a node to the data set.
    pub fn add_node(&mut self, node: Node) {
        self.nodes.insert(node.metadata().id_num, node);
    }

    /// Add a way to the data set.
    pub fn add_way(&mut self, way: Way) {
        self.ways.insert(way.metadata().id_num, way);
    }

    /// Add a relation to the data set.
    pub fn add_relation(&mut self, rel: Relation) {
        self.rels.insert(rel.metadata().id_num, rel);
    }

    /// Get a list of references to the nodes within a way.
    ///
    /// Returns an error if any of the nodes are missing.
    pub fn get_all_nodes_for_way(&self, way: &Way) -> Result<Vec<&Node>, Error> {
        self.map_all_nodes_for_way(way, |n| n)
    }

    /// Get a list of references to the nodes within a way and apply a mapping
    /// function to them.
    ///
    /// Returns an error if any of the nodes are missing.
    pub fn map_all_nodes_for_way<'a, T, F>(&'a self, way: &Way, func: F) -> Result<Vec<T>, Error>
    where
        F: Fn(&'a Node) -> T,
    {
        let mut mapped: Vec<T> = vec![];
        for node_id in &way.nodes {
            let Some(node) = self.nodes.get(node_id) else {
                return Err(MissingFeatureError);
            };
            mapped.push(func(node));
        }
        Ok(mapped)
    }

    /// Get a list of references to the members of a relation paired with their role.
    pub fn get_members_for_relation<'a>(&'a self, rel: &Relation) -> Vec<MemberRef<'a>> {
        let mut members = vec![];
        for member in &rel.members {
            members.push(MemberRef::from(
                self.find(member.feature_id),
                member.role.to_owned(),
            ));
        }
        members
    }

    /// Get a reference to the feature with the specified id, if present.
    pub fn find<'a>(&'a self, feature_id: FeatureId) -> FeatureRef<'a> {
        match feature_id {
            FeatureId::Node(id) => match self.nodes.get(&id) {
                Some(node) => FeatureRef::Node(node),
                None => FeatureRef::Missing(feature_id),
            },
            FeatureId::Way(id) => match self.ways.get(&id) {
                Some(way) => FeatureRef::Way(way),
                None => FeatureRef::Missing(feature_id),
            },
            FeatureId::Relation(id) => match self.rels.get(&id) {
                Some(rel) => FeatureRef::Relation(rel),
                None => FeatureRef::Missing(feature_id),
            },
        }
    }

    /// Get a mutable reference to the feature with the specified id, if present.
    pub fn find_mut<'a>(&'a mut self, feature_id: FeatureId) -> FeatureRefMut<'a> {
        match feature_id {
            FeatureId::Node(id) => match self.nodes.get_mut(&id) {
                Some(node) => FeatureRefMut::Node(node),
                None => FeatureRefMut::Missing(feature_id),
            },
            FeatureId::Way(id) => match self.ways.get_mut(&id) {
                Some(way) => FeatureRefMut::Way(way),
                None => FeatureRefMut::Missing(feature_id),
            },
            FeatureId::Relation(id) => match self.rels.get_mut(&id) {
                Some(rel) => FeatureRefMut::Relation(rel),
                None => FeatureRefMut::Missing(feature_id),
            },
        }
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
    fn create() {
        let nodes = vec![
            Node::new(1, (-122_6700000, 45_5200000).try_into().unwrap()),
            Node::new(2, (-122.67, 45.53).try_into().unwrap()),
            Node::new(3, (-122.67, 45.55).try_into().unwrap()),
        ];
        let way = Way::new(1, vec![1, 2, 3]);
        assert_eq!(way.nodes.len(), 3);

        let Ok(node_role) = OsmString::try_from("node") else {
            panic!()
        };
        let members = vec![
            Member::with_role(nodes[0].id(), node_role.clone()),
            Member::with_role(nodes[1].id(), node_role.clone()),
            Member::with_role(nodes[2].id(), node_role.clone()),
            Member::new(way.id()),
        ];
        let rel = Relation::new(1, members);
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
            I32LonLat::try_from_i32(-1_2890006, 36_8172812).unwrap(),
        );
        assert_eq!(nairobi.metadata.id_num, 27565105);
        assert_eq!(nairobi.tags["name"], OsmString::assert_from("Nairobi"));
        assert_eq!(nairobi.tags["place"], OsmString::assert_from("city"));
        assert_eq!(nairobi.tags["wikidata"], OsmString::assert_from("Q3870"));
    }
}
