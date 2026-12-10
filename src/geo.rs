use crate::{
    error::Error::{self, MissingFeatureError, OgcConvertError},
    features::*,
    i32_geometry::*,
    tags::*,
};
use geo::{
    Contains, Coord, Geometry, GeometryCollection, LineString, MultiPolygon, Point, Polygon,
    algorithm::orient::{Direction, Orient},
};

// NOTE: this file uses f64 coordinates, not i32 as in other files.

const K_TYPE: &str = "tag";
const V_MULTIPOLY: &str = "multipolygon";
const R_OUTER: &str = "outer";
const R_INNER: &str = "inner";

impl I32LonLat {
    /// Get a coordinate using f64 degrees of longitude and latitude.
    pub fn as_degree_coord(&self) -> Coord<f64> {
        Coord::from(self.to_floats())
    }
}

impl Node {
    /// Get a [Point] OGC geometry with a coordinate using f64 degrees of
    /// longitude and latitude.
    pub fn as_point(&self) -> Point {
        Point::from(self.location.to_floats())
    }

    /// Get a coordinate using f64 degrees of longitude and latitude.
    pub fn as_degree_coord(&self) -> Coord<f64> {
        Coord::from(self.location.to_floats())
    }
}

//

/// Attempt to convert a [Way] into a [LineString]. Returns an error if any nodes
/// it refers to are missing.
pub fn try_way_as_line_string(ds: &DataSet, way: &Way) -> Result<LineString, Error> {
    let coordinates = ds.map_all_nodes_for_way(way, |n| n.as_degree_coord())?;
    Ok(LineString::new(coordinates))
}

/// Attempt to convert a [Way] into a [Polygon]. Returns an error if any nodes
/// it refers to are missing, if there are less than 3 nodes, or if the first
/// and last nodes are different.
pub fn try_way_as_polygon(ds: &DataSet, way: &Way) -> Result<Polygon, Error> {
    if !way.is_closed() {
        return Err(OgcConvertError("way is not closed".into()));
    }
    let coordinates = ds.map_all_nodes_for_way(way, |n| n.as_degree_coord())?;
    let poly = Polygon::new(LineString::new(coordinates), vec![]);
    poly.orient(Direction::Default);
    Ok(poly)
}

/// Enables functions to produce either a [Polygon] or a [MultiPolygon].
#[derive(Clone, Debug, PartialEq)]
pub enum ToPolygonResult {
    Err(Error),
    Polygon(Polygon),
    MultiPolygon(MultiPolygon),
}
use ToPolygonResult as ToPoly;

/// Attempt to convert a [Relation] into a [Polygon] or [MultiPolygon].
/// Ignores ways with roles other than "outer" or "inner". Returns an error if
/// the `type`=`multipolygon` tag is not present, if non-way members exist, if
/// ways or their nodes are missing, or ways are out of order.
pub fn try_mp_relation_as_area(ds: &DataSet, rel: &Relation) -> ToPolygonResult {
    // require tag: type=multipolygon
    {
        let t = OsmString::try_from(K_TYPE).unwrap();
        let mp = OsmString::try_from(V_MULTIPOLY).unwrap();
        if !rel.tags().has_tag(&t, &mp) {
            return ToPoly::Err(OgcConvertError("missing tag: type=multipolygon".into()));
        }
    }
    let members = ds.get_members_for_relation(rel);

    // require only way members
    {
        let has_non_way = members
            .iter()
            .any(|member| !matches!(member.feature_ref, FeatureReference::Way(_)));
        if has_non_way {
            return ToPoly::Err(OgcConvertError("has non-way members".into()));
        }
    }
    let way_members = members
        .iter()
        .filter_map(|member| match member.feature_ref {
            FeatureReference::Way(way_ref) => Some((way_ref, &member.role)),
            _ => None,
        })
        .collect::<Vec<(&Way, &OsmString)>>();

    // get members with role = outer, merge into LineStrings
    let mut outer = match filter_ways_by_role(&way_members, R_OUTER) {
        Ok(ways) => match merge_ways_to_lines(ds, &ways) {
            Ok(geom) => geom,
            Err(e) => return ToPoly::Err(e),
        },
        Err(e) => return ToPoly::Err(e),
    };

    // get members with role = inner (may be empty), merge into LineStrings
    let mut inner = match filter_ways_by_role(&way_members, R_INNER) {
        Ok(ways) => {
            if ways.is_empty() {
                vec![]
            } else {
                match merge_ways_to_lines(ds, &ways) {
                    Ok(geom) => geom,
                    Err(e) => return ToPoly::Err(e),
                }
            }
        }
        Err(e) => return ToPoly::Err(e),
    };

    // build final geometry
    if outer.len() == 1 {
        let outer = outer.remove(0);
        let poly = Polygon::new(outer, inner);
        poly.orient(Direction::Default);
        ToPoly::Polygon(poly)
    } else {
        let mut polys = vec![];

        // match outer/inner rings
        for outer_line in outer {
            let mut poly = Polygon::new(outer_line, vec![]);
            let mut x = 0;
            while x < inner.len() {
                if poly.contains(&inner[x]) {
                    poly.interiors_push(inner.swap_remove(x));
                } else {
                    x += 1;
                }
            }
            poly.orient(Direction::Default);
            polys.push(poly);
        }

        let mpoly = MultiPolygon::new(polys);
        ToPoly::MultiPolygon(mpoly)
    }
}

fn filter_ways_by_role<'a>(
    way_members: &Vec<(&'a Way, &OsmString)>,
    role_filter: &str,
) -> Result<Vec<&'a Way>, Error> {
    if way_members.is_empty() {
        return Err(OgcConvertError("no way members".into()));
    }
    let Ok(role_filter) = OsmString::try_from(role_filter) else {
        return Err(OgcConvertError("role string is too long".into()));
    };

    // filter way members by role
    let ways = way_members
        .iter()
        .filter(|(_way_ref, role)| *role == &role_filter)
        .map(|(way_ref, _role)| *way_ref)
        .collect::<Vec<&Way>>();
    Ok(ways)
}

/// NOTE: This function does not allow incomplete geometry, i.e. all ways and
/// all nodes that they reference must exist in the dataset.
fn merge_ways_to_lines<'a>(ds: &'a DataSet, ways: &Vec<&'a Way>) -> Result<Vec<LineString>, Error> {
    if ways.is_empty() {
        return Err(OgcConvertError("no ways in list".into()));
    }
    let mut node_lists = vec![];
    for way in ways {
        node_lists.push(ds.get_all_nodes_for_way(way)?);
    }

    // merge
    let mut rings: Vec<LineString> = vec![];
    let mut ring: Vec<&Node> = vec![];
    for segment in node_lists.iter_mut() {
        if segment.is_empty() {
            return Err(OgcConvertError("empty segment".into()));
        }
        if ring.is_empty() {
            ring.append(segment);
        } else {
            let ring_l = ring.last().unwrap().metadata().id_num;
            let segment_f = segment.first().unwrap().metadata().id_num;
            let segment_l = segment.last().unwrap().metadata().id_num;
            if ring_l == segment_f {
                let add = segment[1..].to_vec();
                ring = [ring, add].concat();
            } else if ring_l == segment_l {
                let last = segment.len() - 1;
                let mut add = segment[..last].to_vec();
                add.reverse();
                ring = [ring, add].concat();
            }
        }
        let ring_f = ring.first().unwrap().metadata().id_num;
        let ring_l = ring.last().unwrap().metadata().id_num;
        if ring_f == ring_l {
            // eprintln!("completed ring");
            rings.push(LineString::new(
                ring.iter().map(|&n| n.as_degree_coord()).collect(),
            ));
            ring = vec![];
        }
    }
    if !ring.is_empty() {
        return Err(OgcConvertError("found unclosed ring".into()));
    }
    Ok(rings)
}

/// Attempt to convert a [Relation] into a [GeometryCollection]. Returns an
/// error if any members are missing or fail to convert into geometries.
pub fn try_rel_to_collection(ds: &DataSet, rel: &Relation) -> Result<GeometryCollection, Error> {
    let members = ds.get_members_for_relation(rel);
    let mut geom: Vec<Geometry> = vec![];
    for member in members {
        match member.feature_ref {
            FeatureReference::Missing(_) => return Err(MissingFeatureError),
            FeatureReference::Node(node) => {
                geom.push(Geometry::Point(node.as_point()));
            }
            FeatureReference::Way(way) => {
                let result = try_way_as_polygon(ds, way);
                match result {
                    Ok(poly) => {
                        geom.push(Geometry::Polygon(poly));
                    }
                    _ => {
                        let line = try_way_as_line_string(ds, way)?;
                        geom.push(Geometry::LineString(line));
                    }
                }
            }
            FeatureReference::Relation(rel) => {
                let result = try_mp_relation_as_area(ds, rel);
                match result {
                    ToPolygonResult::Polygon(poly) => {
                        geom.push(Geometry::Polygon(poly));
                    }
                    ToPolygonResult::MultiPolygon(mp) => {
                        geom.push(Geometry::MultiPolygon(mp));
                    }
                    _ => {
                        let gc = try_rel_to_collection(ds, rel)?;
                        geom.push(Geometry::GeometryCollection(gc));
                    }
                };
            }
        }
    }
    Ok(GeometryCollection::new_from(geom))
}

//

#[cfg(test)]
mod tests {
    use super::*;
    use geo::wkt;

    fn make_nodes(ds: &mut DataSet, node_data: &[(i64, (f64, f64))]) {
        for nd in node_data {
            let (id, (lon, lat)) = *nd;
            ds.nodes
                .insert(nd.0, Node::new(id, I32LonLat::from_floats(lon, lat)));
        }
    }

    fn make_ways(ds: &mut DataSet, way_data: &[(i64, &[i64])]) {
        for wd in way_data {
            let (id, nodes) = *wd;
            ds.ways.insert(wd.0, Way::new(id, nodes.to_vec()));
        }
    }

    #[test]
    fn way_to_line_string() {
        let mut ds = DataSet::default();
        make_nodes(
            &mut ds,
            &[
                (-1, (0., 0.)),
                (-2, (1., 2.)),
                (-3, (3., 2.)),
                (-4, (4., 5.)),
                (-5, (0., 10.)),
            ],
        );
        let way = Way::new(-1, vec![-1, -2, -3, -4, -5]);
        let line = match try_way_as_line_string(&ds, &way) {
            Ok(line) => line,
            Err(e) => {
                panic!("{}", e)
            }
        };
        assert_eq!(
            line,
            wkt! { LINESTRING(0. 0., 1. 2., 3. 2., 4. 5., 0. 10.) }
        );
    }

    #[test]
    fn way_to_polygon() {
        let mut ds = DataSet::default();
        make_nodes(
            &mut ds,
            &[
                (-1, (0., 0.)),
                (-2, (1., 2.)),
                (-3, (3., 2.)),
                (-4, (4., 5.)),
                (-5, (0., 10.)),
            ],
        );
        let way = Way::new(-1, vec![-1, -2, -3, -4, -5, -1]);
        let poly = match try_way_as_polygon(&ds, &way) {
            Ok(poly) => poly,
            Err(e) => {
                panic!("{}", e)
            }
        };
        assert_eq!(poly, wkt! { POLYGON((0. 0., 1. 2., 3. 2., 4. 5., 0. 10.)) });
    }

    #[test]
    fn rel_to_polygon() {
        let mut ds = DataSet::default();
        make_nodes(
            &mut ds,
            &[
                (-1, (0., 0.)),
                (-2, (1., 0.)),
                (-3, (1., 1.)),
                (-4, (0., 1.)),
            ],
        );
        make_ways(
            &mut ds,
            &[
                (-1, &[-1, -2]),
                (-2, &[-2, -3]),
                (-3, &[-3, -4]),
                (-4, &[-4, -1]),
            ],
        );

        let outer_role = OsmString::assert_from(R_OUTER);
        let mut mp = Relation::new(
            -1,
            vec![
                Member::from(FeatureId::Way(-1), outer_role.clone()),
                Member::from(FeatureId::Way(-2), outer_role.clone()),
                Member::from(FeatureId::Way(-3), outer_role.clone()),
                Member::from(FeatureId::Way(-4), outer_role.clone()),
            ],
        );
        mp.tags_mut().insert(
            OsmString::assert_from(K_TYPE),
            OsmString::assert_from(V_MULTIPOLY),
        );

        let poly = match dbg!(try_mp_relation_as_area(&ds, &mp)) {
            ToPolygonResult::Polygon(p) => p,
            ToPolygonResult::MultiPolygon(_) => {
                panic!("returned multipolygon")
            }
            ToPolygonResult::Err(e) => {
                panic!("{}", e)
            }
        };
        let expect = wkt! {
            POLYGON((0. 0., 1. 0., 1. 1., 0. 1., 0. 0.))
        };
        assert_eq!(poly, expect);
    }

    #[test]
    fn rel_to_polygon_with_inner() {
        let mut ds = DataSet::default();
        make_nodes(
            &mut ds,
            &[
                (-1, (-2., -2.)),
                (-2, (2., -2.)),
                (-3, (2., 2.)),
                (-4, (-2., 2.)),
                (-5, (-1., -1.)),
                (-6, (-1., 1.)),
                (-7, (1., 1.)),
                (-8, (1., -1.)),
            ],
        );
        make_ways(
            &mut ds,
            &[
                (-1, &[-1, -2, -3]),
                (-2, &[-3, -4, -1]),
                (-3, &[-5, -6]),
                (-4, &[-6, -7]),
                (-5, &[-7, -8]),
                (-6, &[-8, -5]),
            ],
        );

        let outer_role = OsmString::assert_from(R_OUTER);
        let inner_role = OsmString::assert_from(R_INNER);
        let mut mp = Relation::new(
            -1,
            vec![
                Member::from(FeatureId::Way(-1), outer_role.clone()),
                Member::from(FeatureId::Way(-2), outer_role.clone()),
                Member::from(FeatureId::Way(-3), inner_role.clone()),
                Member::from(FeatureId::Way(-4), inner_role.clone()),
                Member::from(FeatureId::Way(-5), inner_role.clone()),
                Member::from(FeatureId::Way(-6), inner_role.clone()),
            ],
        );
        mp.tags_mut().insert(
            OsmString::assert_from(K_TYPE),
            OsmString::assert_from(V_MULTIPOLY),
        );

        let poly = match dbg!(try_mp_relation_as_area(&ds, &mp)) {
            ToPolygonResult::Polygon(p) => p,
            ToPolygonResult::MultiPolygon(_) => {
                panic!("returned multipolygon")
            }
            ToPolygonResult::Err(e) => {
                panic!("{}", e)
            }
        };
        let expect = wkt! {
            POLYGON(
                (-2. -2., 2. -2., 2. 2., -2. 2., -2. -2.),
                (-1. -1., -1. 1., 1. 1., 1. -1., -1. -1.)
            )
        };
        assert_eq!(poly, expect);
    }

    #[test]
    fn rel_to_multipolygon() {
        let mut ds = DataSet::default();
        make_nodes(
            &mut ds,
            &[
                (1, (1., 0.)),
                (2, (4., 0.)),
                (3, (4., 3.)),
                (4, (1., 3.)),
                (5, (2., 1.)),
                (6, (2., 2.)),
                (7, (3., 2.)),
                (8, (3., 1.)),
                (9, (-1., 0.)),
                (10, (-4., 0.)),
                (11, (-4., 3.)),
                (12, (-1., 3.)),
                (13, (-2., 1.)),
                (14, (-2., 2.)),
                (15, (-3., 2.)),
                (16, (-3., 1.)),
            ],
        );
        make_ways(
            &mut ds,
            &[
                (1, &[1, 2, 3, 4, 1]),
                (2, &[5, 6, 7, 8, 5]),
                (3, &[9, 10, 11, 12, 9]),
                (4, &[13, 14, 15, 16, 13]),
            ],
        );

        let outer_role = OsmString::assert_from(R_OUTER);
        let inner_role = OsmString::assert_from(R_INNER);
        let mut rel = Relation::new(
            -1,
            vec![
                Member::from(FeatureId::Way(1), outer_role.clone()),
                Member::from(FeatureId::Way(2), inner_role.clone()),
                Member::from(FeatureId::Way(3), outer_role.clone()),
                Member::from(FeatureId::Way(4), inner_role.clone()),
            ],
        );
        rel.tags_mut().insert(
            OsmString::assert_from(K_TYPE),
            OsmString::assert_from(V_MULTIPOLY),
        );

        let mp = match dbg!(try_mp_relation_as_area(&ds, &rel)) {
            ToPolygonResult::Polygon(_) => {
                panic!("returned polygon")
            }
            ToPolygonResult::MultiPolygon(mp) => mp,
            ToPolygonResult::Err(e) => {
                panic!("{}", e)
            }
        };
        assert_ne!(
            mp,
            wkt! {
                MULTIPOLYGON((
                    (1. 0., 4. 0., 4. 3., 1. 3., 1. 0.)
                ), (
                    (-1. 0., -4. 0., -4. 3., -1. 3., -1. 0.)
                ))
            }
        );
        assert_eq!(
            mp,
            wkt! {
                MULTIPOLYGON((
                    (1. 0., 4. 0., 4. 3., 1. 3., 1. 0.),
                    (2. 1., 2. 2., 3. 2., 3. 1., 2. 1.)
                ), (
                    (-1. 0., -4. 0., -4. 3., -1. 3., -1. 0.),
                    (-2. 1., -2. 2., -3. 2., -3. 1., -2. 1.)
                ))
            }
        );
    }

    #[test]
    fn rel_to_geom_collection() {
        let mut ds = DataSet::default();
        make_nodes(
            &mut ds,
            &[
                (1, (-122.685, 45.511)), // w1
                (2, (-122.686, 45.512)), // w1
                (3, (-122.687, 45.513)), // w1
                (4, (-122.700, 45.500)), // w2: outer
                (5, (-122.720, 45.500)), // w2: outer
                (6, (-122.710, 45.520)), // w2: outer
                (7, (-122.705, 45.505)), // w3: inner
                (8, (-122.715, 45.505)), // w3: inner
                (9, (-122.707, 45.515)), // w3: inner
                (10, (-122.679, 45.518)),
            ],
        );
        make_ways(
            &mut ds,
            &[
                (1, &[1, 2, 3]),
                (2, &[4, 5, 6, 4]), // outer
                (3, &[7, 8, 9, 7]), // inner
            ],
        );

        let outer_role = OsmString::assert_from(R_OUTER);
        let inner_role = OsmString::assert_from(R_INNER);
        let mut mp_rel = Relation::new(
            1,
            vec![
                Member::from(FeatureId::Way(2), outer_role),
                Member::from(FeatureId::Way(3), inner_role),
            ],
        );
        mp_rel.tags_mut().insert(
            OsmString::assert_from(K_TYPE),
            OsmString::assert_from(V_MULTIPOLY),
        );
        ds.rels.insert(1, mp_rel);

        let coll_rel = Relation::new(
            2,
            vec![
                Member::without_role(FeatureId::Node(10)),
                Member::without_role(FeatureId::Way(1)),
                Member::without_role(FeatureId::Relation(1)),
            ],
        );

        let geom_coll = match try_rel_to_collection(&ds, &coll_rel) {
            Ok(gc) => gc,
            Err(e) => panic!("{}", e),
        };
        assert_eq!(
            dbg!(geom_coll),
            wkt! {
                GEOMETRYCOLLECTION(
                    POINT(-122.679 45.518),
                    LINESTRING(-122.685 45.511, -122.686 45.512, -122.687 45.513),
                    POLYGON(
                        (-122.700 45.500, -122.720 45.500, -122.710 45.520, -122.700 45.500),
                        (-122.705 45.505, -122.715 45.505, -122.707 45.515, -122.705 45.505)
                    )
                )
            }
        );
    }
}
