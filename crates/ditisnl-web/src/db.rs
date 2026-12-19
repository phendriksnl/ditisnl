//! SurrealDB-opslag voor ditisnl (ns/db `ditisnl`, tabel `evenement`).

use anyhow::{Context, Result};
use ditisnl_model::{Evenement, NieuwEvenement};
use serde_json::{json, Value};
use surrealdb::engine::any::Any;
use surrealdb::Surreal;

pub type Db = Surreal<Any>;

const VELDEN: &str = "record::id(id) AS id, titel, omschrijving ?? '' AS omschrijving, lat, lon, \
    categorie ?? '' AS categorie, begin, eind, regio, postcode, matrix_room, organisator, \
    aanmeldingen ?? 0 AS aanmeldingen";

const SCHEMA: &str = r#"DEFINE TABLE IF NOT EXISTS evenement SCHEMALESS;
DEFINE FIELD IF NOT EXISTS titel ON evenement TYPE string;
DEFINE FIELD IF NOT EXISTS lat ON evenement TYPE float;
DEFINE FIELD IF NOT EXISTS lon ON evenement TYPE float;
DEFINE FIELD IF NOT EXISTS aanmeldingen ON evenement TYPE int DEFAULT 0;"#;

pub async fn verbind(url: &str, login: Option<(String, String)>) -> Result<Db> {
    let db = surrealdb::engine::any::connect(url).await.with_context(|| format!("surrealdb {url}"))?;
    if let Some((username, password)) = login {
        db.signin(surrealdb::opt::auth::Root { username, password }).await.context("surrealdb inloggen")?;
    }
    db.use_ns("ditisnl").use_db("ditisnl").await?;
    db.query(SCHEMA).await?.check()?;
    Ok(db)
}

fn een(rows: Vec<Value>) -> Option<Evenement> {
    rows.into_iter().next().and_then(|v| serde_json::from_value(v).ok())
}

pub async fn evenementen(db: &Db) -> Result<Vec<Evenement>> {
    let rows: Vec<Value> = db.query(format!("SELECT {VELDEN} FROM evenement ORDER BY begin")).await?.take(0)?;
    Ok(rows.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}

pub async fn evenement(db: &Db, id: &str) -> Result<Option<Evenement>> {
    let rows: Vec<Value> =
        db.query(format!("SELECT {VELDEN} FROM type::record('evenement', $id)")).bind(("id", id.to_string())).await?.take(0)?;
    Ok(een(rows))
}

pub async fn nieuw(db: &Db, n: NieuwEvenement) -> Result<Evenement> {
    // Veiligheidsregio uit lat/lon (punt-in-gebied, hergebruikt p2000-model) → regio-chat.
    let regio = p2000_model::grenzen::regio_op(n.lat, n.lon);
    let data = json!({
        "titel": n.titel, "omschrijving": n.omschrijving, "lat": n.lat, "lon": n.lon,
        "categorie": n.categorie, "begin": n.begin, "eind": n.eind,
        "organisator": n.organisator, "aanmeldingen": 0, "regio": regio,
    });
    let rows: Vec<Value> =
        db.query(format!("CREATE evenement CONTENT $d RETURN {VELDEN}")).bind(("d", data)).await?.take(0)?;
    een(rows).context("aanmaken mislukte")
}

pub async fn aanmelden(db: &Db, id: &str) -> Result<Option<Evenement>> {
    let rows: Vec<Value> = db
        .query(format!("UPDATE type::record('evenement', $id) SET aanmeldingen += 1 RETURN {VELDEN}"))
        .bind(("id", id.to_string()))
        .await?
        .take(0)?;
    Ok(een(rows))
}
