use crate::error::Error::{self, XmlParseError};
use crate::features::*;
use crate::tags::*;

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::rc::Rc;
use std::str::FromStr;
use xml::reader::{EventReader, XmlEvent::*};

// OSM XML element names
const ELEM_OSM: &str = "osm";
const ELEM_BOUNDS: &str = "bounds";
const ELEM_NOTE: &str = "note";
const ELEM_META: &str = "meta";
const ELEM_NODE: &str = "node";
const ELEM_WAY: &str = "way";
const ELEM_RELATION: &str = "relation";
const ELEM_WAYNODE: &str = "nd";
const ELEM_MEMBER: &str = "member";
const ELEM_TAG: &str = "tag";

// TODO diff
const _ELEM_DIFF: &str = "osmChange";
const _ELEM_CREATE: &str = "create";
const _ELEM_MODIFY: &str = "modify";
const _ELEM_DELETE: &str = "delete";

// TODO changesets
const _ELEM_CHANGESET: &str = "changeset";
const _ELEM_DISCUSSION: &str = "discussion";
const _ELEM_COMMENT: &str = "comment";

// TODO API
const _ELEM_API: &str = "api";
const _ELEM_API_VER: &str = "version";
const _ELEM_API_STATUS: &str = "status";
const _ELEM_API_TIMEOUT: &str = "timeout";
const _ELEM_API_WN: &str = "waynodes";
const _ELEM_API_RM: &str = "relationmembers";
const _ELEM_API_CS: &str = "changesets";

// OSM XML attribute names
const ATTR_ID: &str = "id";
const ATTR_LON: &str = "lon";
const ATTR_LAT: &str = "lat";
const ATTR_VER: &str = "version";
const ATTR_TIME: &str = "timestamp";
const ATTR_CHANGE: &str = "changeset";
const ATTR_USERID: &str = "uid";
const ATTR_USERNAME: &str = "user";
const ATTR_VISIBLE: &str = "visible";
const ATTR_TYPE: &str = "type";
const ATTR_REF: &str = "ref";
const ATTR_ROLE: &str = "role";
const ATTR_KEY: &str = "k";
const ATTR_VAL: &str = "v";

// TODO changesets
const _ATTR_COMMENT_TIME: &str = "date";

// TODO API
const _ATTR_API_MIN: &str = "minimum";
const _ATTR_API_MAX: &str = "maximum";
const _ATTR_API_MAX_ELEM: &str = "maximum_elements";

// TODO move to api module

/// Read features from a file in [OSM XML](https://wiki.openstreetmap.org/wiki/OSM_XML)
/// format and return a boxed [DataSet] built from the file contents, or an
/// [XmlParseError] if parsing fails.
pub fn read_features_to_box<R: Read>(read: &mut io::BufReader<R>) -> Result<Box<DataSet>, Error> {
    let mut data = Box::from(DataSet::default());
    read_features(&mut data, read)?;
    Ok(data)
}

/// Read features from a file in [OSM XML](https://wiki.openstreetmap.org/wiki/OSM_XML)
/// format and return a reference-counted [DataSet] built from the file
/// contents, or an [XmlParseError] if parsing fails.
pub fn read_features_to_rc<R: Read>(read: &mut io::BufReader<R>) -> Result<Rc<DataSet>, Error> {
    let mut rc = Rc::from(DataSet::default());
    let data = Rc::get_mut(&mut rc).unwrap();
    read_features(data, read)?;
    Ok(rc)
}

/// Read features from a file in [OSM XML](https://wiki.openstreetmap.org/wiki/OSM_XML)
/// format and return a [DataSet] built from the file contents, or an
/// [XmlParseError] if parsing fails. It is strongly recommended to pass a
/// dataset allocated on the heap for the `data` parameter.
/// Consider using [read_features_to_box] or [read_features_to_rc] instead.
pub fn read_features<R: Read>(
    data: &mut DataSet,
    read: &mut io::BufReader<R>,
) -> Result<(), Error> {
    let reader = EventReader::new(read);

    let mut stack = Vec::new();
    let mut editing: Option<FeatureId> = None;

    for e in reader {
        match e {
            Ok(StartElement {
                name, attributes, ..
            }) => {
                // eprintln!("{:spaces$}{name}", "", spaces = stack.len());
                let mut attr_map = HashMap::new();
                for attr in attributes {
                    attr_map.insert(attr.name.local_name, attr.value);
                }

                if name.local_name.as_str() == ELEM_OSM {
                    if stack.is_empty() {
                        stack.push(ELEM_OSM);
                    } else {
                        return Err(XmlParseError(format!(
                            "unexpected element <{0}> inside <{0}>",
                            ELEM_OSM
                        )));
                    }
                    let Some(version) = attr_map.get(ATTR_VER) else {
                        return Err(XmlParseError(format!(
                            "<{}> missing attribute {}",
                            ELEM_OSM, ATTR_VER
                        )));
                    };
                    if version.trim() != "0.6" {
                        return Err(XmlParseError(format!(
                            "unsupported OSM API version: {}",
                            version
                        )));
                    }
                    continue;
                }
                match name.local_name.as_str() {
                    ELEM_NODE => {
                        if editing.is_some() {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_NODE
                            )));
                        }
                        let n = {
                            let metadata = get_metadata(&attr_map)?;
                            let lon = parse_option::<f64>(&attr_map.get(ATTR_LON))?;
                            let lat = parse_option::<f64>(&attr_map.get(ATTR_LAT))?;
                            Node::from(metadata, TagMap::new(), LonLat::from_floats(lon, lat))
                        };
                        editing = Some(n.get_id());
                        data.nodes.insert(n.metadata.id_num, n);
                        stack.push(ELEM_NODE);
                    }
                    ELEM_WAY => {
                        if editing.is_some() {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_WAY
                            )));
                        }
                        let w = {
                            let metadata = get_metadata(&attr_map)?;
                            Way::from(metadata, TagMap::new(), Vec::new())
                        };
                        editing = Some(w.get_id());
                        data.ways.insert(w.metadata.id_num, w);
                        stack.push(ELEM_WAY);
                    }
                    ELEM_RELATION => {
                        if editing.is_some() {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_RELATION
                            )));
                        }
                        let r = {
                            let metadata = get_metadata(&attr_map)?;
                            Relation::from(metadata, TagMap::new(), Vec::new())
                        };
                        editing = Some(r.get_id());
                        data.rels.insert(r.metadata.id_num, r);
                        stack.push(ELEM_RELATION);
                    }
                    ELEM_WAYNODE => {
                        let Some(feature_id) = editing else {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_WAYNODE
                            )));
                        };
                        if feature_id.type_char() != 'w'
                            || *stack.last().unwrap_or(&"") != ELEM_WAY
                        {
                            return Err(XmlParseError(format!(
                                "invalid state while parsing <{}>",
                                ELEM_WAYNODE
                            )));
                        }
                        let Some(way) = data.ways.get_mut(&feature_id.value()) else {
                            return Err(XmlParseError(format!(
                                "<{}> for missing {}",
                                ELEM_WAYNODE, ELEM_WAY
                            )));
                        };
                        way.nodes.push(get_node_ref(&attr_map)?);
                    }
                    ELEM_MEMBER => {
                        let Some(feature_id) = editing else {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_MEMBER
                            )));
                        };
                        if feature_id.type_char() != 'r'
                            || *stack.last().unwrap_or(&"") != ELEM_RELATION
                        {
                            return Err(XmlParseError(format!(
                                "invalid state while parsing <{}>",
                                ELEM_MEMBER
                            )));
                        }
                        let Some(rel) = data.rels.get_mut(&feature_id.value()) else {
                            return Err(XmlParseError(format!(
                                "<{}> for missing {}",
                                ELEM_MEMBER, ELEM_RELATION
                            )));
                        };
                        rel.members.push(get_member(&attr_map)?);
                    }
                    ELEM_TAG => {
                        let stack_top = *stack.last().unwrap_or(&"");
                        let Some(feature_id) = editing else {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_TAG
                            )));
                        };
                        add_tag(&feature_id, &attr_map, stack_top, data)?;
                    }
                    ELEM_BOUNDS | ELEM_NOTE | ELEM_META => {}
                    _ => {
                        eprintln!("unexpected element <{}>", name.local_name);
                    }
                }
            }
            Ok(EndElement { name }) => {
                match name.local_name.as_str() {
                    ELEM_OSM => {
                        stack.pop();
                    }
                    ELEM_NODE | ELEM_WAY | ELEM_RELATION => {
                        stack.pop();
                        editing = None;
                    }
                    ELEM_BOUNDS | ELEM_NOTE | ELEM_META | ELEM_MEMBER | ELEM_WAYNODE | ELEM_TAG => {
                    }
                    _ => {
                        eprintln!("unexpected end of element <{}>", name.local_name);
                    }
                }
                // eprintln!("{:spaces$}/{name}", "", spaces = stack.len());
            }
            Ok(Characters { .. }) => {
                // FIXME
                eprintln!("{:spaces$}characters TODO", "", spaces = stack.len());
            }
            Err(e) => {
                eprintln!("Error: {e}");
            }
            _ => {}
        }
    }
    Ok(())
}

/// Get feature metadata from attributes. Throw Error if id or version is missing.
fn get_metadata(attrs: &HashMap<String, String>) -> Result<Metadata, Error> {
    let id_num = parse_option::<i64>(&attrs.get(ATTR_ID))?;
    let version = parse_option::<u32>(&attrs.get(ATTR_VER))?;
    let changeset = parse_option::<u64>(&attrs.get(ATTR_CHANGE)).ok();
    let user_id = parse_option::<u64>(&attrs.get(ATTR_USERID)).ok();
    let user_name = attrs.get(ATTR_USERNAME).cloned();
    let timestamp = attrs.get(ATTR_TIME).cloned();
    let visible = parse_option::<bool>(&attrs.get(ATTR_VISIBLE)).unwrap_or(true);
    Ok(Metadata {
        id_num,
        version,
        changeset,
        user_id,
        user_name,
        timestamp,
        visible,
    })
}

fn get_node_ref(attrs: &HashMap<String, String>) -> Result<i64, Error> {
    let Some(node_id) = attrs.get(ATTR_REF) else {
        return Err(XmlParseError(format!(
            "<{}> missing attribute: {}",
            ELEM_WAYNODE, ATTR_REF
        )));
    };
    let Ok(node_id) = node_id.parse::<i64>() else {
        return Err(XmlParseError(format!(
            "<{}> {}={}, expected i64",
            ELEM_WAYNODE, ATTR_REF, node_id
        )));
    };
    Ok(node_id)
}

fn get_member(attrs: &HashMap<String, String>) -> Result<(OsmString, FeatureId), Error> {
    let t = attrs.get(ATTR_TYPE);
    let id = attrs.get(ATTR_REF);
    let role = attrs.get(ATTR_ROLE);
    let (Some(t), Some(id), Some(role)) = (t, id, role) else {
        return Err(XmlParseError(format!(
            "tag <{}> missing attribute(s)",
            ELEM_MEMBER
        )));
    };
    let id = match id.parse::<i64>() {
        Ok(val) => val,
        Err(_) => {
            return Err(XmlParseError(format!(
                "<{}> {}={}, expected i64",
                ELEM_MEMBER, ATTR_REF, id
            )));
        }
    };
    let feat_id = match t.as_str() {
        ELEM_NODE => FeatureId::from::<Node>(id),
        ELEM_WAY => FeatureId::from::<Way>(id),
        ELEM_RELATION => FeatureId::from::<Relation>(id),
        _ => {
            return Err(XmlParseError(format!(
                "<{}> has unrecognized type: {}",
                ELEM_MEMBER, t
            )));
        }
    };
    let role = OsmString::assert_from(role);
    Ok((role.clone(), feat_id))
}

fn add_tag(
    feature_id: &FeatureId,
    attrs: &HashMap<String, String>,
    stack_top: &str,
    data: &mut DataSet,
) -> Result<(), Error> {
    let Some(key) = attrs.get(ATTR_KEY) else {
        return Err(XmlParseError(format!(
            "<{}> missing attribute: {}",
            ELEM_TAG, ATTR_KEY
        )));
    };
    let Some(val) = attrs.get(ATTR_VAL) else {
        return Err(XmlParseError(format!(
            "<{}> missing value for attribute: {}",
            ELEM_TAG, key
        )));
    };
    let (key, val) = (OsmString::assert_from(key), OsmString::assert_from(val));

    match feature_id.type_char() {
        'n' => {
            if stack_top != ELEM_NODE {
                return Err(XmlParseError(format!(
                    "invalid state while parsing <{}>",
                    ELEM_TAG
                )));
            }
            let Some(n) = data.nodes.get_mut(&feature_id.value()) else {
                return Err(XmlParseError(format!(
                    "<{}> for missing {}",
                    ELEM_TAG, ELEM_NODE
                )));
            };
            n.add_tag(key, val);
        }
        'w' => {
            if stack_top != ELEM_WAY {
                return Err(XmlParseError(format!(
                    "invalid state while parsing <{}>",
                    ELEM_TAG
                )));
            }
            let Some(w) = data.ways.get_mut(&feature_id.value()) else {
                return Err(XmlParseError(format!(
                    "<{}> for missing {}",
                    ELEM_TAG, ELEM_WAY
                )));
            };
            w.add_tag(key, val);
        }
        'r' => {
            if stack_top != ELEM_RELATION {
                return Err(XmlParseError(format!(
                    "invalid state while parsing <{}>",
                    ELEM_TAG
                )));
            }
            let Some(r) = data.rels.get_mut(&feature_id.value()) else {
                return Err(XmlParseError(format!(
                    "<{}> for missing {}",
                    ELEM_TAG, ELEM_RELATION
                )));
            };
            r.add_tag(key, val);
        }
        _ => {
            return Err(XmlParseError(format!(
                "<{}> for unknown feature type",
                ELEM_TAG
            )));
        }
    }
    Ok(())
}

fn parse_option<T: FromStr>(opt: &Option<&String>) -> Result<T, Error> {
    match opt {
        Some(str) => match str.parse::<T>() {
            Ok(val) => Ok(val),
            Err(_) => Err(XmlParseError("failed to parse attribute".into())),
        },
        None => Err(XmlParseError("missing attribute".into())),
    }
}

//

// FIXME should this borrow the data as mut just to prevent mutation while writing?
/// Creates a complete XML document from the features in `dataset` and sends it to `out`.
pub fn write_xml(dataset: &DataSet, out: &mut dyn Write) -> Result<(), io::Error> {
    let mut out = io::BufWriter::new(out);
    out.write_all("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n".as_bytes())?;
    out.write_all(format!("<{}>\n", ELEM_OSM).as_bytes())?;
    // TODO file metadata

    for n in dataset.nodes.values() {
        write_node(n, &mut out)?;
    }
    for w in dataset.ways.values() {
        write_way(w, &mut out)?;
    }
    for r in dataset.rels.values() {
        write_relation(r, &mut out)?;
    }
    out.write_all(format!("</{}>", ELEM_OSM).as_bytes())?;
    Ok(())
}

fn attr_to_string(key: &str, val: &String) -> String {
    format!(" {}=\"{}\"", key, val)
}

fn metadata_attrs(metadata: &Metadata) -> String {
    let mut attrs = attr_to_string(ATTR_ID, &metadata.id_num.to_string());
    attrs += attr_to_string(ATTR_VER, &metadata.version.to_string()).as_str();
    if let Some(val) = &metadata.changeset {
        attrs += attr_to_string(ATTR_CHANGE, &val.to_string()).as_str();
    }
    if let Some(val) = &metadata.timestamp {
        attrs += attr_to_string(ATTR_TIME, &val.to_string()).as_str();
    }
    if let Some(val) = &metadata.user_id {
        attrs += attr_to_string(ATTR_USERID, &val.to_string()).as_str();
    }
    if let Some(val) = &metadata.user_name {
        attrs += attr_to_string(ATTR_USERNAME, &val.to_string()).as_str();
    }
    attrs
}

fn write_node(node: &Node, mut out: &mut dyn Write) -> Result<(), io::Error> {
    let mut attrs = metadata_attrs(&node.metadata);
    let lon = (node.location.longitude as f64) / 1e7;
    let lat = (node.location.latitude as f64) / 1e7;
    attrs += attr_to_string(ATTR_LON, &lon.to_string()).as_str();
    attrs += attr_to_string(ATTR_LAT, &lat.to_string()).as_str();
    if node.tags.is_empty() {
        out.write_all(format!("<{}{}/>\n", ELEM_NODE, attrs).as_bytes())?;
        return Ok(());
    }

    out.write_all(format!("<{}{}>\n", ELEM_NODE, attrs).as_bytes())?;
    for (key, val) in &node.tags {
        write_tag(key, val, &mut out)?;
    }
    out.write_all(format!("</{}>\n", ELEM_NODE).as_bytes())?;
    Ok(())
}

fn write_way(way: &Way, mut out: &mut dyn Write) -> Result<(), io::Error> {
    let attrs = metadata_attrs(&way.metadata);
    out.write_all(format!("<{}{}>\n", ELEM_WAY, attrs).as_bytes())?;
    for node_ref in &way.nodes {
        write_way_node(node_ref, &mut out)?;
    }
    for (key, val) in &way.tags {
        write_tag(key, val, &mut out)?;
    }
    out.write_all(format!("</{}>\n", ELEM_WAY).as_bytes())?;
    Ok(())
}

fn write_relation(rel: &Relation, mut out: &mut dyn Write) -> Result<(), io::Error> {
    let attrs = metadata_attrs(&rel.metadata);
    out.write_all(format!("<{}{}>\n", ELEM_RELATION, attrs).as_bytes())?;
    for (role, feat_id) in &rel.members {
        write_rel_member(role, feat_id, out)?;
    }
    for (key, val) in &rel.tags {
        write_tag(key, val, &mut out)?;
    }
    out.write_all(format!("</{}>\n", ELEM_RELATION).as_bytes())?;
    Ok(())
}

fn write_way_node(id_num: &i64, out: &mut dyn Write) -> Result<(), io::Error> {
    out.write_all(
        format!(
            " <{}{}/>\n",
            ELEM_WAYNODE,
            attr_to_string(ATTR_REF, &id_num.to_string())
        )
        .as_bytes(),
    )?;
    Ok(())
}

fn write_rel_member(
    role: &OsmString,
    feat_id: &FeatureId,
    out: &mut dyn Write,
) -> Result<(), io::Error> {
    let type_str = match feat_id.type_char() {
        'n' => ELEM_NODE,
        'w' => ELEM_WAY,
        'r' => ELEM_RELATION,
        _ => panic!()
    };
    out.write_all(
        format!(
            " <{}{}{}{}/>\n",
            ELEM_MEMBER,
            attr_to_string(ATTR_TYPE, &type_str.to_string()),
            attr_to_string(ATTR_REF, &feat_id.value().to_string()),
            attr_to_string(ATTR_ROLE, role.into()),
        )
        .as_bytes(),
    )?;
    Ok(())
}

fn write_tag(key: &OsmString, val: &OsmString, out: &mut dyn Write) -> Result<(), io::Error> {
    out.write_all(
        format!(
            " <{}{}{}/>\n",
            ELEM_TAG,
            attr_to_string(ATTR_KEY, key.into()),
            attr_to_string(ATTR_VAL, val.into()),
        )
        .as_bytes(),
    )?;
    Ok(())
}

//

#[cfg(test)]
mod tests {
    use crate::osm_xml;
    use std::fs::{File, OpenOptions};
    use std::io::BufReader;

    #[test]
    fn read_xml_file() {
        // https://www.openstreetmap.org/api/0.6/relation/186579
        let Ok(in_file) = File::open("test-data/pdx.osm") else {
            panic!("file not found");
        };
        let mut reader = BufReader::new(in_file);
        let data = match osm_xml::read_features_to_box(&mut reader) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("{e}");
                panic!("parse failure");
            }
        };
        assert!(data.nodes.len() == 2528);
        assert!(data.ways.len() == 231);
        assert!(data.rels.len() == 1);

        let rel = &data.rels[&186579];
        assert!(rel.members.len() == 232);
        assert!(rel.tags.len() == 22);
    }

    #[test]
    fn write_xml_file() {
        let Ok(in_file) = File::open("test-data/pdx.osm") else {
            panic!("file not found");
        };
        let mut reader = BufReader::new(in_file);
        let data = match osm_xml::read_features_to_box(&mut reader) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("{e}");
                panic!("parse failure");
            }
        };

        let out_file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open("test-data/write-xml.osm");
        let Ok(mut out_file) = out_file else {
            panic!("failed to open file");
        };
        match osm_xml::write_xml(&data, &mut out_file) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("{e}");
                panic!("write failure");
            }
        };
    }
}
