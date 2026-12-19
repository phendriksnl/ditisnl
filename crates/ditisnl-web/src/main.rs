//! ditisnl-web: kaart-API voor evenementen + regio-chat. actix-web + SurrealDB + live-WebSocket + egui/WASM.

mod db;

use std::time::Duration;

use actix_web::{get, middleware, post, web, App, HttpRequest, HttpResponse, HttpServer, Responder};
use clap::Parser;
use ditisnl_model::{LiveEvent, NieuwEvenement, Regio};
use futures_util::StreamExt;
use tokio::sync::broadcast;
use tracing::info;

#[derive(Parser)]
#[command(about = "ditisnl: evenementenkaart + regio-chat")]
struct Args {
    #[arg(long, env = "DITISNL_LISTEN", default_value = "0.0.0.0:8090")]
    listen: String,
    #[arg(long, env = "DITISNL_DB", default_value = "ws://127.0.0.1:8000")]
    db: String,
    #[arg(long, env = "DITISNL_DB_USER")]
    db_user: Option<String>,
    #[arg(long, env = "DITISNL_DB_PASS")]
    db_pass: Option<String>,
    #[arg(long, env = "DITISNL_STATIC", default_value = "dist/ditisnl")]
    static_dir: String,
    /// Matrix-homeserver voor de room-aliassen (bijv. "matrix.barfu.nl").
    #[arg(long, env = "DITISNL_HOMESERVER", default_value = "matrix.barfu.nl")]
    homeserver: String,
}

struct State {
    db: db::Db,
    live: broadcast::Sender<String>,
    homeserver: String,
}

fn fout(e: anyhow::Error) -> actix_web::Error {
    actix_web::error::ErrorInternalServerError(format!("{e:#}"))
}

#[get("/evenementen")]
async fn api_evenementen(st: web::Data<State>) -> actix_web::Result<impl Responder> {
    Ok(web::Json(db::evenementen(&st.db).await.map_err(fout)?))
}

#[get("/evenement/{id}")]
async fn api_evenement(st: web::Data<State>, id: web::Path<String>) -> actix_web::Result<impl Responder> {
    Ok(web::Json(db::evenement(&st.db, &id).await.map_err(fout)?))
}

#[post("/evenement")]
async fn api_nieuw(st: web::Data<State>, body: web::Json<NieuwEvenement>) -> actix_web::Result<impl Responder> {
    let ev = db::nieuw(&st.db, body.into_inner()).await.map_err(fout)?;
    let _ = st.live.send(serde_json::to_string(&LiveEvent::Evenement { evenement: ev.clone() }).unwrap_or_default());
    Ok(web::Json(ev))
}

#[post("/evenement/{id}/aanmelden")]
async fn api_aanmelden(st: web::Data<State>, id: web::Path<String>) -> actix_web::Result<impl Responder> {
    let ev = db::aanmelden(&st.db, &id).await.map_err(fout)?;
    if let Some(e) = &ev {
        let _ = st.live.send(serde_json::to_string(&LiveEvent::Evenement { evenement: e.clone() }).unwrap_or_default());
    }
    Ok(web::Json(ev))
}

#[get("/regios")]
async fn api_regios(st: web::Data<State>) -> impl Responder {
    let regios: Vec<Regio> = p2000_model::regio::alle()
        .map(|(n, naam)| Regio {
            nummer: n,
            naam: naam.to_string(),
            matrix_room: format!("#ditisnl-{}:{}", slug(naam), st.homeserver),
        })
        .collect();
    web::Json(regios)
}

fn slug(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>().trim_matches('-').replace("--", "-")
}

async fn api_live(req: HttpRequest, body: web::Payload, st: web::Data<State>) -> actix_web::Result<HttpResponse> {
    let (resp, mut session, mut inkomend) = actix_ws::handle(&req, body)?;
    let mut rx = st.live.subscribe();
    actix_web::rt::spawn(async move {
        if session.text(serde_json::to_string(&LiveEvent::Hallo).unwrap_or_default()).await.is_err() {
            return;
        }
        let mut ping = tokio::time::interval(Duration::from_secs(20));
        loop {
            tokio::select! {
                m = rx.recv() => match m {
                    Ok(t) => if session.text(t).await.is_err() { break },
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                },
                m = inkomend.next() => match m {
                    Some(Ok(actix_ws::Message::Ping(b))) => if session.pong(&b).await.is_err() { break },
                    Some(Ok(actix_ws::Message::Close(_))) | None | Some(Err(_)) => break,
                    Some(Ok(_)) => {}
                },
                _ = ping.tick() => if session.ping(b"").await.is_err() { break },
            }
        }
        let _ = session.close(None).await;
    });
    Ok(resp)
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().with_env_filter(std::env::var("RUST_LOG").unwrap_or_else(|_| "info,surrealdb=warn".into())).init();
    let args = Args::parse();
    let login = args.db_pass.clone().map(|p| (args.db_user.clone().unwrap_or_else(|| "root".into()), p));
    let db = db::verbind(&args.db, login).await?;
    info!("verbonden met SurrealDB {}", args.db);
    let (live, _) = broadcast::channel(256);
    let state = web::Data::new(State { db, live, homeserver: args.homeserver.clone() });
    let statisch = args.static_dir.clone();
    info!("ditisnl-web luistert op {}", args.listen);
    HttpServer::new(move || {
        App::new()
            .app_data(state.clone())
            .service(
                web::scope("/api")
                    .wrap(middleware::DefaultHeaders::new().add(("Access-Control-Allow-Origin", "*")))
                    .service(api_evenementen)
                    .service(api_evenement)
                    .service(api_nieuw)
                    .service(api_aanmelden)
                    .service(api_regios)
                    .route("/live", web::get().to(api_live)),
            )
            .service(actix_files::Files::new("/", &statisch).index_file("index.html"))
    })
    .bind(&args.listen)?
    .run()
    .await?;
    Ok(())
}
