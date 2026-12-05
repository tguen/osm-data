/// A geographic coordinate comprised of longitude and latitude values.
///
/// As in OSM, these values are represented as i32 equal to degrees multiplied
/// by 10 million, which allows higher precision than f32.
///
/// Note that there are no bounds checks, but latitude should be in the -90 to 90
/// range, and longitude will generally be in the -180 to 180 range. The latter
/// is not guaranteed, features that span the antimeridian may be outside this
/// range.
#[derive(Clone, Copy, Debug)]
pub struct I32LonLat {
    pub longitude: i32,
    pub latitude: i32,
}

const COORD_SCALE_FACTOR: f64 = 1e7;

impl I32LonLat {
    /// Create an I32LonLat from a pair of i32 representing longitude and latitude
    pub fn from_ints(longitude: i32, latitude: i32) -> Self {
        I32LonLat {
            longitude,
            latitude,
        }
    }

    // FIXME check NaN etc.
    /// Create an I32LonLat from a pair of f64 representing longitude and latitude
    pub fn from_floats(longitude: f64, latitude: f64) -> Self {
        I32LonLat {
            longitude: (longitude * COORD_SCALE_FACTOR) as i32,
            latitude: (latitude * COORD_SCALE_FACTOR) as i32,
        }
    }

    /// Get this location as a tuple of f64 (longitude, latitude) values.
    pub fn to_floats(&self) -> (f64, f64) {
        let lon = self.longitude as f64 / COORD_SCALE_FACTOR;
        let lat = self.latitude as f64 / COORD_SCALE_FACTOR;
        (lon, lat)
    }
}
