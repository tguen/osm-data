use crate::error::Error;

/// A geographic coordinate comprised of longitude and latitude values.
///
/// As in OSM, these values are represented as i32 equal to degrees multiplied
/// by 1e7, which allows higher precision than f32.
/// Note that latitude must be in the -90 to 90 range. Longitude must be in the
/// range of i32 min/max divided by 1e7 (~214.7). It will generally be in the
/// -180 to 180 range, but may be outside e.g. for ways that span the
/// antimeridian.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LonLat {
    longitude: i32,
    latitude: i32,
}

impl LonLat {
    const F_TO_I_FACTOR: f64 = 1e7;

    /// Create an OSM Coordinate from a pair of i32 representing longitude and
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

    /// Create an OSM Coordinate from a pair of f64 representing longitude and
    /// latitude.
    pub fn try_from_f64(longitude: f64, latitude: f64) -> Result<Self, Error> {
        if latitude < -90. || latitude > 90. || !latitude.is_finite() {
            return Err(Error::LonLatBoundsError(format!(
                "latitude {} out of bounds",
                latitude
            )));
        }
        let lon_scaled = longitude * Self::F_TO_I_FACTOR;
        if !longitude.is_finite() || lon_scaled < i32::MIN as f64 || lon_scaled > i32::MAX as f64 {
            return Err(Error::LonLatBoundsError(format!(
                "longitude {} out of bounds",
                longitude
            )));
        }
        Ok(Self {
            longitude: lon_scaled as i32,
            latitude: (latitude * Self::F_TO_I_FACTOR) as i32,
        })
    }

    /// Get this location as a tuple of i32 (longitude, latitude) values in
    /// degrees * 1e7.
    pub fn to_ints(&self) -> (i32, i32) {
        (self.longitude, self.latitude)
    }

    /// Get this location as a tuple of f64 (longitude, latitude) values in
    /// degrees.
    pub fn to_floats(&self) -> (f64, f64) {
        let lon = self.longitude as f64 / Self::F_TO_I_FACTOR;
        let lat = self.latitude as f64 / Self::F_TO_I_FACTOR;
        (lon, lat)
    }
}

impl TryFrom<(i32, i32)> for LonLat {
    type Error = crate::error::Error;

    fn try_from((lon, lat): (i32, i32)) -> Result<Self, Self::Error> {
        Self::try_from_i32(lon, lat)
    }
}

impl TryFrom<(f64, f64)> for LonLat {
    type Error = crate::error::Error;

    fn try_from((lon, lat): (f64, f64)) -> Result<Self, Self::Error> {
        Self::try_from_f64(lon, lat)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn int_bounds() {
        assert!(LonLat::try_from_i32(0, 90_0000001).is_err());
        assert!(LonLat::try_from_i32(0, -90_0000001).is_err());
        assert!(LonLat::try_from((0, 90_0000001)).is_err());
        assert!(LonLat::try_from((0, -90_0000001)).is_err());

        // ok
        assert!(LonLat::try_from_i32(0, 90_0000000).is_ok());
        assert!(LonLat::try_from_i32(0, -90_0000000).is_ok());
        assert!(LonLat::try_from((0, 90_0000000)).is_ok());
        assert!(LonLat::try_from((0, -90_0000000)).is_ok());

        assert_eq!(
            LonLat::try_from_i32(-123_0000000, 45_0000000).unwrap(),
            LonLat::try_from((
                (-123. * LonLat::F_TO_I_FACTOR) as i32,
                (45. * LonLat::F_TO_I_FACTOR) as i32
            ))
            .unwrap(),
        );
    }

    #[test]
    fn float_lon_bounds() {
        assert!(LonLat::try_from_f64(f64::NAN, 0.).is_err());
        assert!(LonLat::try_from_f64(f64::INFINITY, 0.).is_err());
        assert!(LonLat::try_from((f64::NAN, 0.)).is_err());
        assert!(LonLat::try_from((f64::INFINITY, 0.)).is_err());

        assert!(LonLat::try_from_f64(214.7483648, 0.).is_err());
        assert!(LonLat::try_from_f64(-214.7483649, 0.).is_err());
        assert!(LonLat::try_from((214.7483648, 0.)).is_err());
        assert!(LonLat::try_from((-214.7483649, 0.)).is_err());

        // ok
        assert!(LonLat::try_from_f64(214.7483647, 0.).is_ok());
        assert!(LonLat::try_from_f64(-214.7483648, 0.).is_ok());
        assert!(LonLat::try_from((214.7483647, 0.)).is_ok());
        assert!(LonLat::try_from((-214.7483648, 0.)).is_ok());
    }

    #[test]
    fn float_lat_bounds() {
        assert!(LonLat::try_from_f64(0., f64::NAN).is_err());
        assert!(LonLat::try_from_f64(0., f64::INFINITY).is_err());
        assert!(LonLat::try_from_f64(0., 90.0000001).is_err());
        assert!(LonLat::try_from((0., f64::NAN)).is_err());
        assert!(LonLat::try_from((0., f64::INFINITY)).is_err());
        assert!(LonLat::try_from((0., 90.0000001)).is_err());
    }
}
