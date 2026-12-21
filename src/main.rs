#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use frontend::egui_application::EguiApplication;

pub mod backend;
pub mod frontend;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    eframe::run_native(
        "Panel tool",
        eframe::NativeOptions::default(),
        Box::new(|cc| Ok(Box::new(EguiApplication::new(cc)))),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    wasm_bindgen_futures::spawn_local(async {
        let canvas = web_sys::window()
            .unwrap()
            .document()
            .unwrap()
            .get_element_by_id("canvas_id")
            .unwrap()
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .unwrap();

        eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|cc| Ok(Box::new(EguiApplication::new(cc)))),
            )
            .await
            .expect("Failed to start eframe");
    });
}
