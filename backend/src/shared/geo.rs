use std::f64::consts::PI;

/// Earth radius in meters as defined in TDD Section 6.1.
const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

/// Calculates Haversine distance in meters between two WGS84 coordinates.
pub fn haversine_distance_meters(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    let phi1 = lat1 * PI / 180.0;
    let phi2 = lat2 * PI / 180.0;
    let delta_phi = (lat2 - lat1) * PI / 180.0;
    let delta_lambda = (lng2 - lng1) * PI / 180.0;

    let sin_half_dphi = (delta_phi / 2.0).sin();
    let sin_half_dlambda = (delta_lambda / 2.0).sin();

    let a = sin_half_dphi * sin_half_dphi
        + phi1.cos() * phi2.cos() * sin_half_dlambda * sin_half_dlambda;
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    EARTH_RADIUS_METERS * c
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haversine_same_point_is_zero() {
        let d = haversine_distance_meters(-6.200000, 106.816666, -6.200000, 106.816666);
        assert!(d.abs() < 1e-6);
    }

    #[test]
    fn haversine_known_distance_approx() {
        // ~111.19 meters per 0.001 degree of latitude near equator
        let d = haversine_distance_meters(-6.200000, 106.816666, -6.201000, 106.816666);
        assert!((d - 111.19).abs() < 1.0, "got {d}");
    }
}
