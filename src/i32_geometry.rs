use crate::error::Error;

/// A geographic coordinate comprised of longitude and latitude values.
///
/// As in OSM, these values are represented as i32 equal to degrees multiplied
/// by 10 million, which allows higher precision than f32.
///
/// Note that there are no bounds checks, but latitude should be in the -90 to 90
/// range, and longitude will generally be in the -180 to 180 range. The latter
/// is not guaranteed, features that span the antimeridian may be outside this
/// range.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct I32LonLat {
    pub longitude: i32,
    pub latitude: i32,
}

const COORD_SCALE_FACTOR: f64 = 1e7;

impl I32LonLat {
    /// Create an I32LonLat from a pair of i32 representing longitude and
    /// latitude.
    ///
    /// NOTE: The arguments are not degrees, but degrees times 1e7.
    pub fn try_from_i32(longitude: i32, latitude: i32) -> Result<Self, Error> {
        if latitude < -90_0000000 || latitude > 90_0000000 {
            return Err(Error::LonLatBoundsError(format!(
                "latitude {} out of bounds",
                latitude
            )));
        }
        Ok(Self {
            longitude,
            latitude,
        })
    }

    /// Create an I32LonLat from a pair of f64 representing longitude and latitude
    pub fn try_from_f64(longitude: f64, latitude: f64) -> Result<Self, Error> {
        if latitude < -90. || latitude > 90. || !latitude.is_finite() {
            return Err(Error::LonLatBoundsError(format!(
                "latitude {} out of bounds",
                latitude
            )));
        }
        if !longitude.is_finite() {
            return Err(Error::LonLatBoundsError(format!(
                "longitude {} out of bounds",
                longitude
            )));
        }
        Ok(Self {
            longitude: (longitude * COORD_SCALE_FACTOR) as i32,
            latitude: (latitude * COORD_SCALE_FACTOR) as i32,
        })
    }

    /// Get this location as a tuple of f64 (longitude, latitude) values.
    pub fn to_floats(&self) -> (f64, f64) {
        let lon = self.longitude as f64 / COORD_SCALE_FACTOR;
        let lat = self.latitude as f64 / COORD_SCALE_FACTOR;
        (lon, lat)
    }
}

impl TryFrom<(i32, i32)> for I32LonLat {
    type Error = crate::error::Error;

    fn try_from((lon, lat): (i32, i32)) -> Result<Self, Self::Error> {
        Self::try_from_i32(lon, lat)
    }
}

impl TryFrom<(f64, f64)> for I32LonLat {
    type Error = crate::error::Error;

    fn try_from((lon, lat): (f64, f64)) -> Result<Self, Self::Error> {
        Self::try_from_f64(lon, lat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_oob() {
        assert!(I32LonLat::try_from_i32(0, 90_0000001).is_err());
        assert!(I32LonLat::try_from((0, 90_0000001)).is_err());

        assert_eq!(
            I32LonLat::try_from_i32(-123_0000000, 45_0000000).unwrap(),
            I32LonLat::try_from((-123_0000000, 45_0000000)).unwrap(),
        );
    }

    #[test]
    fn float_lon_oob() {
        assert!(I32LonLat::try_from_f64(f64::NAN, 0.).is_err());
        assert!(I32LonLat::try_from_f64(f64::INFINITY, 0.).is_err());
        assert!(I32LonLat::try_from((f64::NAN, 0.)).is_err());
        assert!(I32LonLat::try_from((f64::INFINITY, 0.)).is_err());

        // ok
        assert!(I32LonLat::try_from_f64(90.00001, 0.).is_ok());
        assert!(I32LonLat::try_from((90.00001, 0.)).is_ok());
    }

    #[test]
    fn float_lat_oob() {
        assert!(I32LonLat::try_from_f64(0., f64::NAN).is_err());
        assert!(I32LonLat::try_from_f64(0., f64::INFINITY).is_err());
        assert!(I32LonLat::try_from_f64(0., 90.0000001).is_err());
        assert!(I32LonLat::try_from((0., f64::NAN)).is_err());
        assert!(I32LonLat::try_from((0., f64::INFINITY)).is_err());
        assert!(I32LonLat::try_from((0., 90.0000001)).is_err());
    }
}
