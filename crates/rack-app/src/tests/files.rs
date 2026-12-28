//! Opening and saving.

use std::path::PathBuf;

use eframe::egui::Key;
use egui_kittest::kittest::Queryable;

use super::bench::Bench;
use crate::files::Next;

/// A file name of its own for each test.
fn temporary(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rack-app-{}-{name}.json", std::process::id()))
}

fn example(name: &str) -> PathBuf {
    format!("{}/../../patches/{name}.json", env!("CARGO_MANIFEST_DIR")).into()
}

#[test]
fn a_patch_comes_back_from_its_file() {
    let path = temporary("round-trip");
    std::fs::copy(example("sequence"), &path).unwrap();
    let mut bench = Bench::new();
    bench.app().open(path.clone());
    bench.window.run();
    assert!(!bench.app().is_changed());
    assert!(bench.listen() > 0.0);

    let title = bench.at("VCO 2 title");
    bench.drag(title, title + eframe::egui::vec2(0.0, 360.0));
    assert!(bench.app().title().starts_with('•'));
    bench.window.key_press_modifiers(eframe::egui::Modifiers::COMMAND, Key::S);
    bench.window.run();
    assert!(!bench.app().is_changed(), "{}", bench.app().status);
    let saved = bench.app().rack.patch().clone();

    let mut other = Bench::new();
    other.app().open(path.clone());
    assert_eq!(*other.app().rack.patch(), saved);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_broken_file_leaves_the_patch_alone() {
    let path = temporary("broken");
    let mut bench = Bench::new();
    bench.add(&["VCO"]);
    for text in ["hello", r#"{"version":1,"modules":[{"id":0,"kind":"toaster"}],"cables":[]}"#] {
        std::fs::write(&path, text).unwrap();
        bench.app().open(path.clone());
        assert!(bench.app().status.starts_with("Cannot open"));
        assert_eq!(bench.app().rack.patch().modules.len(), 1);
    }
    std::fs::remove_file(path).unwrap();
}

#[test]
fn unsaved_changes_are_not_lost_silently() {
    let mut bench = Bench::new();
    bench.add(&["VCO"]);
    for (answer, left) in [("Cancel", 1), ("Discard", 0)] {
        bench.click("Patch");
        bench.click("New");
        assert_eq!(bench.app().files.asking, Some(Next::New));
        assert!(bench.window.query_by_label("Save the changes to this patch?").is_some());
        bench.click(answer);
        assert_eq!(bench.app().files.asking, None);
        assert_eq!(bench.app().rack.patch().modules.len(), left);
    }
    assert!(!bench.app().is_changed());
}
