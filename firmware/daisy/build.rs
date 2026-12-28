//! Chooses where the program lives, and puts the first patch into it.

use std::path::Path;
use std::{env, fs};

use rack_graph::Patch;
use rack_link::{ToCard, encode};

/// It plays by itself, so a new board makes sound without anything else connected.
const FIRST: &str = "../../patches/sequence.json";

fn main() {
    let out = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out);

    println!("cargo:rerun-if-changed={FIRST}");
    let patch: Patch = serde_json::from_str(&fs::read_to_string(FIRST).unwrap()).unwrap();
    // as the message that would bring it over the line
    fs::write(out.join("first.bin"), encode(&ToCard::Patch(patch))).unwrap();

    println!("cargo:rerun-if-changed=memory");
    let alone = env::var_os("CARGO_FEATURE_ALONE").is_some();
    let place = if alone { "memory/alone.x" } else { "memory/bootloader.x" };
    // it has to come before the memory.x of daisy-embassy
    fs::copy(place, out.join("memory.x")).unwrap();
    fs::copy("memory/common.x", out.join("common.x")).unwrap();
    println!("cargo:rustc-link-search={}", out.display());
}
