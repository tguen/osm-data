use super::constants::*;
use crate::error::Error::{self, XmlParseError};
use crate::features::*;
use crate::i32_geometry::I32LonLat;
use crate::tags::*;

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::rc::Rc;
use std::str::FromStr;
use xml::reader::{EventReader, XmlEvent::*};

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
    let mut stack = vec![];
    let mut editing: Option<FeatureId> = None;

    let reader = EventReader::new(read);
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
                parse_start_element(data, &mut stack, &mut editing, name.local_name, &attr_map)?;
            }
            Ok(EndElement { name }) => {
                match name.local_name.as_str() {
                    E_OSM => {
                        stack.pop();
                        if !stack.is_empty() {
                            eprintln!("</{}>, expected empty stack", E_OSM);
                        }
                    }
                    E_NODE | E_WAY | E_RELATION => {
                        stack.pop();
                        editing = None;
                    }
                    E_BOUNDS | E_NOTE | E_META | E_MEMBER | E_WAYNODE | E_TAG => {}
                    _ => {
                        eprintln!("unexpected end of element <{}>", name.local_name);
                    }
                }
                // eprintln!("{:spaces$}/{name}", "", spaces = stack.len());
            }
            Ok(Characters { .. }) => {
                // FIXME
                eprintln!("{:spaces$}characters TODO", "", spaces = stack.len()); // TODO
            }
            Err(e) => {
                eprintln!("Error: {e}");
            }
            _ => {}
        }
    }
    Ok(())
}

fn parse_start_element(
    data: &mut DataSet,
    stack: &mut Vec<&str>,
    editing: &mut Option<FeatureId>,
    name: String,
    attr_map: &HashMap<String, String>,
) -> Result<(), Error> {
    if name.as_str() == E_OSM {
        if stack.is_empty() {
            stack.push(E_OSM);
        } else {
            return Err(XmlParseError(format!(
                "unexpected element <{0}> inside <{0}>",
                E_OSM
            )));
        }
        let Some(version) = attr_map.get(A_VER) else {
            return Err(XmlParseError(format!(
                "<{}> missing attribute {}",
                E_OSM, A_VER
            )));
        };
        if version.trim() != "0.6" {
            return Err(XmlParseError(format!(
                "unsupported OSM API version: {}",
                version
            )));
        }
        return Ok(());
    }
    match name.as_str() {
        E_NODE => {
            if editing.is_some() {
                return Err(XmlParseError(format!("unexpected element <{}>", E_NODE)));
            }
            let node = {
                let metadata = get_metadata(attr_map)?;
                let lon = parse_option::<f64>(&attr_map.get(A_LON))?;
                let lat = parse_option::<f64>(&attr_map.get(A_LAT))?;
                Node::from(metadata, TagMap::new(), I32LonLat::from_floats(lon, lat))
            };
            let id = node.metadata().id_num;
            data.nodes.insert(id, node);
            *editing = Some(FeatureId::Node(id));
            stack.push(E_NODE);
        }
        E_WAY => {
            if editing.is_some() {
                return Err(XmlParseError(format!("unexpected element <{}>", E_WAY)));
            }
            let way = {
                let metadata = get_metadata(attr_map)?;
                Way::from(metadata, TagMap::new(), vec![])
            };
            let id = way.metadata().id_num;
            data.ways.insert(id, way);
            *editing = Some(FeatureId::Way(id));
            stack.push(E_WAY);
        }
        E_RELATION => {
            if editing.is_some() {
                return Err(XmlParseError(format!(
                    "unexpected element <{}>",
                    E_RELATION
                )));
            }
            let rel = {
                let metadata = get_metadata(attr_map)?;
                Relation::from(metadata, TagMap::new(), vec![])
            };
            let id = rel.metadata().id_num;
            data.rels.insert(id, rel);
            *editing = Some(FeatureId::Relation(id));
            stack.push(E_RELATION);
        }
        E_WAYNODE => {
            let Some(feature_id) = editing else {
                return Err(XmlParseError(format!("unexpected element <{}>", E_WAYNODE)));
            };
            let (FeatureId::Way(id), true) = (feature_id, *stack.last().unwrap_or(&"") == E_WAY)
            else {
                // either feature_id is not a way or stack doesn't have way on top
                return Err(XmlParseError(format!(
                    "invalid state while parsing <{}>",
                    E_WAYNODE
                )));
            };
            let Some(way) = data.ways.get_mut(id) else {
                return Err(XmlParseError(format!(
                    "<{}> for missing {}",
                    E_WAYNODE, E_WAY
                )));
            };
            way.nodes.push(get_node_ref(attr_map)?);
        }
        E_MEMBER => {
            let Some(feature_id) = editing else {
                return Err(XmlParseError(format!("unexpected element <{}>", E_MEMBER)));
            };
            let (FeatureId::Relation(id), true) =
                (feature_id, *stack.last().unwrap_or(&"") == E_RELATION)
            else {
                // either feature_id is not a rel or stack doesn't have rel on top
                return Err(XmlParseError(format!(
                    "invalid state while parsing <{}>",
                    E_MEMBER
                )));
            };
            let Some(rel) = data.rels.get_mut(id) else {
                return Err(XmlParseError(format!(
                    "<{}> for missing {}",
                    E_MEMBER, E_RELATION
                )));
            };
            rel.members.push(get_member(attr_map)?);
        }
        E_TAG => {
            let stack_top = *stack.last().unwrap_or(&"");
            let Some(feature_id) = editing else {
                return Err(XmlParseError(format!("unexpected element <{}>", E_TAG)));
            };
            add_tag(data, stack_top, feature_id, attr_map)?;
        }
        E_BOUNDS | E_NOTE | E_META => {}
        _ => {
            eprintln!("unexpected element <{}>", name);
        }
    }
    Ok(())
}

/// Get feature metadata from attributes. Throw Error if id or version is missing.
fn get_metadata(attrs: &HashMap<String, String>) -> Result<Metadata, Error> {
    Ok(Metadata {
        id_num: parse_option::<i64>(&attrs.get(A_ID))?,
        version: parse_option::<u32>(&attrs.get(A_VER))?,
        changeset: parse_option::<u64>(&attrs.get(A_CHANGE)).ok(),
        user_id: parse_option::<u64>(&attrs.get(A_USERID)).ok(),
        user_name: attrs.get(A_USERNAME).cloned(),
        timestamp: attrs.get(A_TIME).cloned(),
        visible: parse_option::<bool>(&attrs.get(A_VISIBLE)).unwrap_or(true),
    })
}

fn get_node_ref(attrs: &HashMap<String, String>) -> Result<i64, Error> {
    let Some(node_id) = attrs.get(A_REF) else {
        return Err(XmlParseError(format!(
            "<{}> missing attribute: {}",
            E_WAYNODE, A_REF
        )));
    };
    let Ok(node_id) = node_id.parse::<i64>() else {
        return Err(XmlParseError(format!(
            "<{}> {}={}, expected i64",
            E_WAYNODE, A_REF, node_id
        )));
    };
    Ok(node_id)
}

fn get_member(attrs: &HashMap<String, String>) -> Result<Member, Error> {
    let t = attrs.get(A_TYPE);
    let id = attrs.get(A_REF);
    let role = attrs.get(A_ROLE);
    let (Some(t), Some(id), Some(role)) = (t, id, role) else {
        return Err(XmlParseError(format!(
            "tag <{}> missing attribute(s)",
            E_MEMBER
        )));
    };
    let id = match id.parse::<i64>() {
        Ok(val) => val,
        Err(_) => {
            return Err(XmlParseError(format!(
                "<{}> {}={}, expected i64",
                E_MEMBER, A_REF, id
            )));
        }
    };
    let feature_id = match t.as_str() {
        E_NODE => FeatureId::Node(id),
        E_WAY => FeatureId::Way(id),
        E_RELATION => FeatureId::Relation(id),
        _ => {
            return Err(XmlParseError(format!(
                "<{}> has unrecognized type: {}",
                E_MEMBER, t
            )));
        }
    };
    Ok(Member::from(feature_id, OsmString::from_str(role)?))
}

fn add_tag(
    data: &mut DataSet,
    stack_top: &str,
    feature_id: &FeatureId,
    attrs: &HashMap<String, String>,
) -> Result<(), Error> {
    let Some(key) = attrs.get(A_KEY) else {
        return Err(XmlParseError(format!("<{}> missing key attribute", E_TAG)));
    };
    let Some(val) = attrs.get(A_VAL) else {
        return Err(XmlParseError(format!(
            "<{}> missing value attribute for key: {}",
            E_TAG, key
        )));
    };
    let (key, val) = (OsmString::from_str(key)?, OsmString::from_str(val)?);

    fn get_feature<'a, T: Tagged>(
        stack_top: &str,
        expect: &str,
        map: &'a mut HashMap<i64, T>,
        id: &i64,
    ) -> Result<&'a mut T, Error> {
        if stack_top != expect {
            return Err(XmlParseError(format!(
                "invalid state while parsing <{}>",
                E_TAG
            )));
        }
        let Some(feature) = map.get_mut(id) else {
            return Err(XmlParseError(format!("<{}> for missing {}", E_TAG, expect)));
        };
        Ok(feature)
    }

    let feature: &mut dyn Tagged = match feature_id {
        FeatureId::Node(id) => get_feature(stack_top, E_NODE, &mut data.nodes, id)?,
        FeatureId::Way(id) => get_feature(stack_top, E_WAY, &mut data.ways, id)?,
        FeatureId::Relation(id) => get_feature(stack_top, E_RELATION, &mut data.rels, id)?,
    };
    feature.tags_mut().insert(key, val);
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
    out.write_all(format!("<{}>\n", E_OSM).as_bytes())?;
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
    out.write_all(format!("</{}>", E_OSM).as_bytes())?;
    Ok(())
}

fn attr_to_string(key: &str, val: &String) -> String {
    format!(" {}=\"{}\"", key, val)
}

fn metadata_attrs(metadata: &Metadata) -> String {
    let mut attrs = attr_to_string(A_ID, &metadata.id_num.to_string());
    attrs += attr_to_string(A_VER, &metadata.version.to_string()).as_str();
    if let Some(val) = &metadata.changeset {
        attrs += attr_to_string(A_CHANGE, &val.to_string()).as_str();
    }
    if let Some(val) = &metadata.timestamp {
        attrs += attr_to_string(A_TIME, &val.to_string()).as_str();
    }
    if let Some(val) = &metadata.user_id {
        attrs += attr_to_string(A_USERID, &val.to_string()).as_str();
    }
    if let Some(val) = &metadata.user_name {
        attrs += attr_to_string(A_USERNAME, &val.to_string()).as_str();
    }
    attrs
}

fn write_node(node: &Node, mut out: &mut dyn Write) -> Result<(), io::Error> {
    let mut attrs = metadata_attrs(node.metadata());
    let lon = (node.location.longitude as f64) / 1e7;
    let lat = (node.location.latitude as f64) / 1e7;
    attrs += attr_to_string(A_LON, &lon.to_string()).as_str();
    attrs += attr_to_string(A_LAT, &lat.to_string()).as_str();
    if node.tags().is_empty() {
        out.write_all(format!("<{}{}/>\n", E_NODE, attrs).as_bytes())?;
        return Ok(());
    }

    out.write_all(format!("<{}{}>\n", E_NODE, attrs).as_bytes())?;
    for (key, val) in node.tags() {
        write_tag(key, val, &mut out)?;
    }
    out.write_all(format!("</{}>\n", E_NODE).as_bytes())?;
    Ok(())
}

fn write_way(way: &Way, mut out: &mut dyn Write) -> Result<(), io::Error> {
    let attrs = metadata_attrs(way.metadata());
    out.write_all(format!("<{}{}>\n", E_WAY, attrs).as_bytes())?;
    for node_ref in &way.nodes {
        write_way_node(node_ref, &mut out)?;
    }
    for (key, val) in way.tags() {
        write_tag(key, val, &mut out)?;
    }
    out.write_all(format!("</{}>\n", E_WAY).as_bytes())?;
    Ok(())
}

fn write_relation(rel: &Relation, mut out: &mut dyn Write) -> Result<(), io::Error> {
    let attrs = metadata_attrs(rel.metadata());
    out.write_all(format!("<{}{}>\n", E_RELATION, attrs).as_bytes())?;
    for member in &rel.members {
        write_rel_member(member, out)?;
    }
    for (key, val) in rel.tags() {
        write_tag(key, val, &mut out)?;
    }
    out.write_all(format!("</{}>\n", E_RELATION).as_bytes())?;
    Ok(())
}

fn write_way_node(id_num: &i64, out: &mut dyn Write) -> Result<(), io::Error> {
    out.write_all(
        format!(
            " <{}{}/>\n",
            E_WAYNODE,
            attr_to_string(A_REF, &id_num.to_string())
        )
        .as_bytes(),
    )?;
    Ok(())
}

fn write_rel_member(member: &Member, out: &mut dyn Write) -> Result<(), io::Error> {
    let (type_str, id) = match member.feature_id {
        FeatureId::Node(id) => (E_NODE, id),
        FeatureId::Way(id) => (E_WAY, id),
        FeatureId::Relation(id) => (E_RELATION, id),
    };
    out.write_all(
        format!(
            " <{}{}{}{}/>\n",
            E_MEMBER,
            attr_to_string(A_TYPE, &type_str.to_string()),
            attr_to_string(A_REF, &id.to_string()),
            attr_to_string(A_ROLE, &member.role.to_string()),
        )
        .as_bytes(),
    )?;
    Ok(())
}

fn write_tag(key: &OsmString, val: &OsmString, out: &mut dyn Write) -> Result<(), io::Error> {
    out.write_all(
        format!(
            " <{}{}{}/>\n",
            E_TAG,
            attr_to_string(A_KEY, key.into()),
            attr_to_string(A_VAL, val.into()),
        )
        .as_bytes(),
    )?;
    Ok(())
}

//

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tags::Tagged;
    use std::fs::{self, File, OpenOptions};
    use std::io::BufReader;
    use std::path::Path;

    #[test]
    fn read_xml_file() {
        // https://www.openstreetmap.org/api/0.6/relation/186579
        let Ok(in_file) = File::open("test-data/pdx.osm") else {
            panic!("file not found");
        };
        let mut reader = BufReader::new(in_file);
        let data = match read_features_to_box(&mut reader) {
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
        assert!(rel.tags().len() == 22);
    }

    #[test]
    fn write_xml_file() {
        let out_dir = Path::new("test-output");
        if !out_dir.is_dir() && fs::create_dir(out_dir).is_err() {
            panic!("failed to create output directory");
        }
        let Ok(in_file) = File::open("test-data/pdx.osm") else {
            panic!("file not found");
        };
        let mut reader = BufReader::new(in_file);
        let data = match read_features_to_box(&mut reader) {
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
            .open(out_dir.join("write-xml.osm"));
        let Ok(mut out_file) = out_file else {
            panic!("failed to open file");
        };
        match write_xml(&data, &mut out_file) {
            Ok(_) => {}
            Err(e) => {
                eprintln!("{e}");
                panic!("write failure");
            }
        };
    }
}
