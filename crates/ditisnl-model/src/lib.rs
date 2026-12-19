//! Gedeelde typen voor **ditisnl**: evenementen op de kaart van Nederland, regio-chat (Matrix), lagen.
//! Geen platformafhankelijke deps, zodat dit ook naar `wasm32-unknown-unknown` compileert.

use serde::{Deserialize, Serialize};

/// Een evenement/activiteit op de kaart.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Evenement {
    /// Record-sleutel in SurrealDB (zonder `evenement:`).
    pub id: String,
    pub titel: String,
    #[serde(default)]
    pub omschrijving: String,
    pub lat: f64,
    pub lon: f64,
    /// Categorie-code (zie [`CATEGORIEEN`]).
    #[serde(default)]
    pub categorie: String,
    /// Begin/eind (RFC 3339), optioneel.
    #[serde(default)]
    pub begin: Option<String>,
    #[serde(default)]
    pub eind: Option<String>,
    /// Veiligheidsregio 1-25 (afgeleid uit lat/lon), optioneel.
    #[serde(default)]
    pub regio: Option<u8>,
    #[serde(default)]
    pub postcode: Option<String>,
    /// Matrix-room-alias of matrix.to-URL voor de evenement-chat.
    #[serde(default)]
    pub matrix_room: Option<String>,
    #[serde(default)]
    pub organisator: Option<String>,
    #[serde(default)]
    pub aanmeldingen: u32,
}

/// Invoer voor een nieuw evenement (vanuit de kaart/het formulier).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct NieuwEvenement {
    pub titel: String,
    #[serde(default)]
    pub omschrijving: String,
    pub lat: f64,
    pub lon: f64,
    #[serde(default)]
    pub categorie: String,
    #[serde(default)]
    pub begin: Option<String>,
    #[serde(default)]
    pub eind: Option<String>,
    #[serde(default)]
    pub organisator: Option<String>,
}

/// Categorieën (code, weergavenaam) — bepalen ook de markerkleur in de UI.
pub const CATEGORIEEN: [(&str, &str); 6] = [
    ("cultuur", "Cultuur"),
    ("muziek", "Muziek"),
    ("sport", "Sport"),
    ("markt", "Markt"),
    ("buurt", "Buurt"),
    ("overig", "Overig"),
];

/// Een regio met een eigen chat-room.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Regio {
    pub nummer: u8,
    pub naam: String,
    /// Matrix-room-alias (bijv. `#ditisnl-fryslan:homeserver`).
    pub matrix_room: String,
}

/// Live-updates over de WebSocket.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "soort")]
pub enum LiveEvent {
    Hallo,
    Evenement { evenement: Evenement },
    Verwijderd { id: String },
}
