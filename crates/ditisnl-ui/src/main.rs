//! Binaire entry voor de ditisnl-webapp (WebAssembly) en native ontwikkelen. App staat in de lib.

pub mod app;
pub mod geo;

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;
    console_error_panic_hook::set_once();
    eframe::WebLogger::init(log::LevelFilter::Info).ok();
    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window().and_then(|w| w.document()).expect("geen document");
        let canvas = document
            .get_element_by_id("ditisnl")
            .expect("canvas #ditisnl ontbreekt")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#ditisnl is geen canvas");
        let res = eframe::WebRunner::new()
            .start(canvas, eframe::WebOptions::default(), Box::new(|cc| Ok(Box::new(app::App::new(cc, None)))))
            .await;
        if let Some(el) = document.get_element_by_id("laden") {
            match res {
                Ok(()) => el.remove(),
                Err(e) => el.set_inner_html(&format!("<p>Starten mislukt: {e:?}</p>")),
            }
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    let basis = std::env::args().nth(1).unwrap_or_else(|| "http://127.0.0.1:8090".into());
    eframe::run_native(
        "ditisnl",
        eframe::NativeOptions::default(),
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, Some(basis))))),
    )
}
