//! The rack window.

mod action;
mod app;
mod cables;
mod files;
mod kinds;
mod knob;
mod layout;
mod link;
mod midi_menu;
mod module_view;
mod placing;
mod play_keys;
mod rack;
mod rack_view;
mod sending;
mod strip;
mod text;
mod theme;
mod toolbar;

#[cfg(test)]
mod tests;

use anyhow::{Result, anyhow};
use eframe::egui;
use rack_host::audio;

use app::App;

fn main() -> Result<()> {
    let path = std::env::args().nth(1);
    if path.as_deref().is_some_and(|path| path.starts_with('-')) {
        println!("usage: rack-app [PATCH.json]");
        return Ok(());
    }
    let (link, blocks) = link::Link::new();
    // it stops when it is dropped, so it stays until the window closes
    let _stream = audio::play(blocks)?;

    let viewport = egui::ViewportBuilder::default()
        .with_app_id("fw16-rack")
        .with_title("Rack")
        .with_inner_size([1280.0, 860.0]);
    let options = eframe::NativeOptions { viewport, ..Default::default() };
    eframe::run_native(
        "fw16-rack",
        options,
        Box::new(|context| {
            theme::apply(&context.egui_ctx);
            let mut app = App::new(link);
            app.connect_keyboard(&context.egui_ctx, None);
            if let Some(path) = path {
                app.open(path.into());
            }
            Ok(Box::new(app))
        }),
    )
    .map_err(|problem| anyhow!("cannot open the window: {problem}"))
}
