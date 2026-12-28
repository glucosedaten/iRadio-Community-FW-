use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    fs::write(out.join("memory.x"), include_bytes!("memory.x")).expect("copy memory.x");
    // The Stage0-only table has no device-specific handler aliases; all
    // documented active external vectors deliberately use DefaultHandler.
    fs::write(out.join("device.x"), b"/* Stage0 supplies its own interrupt table. */\nASSERT(SIZEOF(.vector_table) == 480, \"Unexpected Stage0 vector table size\");\n")
        .expect("write Stage0 device.x");
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=memory.x");
}
