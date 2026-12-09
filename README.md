# osm-data

`osm-data` is a library for handling OpenStreetMap data. The fundamental types are `Node`, `Way` & `Relation`. Each of these contains `Metadata` and a `TagMap`. Nodes have an `I32LonLat` coordinate, ways have a list of node ids, and relations have a list of `Member`. 

`OsmString` enforces OSM's max string length of 255 UTF-8 characters, and `DataSet` holds a set of features and enables quick lookup using a `FeatureId`.

Nodes, ways & relations can all be converted into standard OGC geometry types, which are provided by the [geo crate](https://crates.io/crates/geo).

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
let nodes = vec![
    Node::new(1, I32LonLat::from_ints(123_4567890, -10_1234567)),
    Node::new(2, I32LonLat::from_floats(123.4, -9.8)),
    Node::new(3, I32LonLat::from_floats(123., -8.)),
];
let way = Way::new(1, vec![1, 2, 3]);

let node_role = OsmString::try_from("node")?;
let relation = Relation::new(1, vec![
    Member::from(nodes[0].id(), node_role.clone()),
    Member::from(nodes[1].id(), node_role.clone()),
    Member::from(nodes[2].id(), node_role.clone()),
    Member::without_role(way.id()),
]);
```

Build the library with `cargo build`

Run tests with `cargo test`

## License

This library is distributed under the [MIT license](./LICENSE).

OSM XML data in the test-data folder is subject to OpenStreetMap's ODbL. See [OSM's copyright page](https://www.openstreetmap.org/copyright) for details.
