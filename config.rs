//! cities-skylines-2-tool weights table (build 6r38-bdf281).

pub const BUILD: &str = "6r38-bdf281";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 1),
    ("misc", 3),
];

pub fn ranked(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// a5nc-4466
