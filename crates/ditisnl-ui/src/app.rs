//! ditisnl-UI: kaart van Nederland met evenementen; klik om te plaatsen, aanmelden, en regio-/evenement-chat.

use std::sync::mpsc::{channel, Receiver, Sender};

use chrono::Local;
use ditisnl_model::{Evenement, LiveEvent, NieuwEvenement, Regio, CATEGORIEEN};
use egui::{Color32, RichText};
use serde::Deserialize;
use walkers::{lon_lat, HttpTiles, Map, MapMemory, Plugin, Position, Projector};

use crate::geo::{self, Brt};

/// Markerkleur per categorie.
pub fn categorie_kleur(c: &str) -> Color32 {
    match c {
        "cultuur" => Color32::from_rgb(180, 100, 220),
        "muziek" => Color32::from_rgb(230, 90, 160),
        "sport" => Color32::from_rgb(70, 170, 90),
        "markt" => Color32::from_rgb(230, 160, 40),
        "buurt" => Color32::from_rgb(60, 150, 230),
        _ => Color32::from_gray(150),
    }
}

enum Inbox {
    Evenementen(Result<Vec<Evenement>, String>),
    Regios(Result<Vec<Regio>, String>),
    Enkel(Result<Option<Evenement>, String>),
}

pub struct App {
    basis: String,
    tx: Sender<Inbox>,
    rx: Receiver<Inbox>,
    evenementen: Vec<Evenement>,
    regios: Vec<Regio>,
    geselecteerd: Option<String>,
    tegels: HttpTiles,
    kaart: MapMemory,
    plaats_modus: bool,
    nieuw: Option<NieuwEvenement>,
    live: Option<ewebsock::WsReceiver>,
    #[allow(dead_code)]
    live_tx: Option<ewebsock::WsSender>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, basis: Option<String>) -> Self {
        let basis = basis.unwrap_or_else(web_basis).trim_end_matches('/').to_string();
        cc.egui_ctx.all_styles_mut(|s| {
            s.visuals.widgets.noninteractive.fg_stroke.color = Color32::from_gray(235);
        });
        let (tx, rx) = channel();
        let mut kaart = MapMemory::default();
        let _ = kaart.set_zoom(7.0);
        let tegels = HttpTiles::new(Brt("standaard"), cc.egui_ctx.clone());
        let (live_tx, live) = verbind_live(&basis, &cc.egui_ctx);
        let mut app = Self {
            basis,
            tx,
            rx,
            evenementen: Vec::new(),
            regios: Vec::new(),
            geselecteerd: None,
            tegels,
            kaart,
            plaats_modus: false,
            nieuw: None,
            live: Some(live),
            live_tx: Some(live_tx),
        };
        app.haal::<Vec<Evenement>>(&cc.egui_ctx, "/api/evenementen", |r| Inbox::Evenementen(r));
        app.haal::<Vec<Regio>>(&cc.egui_ctx, "/api/regios", |r| Inbox::Regios(r));
        app
    }

    fn haal<T: for<'de> Deserialize<'de> + 'static>(&self, ctx: &egui::Context, pad: &str, maak: impl FnOnce(Result<T, String>) -> Inbox + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        ehttp::fetch(ehttp::Request::get(format!("{}{pad}", self.basis)), move |r| {
            let r = r.and_then(|r| if r.ok { r.json::<T>().map_err(|e| e.to_string()) } else { Err(format!("{} {}", r.status, r.status_text)) });
            let _ = tx.send(maak(r));
            ctx.request_repaint();
        });
    }

    fn post<T: for<'de> Deserialize<'de> + 'static>(&self, ctx: &egui::Context, pad: &str, body: String, maak: impl FnOnce(Result<T, String>) -> Inbox + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), ctx.clone());
        let mut req = ehttp::Request::post(format!("{}{pad}", self.basis), body.into_bytes());
        req.headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);
        ehttp::fetch(req, move |r| {
            let r = r.and_then(|r| if r.ok { r.json::<T>().map_err(|e| e.to_string()) } else { Err(format!("{} {}", r.status, r.status_text)) });
            let _ = tx.send(maak(r));
            ctx.request_repaint();
        });
    }

    fn verwerk(&mut self) {
        while let Ok(m) = self.rx.try_recv() {
            match m {
                Inbox::Evenementen(Ok(v)) => self.evenementen = v,
                Inbox::Regios(Ok(v)) => self.regios = v,
                Inbox::Enkel(Ok(Some(e))) => {
                    self.voeg_toe(e.clone());
                    self.geselecteerd = Some(e.id);
                }
                _ => {}
            }
        }
    }

    fn voeg_toe(&mut self, e: Evenement) {
        if let Some(bestaand) = self.evenementen.iter_mut().find(|x| x.id == e.id) {
            *bestaand = e;
        } else {
            self.evenementen.push(e);
        }
    }

    fn pomp_live(&mut self, ctx: &egui::Context) {
        let mut binnen = Vec::new();
        if let Some(live) = &self.live {
            while let Some(ev) = live.try_recv() {
                if let ewebsock::WsEvent::Message(ewebsock::WsMessage::Text(t)) = ev {
                    if let Ok(LiveEvent::Evenement { evenement }) = serde_json::from_str::<LiveEvent>(&t) {
                        binnen.push(evenement);
                    }
                }
            }
        }
        if !binnen.is_empty() {
            for e in binnen {
                self.voeg_toe(e);
            }
            ctx.request_repaint();
        }
    }

    fn kaart(&mut self, ui: &mut egui::Ui) {
        let punten: Vec<(Position, Color32, String)> =
            self.evenementen.iter().map(|e| (lon_lat(e.lon, e.lat), categorie_kleur(&e.categorie), e.id.clone())).collect();
        let mut klik = None;
        let mut plaats = None;
        let nl = lon_lat(5.29, 52.13);
        ui.add(
            Map::new(Some(&mut self.tegels), &mut self.kaart, nl)
                .with_plugin(Markers { punten, klik: &mut klik })
                .with_plugin(Plaatser { actief: self.plaats_modus, resultaat: &mut plaats }),
        );
        if let Some(id) = klik {
            self.geselecteerd = Some(id);
        }
        if let Some((lon, lat)) = plaats {
            self.plaats_modus = false;
            self.nieuw = Some(NieuwEvenement { lat, lon, categorie: "overig".into(), ..Default::default() });
        }
    }

    fn regio_room(&self, nummer: Option<u8>) -> Option<&str> {
        let n = nummer?;
        self.regios.iter().find(|r| r.nummer == n).map(|r| r.matrix_room.as_str())
    }
}

fn matrix_link(alias: &str) -> String {
    format!("https://matrix.to/#/{}", geo::urlencode(alias))
}

fn tijd_kort(rfc: &Option<String>) -> String {
    match rfc.as_deref().and_then(|s| chrono::DateTime::parse_from_rfc3339(s).ok()) {
        Some(t) => t.with_timezone(&Local).format("%d-%m %H:%M").to_string(),
        None => "—".into(),
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.verwerk();
        self.pomp_live(&ctx);

        egui::Panel::top("kop").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.heading(RichText::new("ditisnl").strong());
                ui.label(RichText::new("evenementen op de kaart van Nederland").weak());
                ui.separator();
                ui.toggle_value(&mut self.plaats_modus, "➕ Nieuw evenement");
                if self.plaats_modus {
                    ui.label(RichText::new("klik op de kaart om de plek te kiezen").color(Color32::from_rgb(230, 170, 40)));
                }
                ui.separator();
                ui.label(format!("{} evenementen", self.evenementen.len()));
            });
            ui.add_space(2.0);
        });

        // Formulier voor een nieuw evenement (na een klik op de kaart).
        if let Some(n) = &mut self.nieuw {
            let mut maak = false;
            let mut sluit = false;
            egui::Window::new("➕ Nieuw evenement").collapsible(false).show(ui.ctx(), |ui| {
                ui.label(format!("Plek: {:.4}, {:.4}", n.lat, n.lon));
                ui.add(egui::TextEdit::singleline(&mut n.titel).hint_text("titel").desired_width(280.0));
                ui.add(egui::TextEdit::multiline(&mut n.omschrijving).hint_text("omschrijving").desired_rows(2).desired_width(280.0));
                egui::ComboBox::from_label("categorie").selected_text(n.categorie.clone()).show_ui(ui, |ui| {
                    for (code, naam) in CATEGORIEEN {
                        ui.selectable_value(&mut n.categorie, code.to_string(), naam);
                    }
                });
                ui.horizontal(|ui| {
                    if ui.add_enabled(!n.titel.trim().is_empty(), egui::Button::new("Aanmaken")).clicked() {
                        maak = true;
                    }
                    if ui.button("Annuleren").clicked() {
                        sluit = true;
                    }
                });
            });
            if maak {
                let body = serde_json::to_string(n).unwrap_or_default();
                self.post::<Evenement>(&ctx, "/api/evenement", body, |r| Inbox::Enkel(r.map(Some)));
                self.nieuw = None;
            } else if sluit {
                self.nieuw = None;
            }
        }

        // Detailpaneel van het gekozen evenement.
        if let Some(id) = self.geselecteerd.clone() {
            if let Some(e) = self.evenementen.iter().find(|x| x.id == id).cloned() {
                egui::Panel::right("detail").resizable(true).default_size(320.0).show(ui, |ui| {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.heading(&e.titel);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("✕").clicked() {
                                self.geselecteerd = None;
                            }
                        });
                    });
                    ui.label(RichText::new(categorie_naam(&e.categorie)).color(categorie_kleur(&e.categorie)).strong());
                    if !e.omschrijving.is_empty() {
                        ui.add_space(4.0);
                        ui.label(&e.omschrijving);
                    }
                    ui.add_space(4.0);
                    ui.label(format!("🗓 {} – {}", tijd_kort(&e.begin), tijd_kort(&e.eind)));
                    ui.label(format!("✅ {} aanmeldingen", e.aanmeldingen));
                    ui.add_space(8.0);
                    if ui.button("Aanmelden").clicked() {
                        self.post::<Option<Evenement>>(&ctx, &format!("/api/evenement/{}/aanmelden", geo::urlencode(&e.id)), String::new(), Inbox::Enkel);
                    }
                    ui.add_space(6.0);
                    if let Some(room) = &e.matrix_room {
                        if ui.button("💬 Evenement-chat").clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(matrix_link(room)));
                        }
                    }
                    if let Some(room) = self.regio_room(e.regio) {
                        if ui.button("💬 Regio-chat").clicked() {
                            ctx.open_url(egui::OpenUrl::new_tab(matrix_link(room)));
                        }
                    }
                });
            } else {
                self.geselecteerd = None;
            }
        }

        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| self.kaart(ui));
    }
}

fn categorie_naam(code: &str) -> &str {
    CATEGORIEEN.iter().find(|(c, _)| *c == code).map(|(_, n)| *n).unwrap_or("Overig")
}

/// Markers; klik selecteert een evenement.
struct Markers<'a> {
    punten: Vec<(Position, Color32, String)>,
    klik: &'a mut Option<String>,
}
impl Plugin for Markers<'_> {
    fn run(self: Box<Self>, ui: &mut egui::Ui, response: &egui::Response, projector: &Projector, _: &walkers::MapMemory) {
        let painter = ui.painter();
        let muis = response.hover_pos();
        let mut beste: Option<(f32, String)> = None;
        for (pos, kleur, id) in &self.punten {
            let p = projector.project(*pos).to_pos2();
            painter.circle(p, 7.0, *kleur, egui::Stroke::new(1.5, Color32::BLACK));
            if let Some(m) = muis {
                let d = m.distance(p);
                if d < 12.0 && beste.as_ref().is_none_or(|(bd, _)| d < *bd) {
                    beste = Some((d, id.clone()));
                }
            }
        }
        if response.clicked() {
            if let Some((_, id)) = beste {
                *self.klik = Some(id);
            }
        }
    }
}

/// Vangt een klik op de kaart (in plaats-modus) en zet die om naar lon/lat.
struct Plaatser<'a> {
    actief: bool,
    resultaat: &'a mut Option<(f64, f64)>,
}
impl Plugin for Plaatser<'_> {
    fn run(self: Box<Self>, _ui: &mut egui::Ui, response: &egui::Response, projector: &Projector, _: &walkers::MapMemory) {
        if self.actief && response.clicked() {
            if let Some(p) = response.interact_pointer_pos() {
                let pos = projector.unproject(p.to_vec2());
                *self.resultaat = Some((pos.x(), pos.y()));
            }
        }
    }
}

fn web_basis() -> String {
    #[cfg(target_arch = "wasm32")]
    if let Some(o) = web_sys::window().and_then(|w| w.location().origin().ok()) {
        return o;
    }
    "http://127.0.0.1:8090".into()
}

fn verbind_live(basis: &str, ctx: &egui::Context) -> (ewebsock::WsSender, ewebsock::WsReceiver) {
    let url = format!("{}/api/live", basis.replacen("http", "ws", 1));
    let ctx = ctx.clone();
    ewebsock::connect_with_wakeup(url, ewebsock::Options::default(), move || ctx.request_repaint())
        .unwrap_or_else(|_| ewebsock::connect("ws://invalid", ewebsock::Options::default()).unwrap())
}
