pub const KAABA: (f64, f64) = (21.4225, 39.8262);

/// Great-circle distance.
pub fn distance_km(a: (f64, f64), b: (f64, f64)) -> f64 {
    let (la1, lo1, la2, lo2) = (a.0.to_radians(), a.1.to_radians(), b.0.to_radians(), b.1.to_radians());
    let h = ((la2 - la1) / 2.0).sin().powi(2) + la1.cos() * la2.cos() * ((lo2 - lo1) / 2.0).sin().powi(2);
    2.0 * 6371.0088 * h.sqrt().asin()
}

/// "lat,lng" to four decimals, as the API is asked (SPEC §2).
pub fn query(lat: f64, lng: f64) -> String {
    format!("{lat:.4},{lng:.4}")
}

pub fn parse_query(q: &str) -> Option<(f64, f64)> {
    let (a, b) = q.split_once(',')?;
    let (lat, lng): (f64, f64) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    (lat.abs() <= 90.0 && lng.abs() <= 180.0).then_some((lat, lng))
}

/// The place to ask for after the device reports a position: `None` while it has not moved far
/// enough from the one in use.
pub fn moved(current: Option<&str>, lat: f64, lng: f64) -> Option<String> {
    match current.and_then(parse_query) {
        Some(was) if distance_km(was, (lat, lng)) <= crate::config::MOVE_REFETCH_KM => None,
        _ => Some(query(lat, lng)),
    }
}

/// "east-south-east" for 119.
pub fn compass_words(bearing: f64) -> &'static str {
    const WORDS: [&str; 16] = [
        "north", "north-north-east", "north-east", "east-north-east", "east", "east-south-east", "south-east",
        "south-south-east", "south", "south-south-west", "south-west", "west-south-west", "west",
        "west-north-west", "north-west", "north-north-west",
    ];
    WORDS[((bearing.rem_euclid(360.0) / 22.5).round() as usize) % 16]
}
