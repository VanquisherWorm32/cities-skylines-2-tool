//! cities-skylines-2-tool weights table (build 6r38-bdf281).

pub const BUILD: &str = "6r38-bdf281";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 7),
    ("misc", 6),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zcgw-9474
