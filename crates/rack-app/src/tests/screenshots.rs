//! Pictures of the window, to look at: `cargo test -p rack-app screenshots -- --ignored`.

use eframe::egui::vec2;
use egui_kittest::Harness;

use crate::app::App;
use crate::link::Link;
use crate::theme;

#[test]
#[ignore = "needs a graphics driver"]
fn screenshots() {
    let folder = format!("{}/../../target/screenshots", env!("CARGO_MANIFEST_DIR"));
    std::fs::create_dir_all(&folder).unwrap();
    for name in ["empty", "poly", "sequence", "random", "space", "drums", "balcony"] {
        let (link, _blocks) = Link::new();
        let mut app = App::new(link);
        if name != "empty" {
            let patches = concat!(env!("CARGO_MANIFEST_DIR"), "/../../patches");
            app.open(format!("{patches}/{name}.json").into());
            assert_eq!(app.status, "");
        }
        let mut window = Harness::builder()
            .with_size(vec2(1280.0, 860.0))
            .with_context_setup(theme::apply)
            .wgpu()
            .build_ui_state(|ui, app: &mut App| app.show(ui), app);
        window.run();
        window.render().unwrap().save(format!("{folder}/{name}.png")).unwrap();
    }
}
