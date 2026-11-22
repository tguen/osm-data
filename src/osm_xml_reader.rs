use crate::error::Error::{self, XmlParseError};
use crate::features::*;

use std::fs::File;
use std::io::BufReader;
use std::str::FromStr;
use xml::attribute::OwnedAttribute;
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

/// Read a file in [OSM XML](https://wiki.openstreetmap.org/wiki/OSM_XML) format and return a
/// boxed [DataSet] built from the file contents, or an [XmlParseError] if parsing fails.
pub fn read(file: &File) -> Result<Box<DataSet>, Error> {
    // FIXME needs to read both files and raw data from http queries
    let file = BufReader::new(file);
    let reader = EventReader::new(file);

    let mut stack = Vec::new();
    let mut data = Box::from(DataSet::default());
    let mut editing: Option<FeatureId> = None;

    for e in reader {
        match e {
            Ok(StartElement {
                name, attributes, ..
            }) => {
                // eprintln!("{:spaces$}{name}", "", spaces = stack.len());
                let attributes = attrs_to_map(attributes);
                if name.local_name.as_str() == ELEM_OSM {
                    if stack.is_empty() {
                        stack.push(ELEM_OSM);
                    } else {
                        return Err(XmlParseError(format!(
                            "unexpected element <{0}> inside <{0}>",
                            ELEM_OSM
                        )));
                    }
                    let Some(version) = attributes.get(ATTR_VER) else {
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
                            let common_data = get_id_metadata(&attributes)?;
                            let lon = parse_option::<f64>(&attributes.get(ATTR_LON))?;
                            let lat = parse_option::<f64>(&attributes.get(ATTR_LAT))?;
                            Node::from(
                                common_data.0,
                                common_data.1,
                                TagMap::new(),
                                LonLat::from_floats(lon, lat),
                            )
                        };
                        editing = Some(n.get_id());
                        data.nodes.insert(n.properties.id_num, n);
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
                            let common_data = get_id_metadata(&attributes)?;
                            Way::from(
                                common_data.0,
                                common_data.1,
                                TagMap::new(),
                                Vec::new(),
                            )
                        };
                        editing = Some(w.get_id());
                        data.ways.insert(w.properties.id_num, w);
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
                            let common_data = get_id_metadata(&attributes)?;
                            Relation::from(
                                common_data.0,
                                common_data.1,
                                TagMap::new(),
                                Vec::new(),
                            )
                        };
                        editing = Some(r.get_id());
                        data.rels.insert(r.properties.id_num, r);
                        stack.push(ELEM_RELATION);
                    }
                    ELEM_WAYNODE => {
                        let Some(feature_id) = editing else {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_WAYNODE
                            )));
                        };
                        if feature_id.ftype != FeatureType::Way
                            || *stack.last().unwrap() != ELEM_WAY
                        {
                            return Err(XmlParseError(format!(
                                "invalid state while parsing <{}>",
                                ELEM_WAYNODE
                            )));
                        }
                        let Some(way) = data.ways.get_mut(&feature_id.val) else {
                            return Err(XmlParseError(format!(
                                "<{}> for missing {}",
                                ELEM_WAYNODE, ELEM_WAY
                            )));
                        };
                        way.nodes.push(get_node_ref(&attributes)?);
                    }
                    ELEM_MEMBER => {
                        let Some(feature_id) = editing else {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_MEMBER
                            )));
                        };
                        if feature_id.ftype != FeatureType::Relation
                            || *stack.last().unwrap() != ELEM_RELATION
                        {
                            return Err(XmlParseError(format!(
                                "invalid state while parsing <{}>",
                                ELEM_MEMBER
                            )));
                        }
                        let Some(rel) = data.rels.get_mut(&feature_id.val) else {
                            return Err(XmlParseError(format!(
                                "<{}> for missing {}",
                                ELEM_MEMBER, ELEM_RELATION
                            )));
                        };
                        rel.members.push(get_member(&attributes)?);
                    }
                    ELEM_TAG => {
                        let Some(feature_id) = editing else {
                            return Err(XmlParseError(format!(
                                "unexpected element <{}>",
                                ELEM_TAG
                            )));
                        };
                        let (key, val) = get_kv(&attributes)?;
                        match feature_id.ftype {
                            FeatureType::Node => {
                                if *stack.last().unwrap() != ELEM_NODE {
                                    // FIXME unwrap
                                    return Err(XmlParseError(format!(
                                        "invalid state while parsing <{}>",
                                        ELEM_TAG
                                    )));
                                }
                                let Some(n) = data.nodes.get_mut(&feature_id.val) else {
                                    return Err(XmlParseError(format!(
                                        "<{}> for missing {}",
                                        ELEM_TAG, ELEM_NODE
                                    )));
                                };
                                n.add_tag(key, val);
                            }
                            FeatureType::Way => {
                                if *stack.last().unwrap() != ELEM_WAY {
                                    // FIXME unwrap
                                    return Err(XmlParseError(format!(
                                        "invalid state while parsing <{}>",
                                        ELEM_TAG
                                    )));
                                }
                                let Some(w) = data.ways.get_mut(&feature_id.val) else {
                                    return Err(XmlParseError(format!(
                                        "<{}> for missing {}",
                                        ELEM_TAG, ELEM_WAY
                                    )));
                                };
                                w.add_tag(key, val);
                            }
                            FeatureType::Relation => {
                                if *stack.last().unwrap() != ELEM_RELATION {
                                    // FIXME unwrap
                                    return Err(XmlParseError(format!(
                                        "invalid state while parsing <{}>",
                                        ELEM_TAG
                                    )));
                                }
                                let Some(r) = data.rels.get_mut(&feature_id.val) else {
                                    return Err(XmlParseError(format!(
                                        "<{}> for missing {}",
                                        ELEM_TAG, ELEM_RELATION
                                    )));
                                };
                                r.add_tag(key, val);
                            }
                        }
                    }
                    ELEM_BOUNDS | ELEM_NOTE | ELEM_META => {}
                    _ => {
                        eprintln!("unexpected element: {}", name.local_name);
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
                    ELEM_BOUNDS | ELEM_NOTE | ELEM_META | ELEM_MEMBER | ELEM_WAYNODE | ELEM_TAG => {}
                    _ => {
                        eprintln!("unexpected end of element: {}", name.local_name);
                    }
                }
                // eprintln!("{:spaces$}/{name}", "", spaces = stack.len());
            }
            Ok(Characters { .. }) => {
                eprintln!("{:spaces$}=characters TODO", "", spaces = stack.len());
            }
            Err(e) => {
                eprintln!("Error: {e}");
            }
            _ => {}
        }
    }
    Ok(data)
}

fn get_id_metadata(attrs: &TagMap) -> Result<(i64, Metadata), Error> {
    let id_num = parse_option::<i64>(&attrs.get(ATTR_ID))?;
    let version = parse_option::<u32>(&attrs.get(ATTR_VER))?; // FIXME
    let changeset = parse_option::<u64>(&attrs.get(ATTR_CHANGE)).ok();
    let user_id = parse_option::<u64>(&attrs.get(ATTR_USERID)).ok();
    let user_name = attrs.get(ATTR_USERNAME).cloned();
    let timestamp = attrs.get(ATTR_TIME).cloned();
    let visible = parse_option::<bool>(&attrs.get(ATTR_VISIBLE)).unwrap_or(true);
    Ok((
        id_num,
        Metadata {
            version,
            changeset,
            user_id,
            user_name,
            timestamp,
            visible,
        },
    ))
}

fn get_node_ref(attrs: &TagMap) -> Result<i64, Error> {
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

fn get_member(attrs: &TagMap) -> Result<(String, FeatureId), Error> {
    let t = attrs.get(ATTR_TYPE);
    let id = attrs.get(ATTR_REF);
    let role = attrs.get(ATTR_ROLE);
    let (Some(t), Some(id), Some(role)) = (t, id, role) else {
        return Err(XmlParseError(format!(
            "tag <{}> missing attribute(s)",
            ELEM_MEMBER
        )));
    };
    let t = match t.as_str() {
        ELEM_NODE => FeatureType::Node,
        ELEM_WAY => FeatureType::Way,
        ELEM_RELATION => FeatureType::Relation,
        _ => {
            return Err(XmlParseError(format!(
                "<{}> has unrecognized type: {}",
                ELEM_MEMBER, t
            )));
        }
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
    Ok((role.clone(), FeatureId { ftype: t, val: id }))
}

fn get_kv(attrs: &TagMap) -> Result<(String, String), Error> {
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
    Ok((key.clone(), val.clone()))
}

fn attrs_to_map(attrs: Vec<OwnedAttribute>) -> TagMap {
    let mut attr_map = TagMap::new();
    for attr in attrs {
        attr_map.insert(attr.name.local_name, attr.value);
    }
    attr_map
}

fn parse_option<T: FromStr>(opt: &Option<&String>) -> Result<T, Error> {
    match opt {
        Some(str) => match str.parse::<T>() {
            Ok(val) => Ok(val),
            Err(_) => Err(XmlParseError(String::from("failed to parse attribute"))),
        },
        None => Err(XmlParseError(String::from("missing attribute"))),
    }
}
