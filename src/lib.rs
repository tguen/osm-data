pub mod error;
pub mod features;
pub mod osm_xml_reader;

#[cfg(test)]
mod tests {
    use crate::osm_xml_reader;
    use std::fs::File;

    #[test]
    fn load_xml() {
        // https://overpass-turbo.eu/?q=cmVsKDE4NjU3OSk7CiguXzs-O8SKCm91dCBtZXRhOw
        // FIXME use in-repo file
        let file = "/tmp/test.osm";
        let Ok(file) = File::open(file) else {
            panic!("file not found");
        };
        let data = match osm_xml_reader::read(&file) {
            Ok(data) => data,
            Err(e) => {
                eprintln!("{e}");
                panic!("parse failure");
            }
        };
        assert!(data.nodes.len() == 2528);
        assert!(data.ways.len() == 231);
        assert!(data.rels.len() == 1);
        assert!(data.rels[&186579].members.len() == 232);
    }
}
