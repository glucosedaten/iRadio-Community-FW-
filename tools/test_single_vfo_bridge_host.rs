//! Host-only test wrapper. Build uv98_display for the host, then compile this
//! with --test and --extern uv98_display=<host rlib>. No board dependencies.
#![no_std]
#![forbid(unsafe_code)]
#[cfg(test)] extern crate std;
#[path = "../crates/handheld-ui/src/meter.rs"]
mod meter;
#[path = "../crates/handheld-ui/src/single_vfo.rs"]
mod single_vfo;
#[path = "../crates/handheld-ui/src/single_vfo_bridge.rs"]
mod single_vfo_bridge;
