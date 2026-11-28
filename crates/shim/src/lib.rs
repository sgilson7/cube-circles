//! tool_shim: holds one session of the core and forwards the page's calls.
//!
//! Builder requirement: the shim decides nothing. Each method is one call
//! into the core. `crates/core/tests/boundary.rs` fails if a branch, a loop or
//! the `?` operator appears here; if a feature seems to need one, the rule
//! belongs in the core.

use wasm_bindgen::prelude::*;

/// One running world and its two comparison runs (`tool_core::api::Session`).
#[wasm_bindgen]
pub struct Sim(tool_core::api::Session);

#[wasm_bindgen]
impl Sim {
    #[wasm_bindgen(constructor)]
    pub fn new(strings_json: &str, ui_json: &str, glossary_md: &str) -> Sim {
        Sim(tool_core::api::Session::open(strings_json, ui_json, glossary_md))
    }

    pub fn act(&mut self, name: &str, value: &str) -> String {
        self.0.act(name, value)
    }
}
