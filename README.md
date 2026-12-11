# osm-data

`osm-data` is a library for handling OpenStreetMap data. The fundamental types are `Node`, `Way` & `Relation`. Each of these contains `Metadata` and a `TagMap`. Nodes have an `I32LonLat` coordinate, ways have a list of node ids, and relations have a list of `Member`. 

`OsmString` enforces OSM's max string length of 255 UTF-8 characters, and `DataSet` holds a set of features and enables quick lookup using a `FeatureId`.

Nodes, ways & relations can all be converted into OGC simple features, which are provided by the [geo_types crate](https://crates.io/crates/geo_types).

Tests include parsing OSM XML from the OSM API.

## Features

- Create nodes, ways & relations
- Add / modify / delete tags
- Modify geometry
- Read/write OSM XML files
- Convert features to OGC types

### To do

- Enforce limit on nodes in a way
- Enforce limit on members in a relation
- Test read/write XML for incomplete features
- Read/write GeoJson files
- Write OSMChange XML files
- Query Overpass API
- Query OSM API
- OAuth2
- Create & upload changesets to OSM
- More API interaction

## Usage

```rust
let mut ds = DataSet::new();

ds.add_node(Node::new(1, (123_4567890, -10_1234567).try_into().unwrap()));
ds.add_node(Node::new(2, (123.4, -9.8).try_into().unwrap()));
ds.add_node(Node::new(3, I32LonLat::try_from_f64(123., -8.).unwrap()));

let way = Way::new(1, vec![1, 2, 3]);
let role = OsmString::try_from("some role").unwrap();
let relation = Relation::new(
    1,
    vec![
        Member::with_role(FeatureId::Node(1), role),
        Member::new(FeatureId::Node(2)),
        Member::new(FeatureId::Node(3)),
        Member::new(way.id()),
    ],
);
ds.add_way(way);
ds.add_relation(relation);

let result = ds.find_mut(FeatureId::Relation(1));
if let FeatureRefMut::Relation(rel) = result {
    let key = "key".try_into().unwrap();
    let val = "value".try_into().unwrap();
    rel.tags_mut().insert(key, val);
}
```

Build the library with `cargo build`

Run tests with `cargo test`

## License

This library is distributed under the [MIT license](./LICENSE).

OSM XML data in the test-data folder is subject to OpenStreetMap's ODbL. See [OSM's copyright page](https://www.openstreetmap.org/copyright) for details.
