//! Host-only independent reference stream for the linked ARM LCD test.
//! Writes 240x320 big-endian RGB565 pixels to stdout, not a firmware image.
#![allow(dead_code)]
#[path = "../crates/handheld-ui/src/meter.rs"]
mod meter;
#[path = "../crates/handheld-ui/src/single_vfo.rs"]
mod single_vfo;
use std::io::Write;
fn main() {
    let mut row = [0u16; single_vfo::WIDTH];
    let mut out = std::io::stdout().lock();
    for y in 0..single_vfo::HEIGHT {
        assert!(single_vfo::paint_row(single_vfo::View::preview(), y, &mut row));
        for pixel in row { out.write_all(&pixel.to_be_bytes()).unwrap(); }
    }
}
