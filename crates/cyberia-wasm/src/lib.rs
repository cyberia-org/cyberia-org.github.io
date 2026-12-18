use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn projects_json(category: &str) -> String {
    cyberia_core::projects_json(category)
}

#[wasm_bindgen]
pub fn services_json() -> String {
    cyberia_core::services_json()
}

#[wasm_bindgen]
pub fn org_name() -> String {
    cyberia_core::ORG_NAME.to_string()
}

#[wasm_bindgen]
pub fn project_count() -> usize {
    cyberia_core::project_count()
}
