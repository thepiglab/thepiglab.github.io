//! The PIG Lab site's browser module.
//!
//! `field`, `herd` and `actor` are plain Rust (the simulated EEG sheet, the
//! herd that replaces it in pig mode, and the pig's behaviour) and build anywhere. `sheet` and `web` draw them in the browser
//! and only exist on wasm32.

pub mod actor;
pub mod field;
pub mod herd;

#[cfg(target_arch = "wasm32")]
mod sheet;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen::prelude::wasm_bindgen(start)]
pub fn start() {
    let _ = web::boot();
}
