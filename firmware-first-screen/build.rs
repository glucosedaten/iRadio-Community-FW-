use std::{env, fs, path::PathBuf};

fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    // Reuse the previously exercised *layout profile*, not the operational
    // diagnostic application. Keep the 4 KiB settings journal out of FLASH.
    fs::write(out.join("memory.x"), include_bytes!("../firmware-diagnostic/memory.x"))
        .expect("copy diagnostic reference layout");
    fs::write(out.join("device.x"), b"ASSERT(SIZEOF(.vector_table) == 480, \"Unexpected first-screen vector table size\");\n")
        .expect("write vector size guard");
    println!("cargo:rustc-link-search={}", out.display());
    println!("cargo:rerun-if-changed=../firmware-diagnostic/memory.x");
}
