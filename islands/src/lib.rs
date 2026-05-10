//! Interactive islands for the Closeout Manual site.
//!
//! Hydrates an already server-rendered page using `web-sys` for direct DOM
//! manipulation. Reads `<script type="application/json">` data layers,
//! attaches event handlers, applies filter/highlight/scroll-spy behavior,
//! and renders the per-element Detail card on click.
//! No virtual DOM; the static HTML is fully rendered server-side.

mod data;
mod detail;
mod dom;
mod events;
mod view;

use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn main() {
    console_error_panic_hook::set_once();
    web_sys::console::log_1(&"islands: main() entered".into());

    if let Some(body) = dom::doc().body() {
        let _ = body.set_attribute("data-islands-hydrated", "1");
    }

    let data = Rc::new(data::read_data());
    web_sys::console::log_1(
        &format!(
            "islands: data layer loaded: {} steps, {} edges, {} roles, {} process_refs",
            data.step_meta.len(),
            data.edge_meta.len(),
            data.audience_keeps.len(),
            data.process_refs.len(),
        )
        .into(),
    );

    let active_section = Rc::new(RefCell::new(String::new()));
    let zoom_state: view::ZoomState = Rc::new(RefCell::new(std::collections::HashMap::new()));
    view::init_zoom_state(&zoom_state);

    events::search::wire();
    events::role::wire(data.clone());
    events::diagram::wire(data.clone(), active_section.clone());
    events::navigation::wire(data, active_section);
    events::zoom::wire(zoom_state);
    events::narrative_tabs::wire();

    web_sys::console::log_1(&"islands: hydrated".into());
}
