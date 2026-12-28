//! Local pure host test entry point: rustc --edition=2021 --test tools/test_single_vfo_host.rs
//! No ARM firmware, driver, serial port, RF or storage code is linked.
#![no_std]
#![forbid(unsafe_code)]
#[cfg(test)] extern crate std;
#[path = "../crates/handheld-ui/src/meter.rs"]
mod meter;
#[path = "../crates/handheld-ui/src/single_vfo.rs"]
mod single_vfo;
