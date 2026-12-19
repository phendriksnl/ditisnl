//! Kaarttegels (PDOK BRT-achtergrondkaart, Web Mercator) en kleine geo-helpers.

use walkers::sources::{Attribution, TileSource};
use walkers::TileId;

/// PDOK BRT-achtergrondkaart (WMTS, EPSG:3857), variant `standaard` of `grijs`.
pub struct Brt(pub &'static str);

impl TileSource for Brt {
    fn tile_url(&self, t: TileId) -> String {
        format!(
            "https://service.pdok.nl/brt/achtergrondkaart/wmts/v2_0/{}/EPSG:3857/{}/{}/{}.png",
            self.0, t.zoom, t.x, t.y
        )
    }
    fn attribution(&self) -> Attribution {
        Attribution { text: "Kadaster / PDOK (BRT-Achtergrondkaart)", url: "https://www.pdok.nl/", logo_light: None, logo_dark: None }
    }
    fn max_zoom(&self) -> u8 {
        19
    }
}

pub fn urlencode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}
