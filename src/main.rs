use wasm_bindgen::prelude::wasm_bindgen;

// Setup function to be called from JavaScript
#[wasm_bindgen(start)]
pub fn main() {
    // Optional: setup panic hook for better error messages
    #[cfg(feature = "console_error_panic_hook")]
    console_error_panic_hook::set_once();
}

