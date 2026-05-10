//! Walkthrough/Graph tab toggle in the right pane. Pure DOM toggle — the
//! graph SVG is inlined at build time, so there's nothing to lazy-load.

use wasm_bindgen::prelude::*;

use crate::dom::{add_class, query_all, remove_class, set_class};

pub fn wire() {
    for tab in query_all(".narrative-tab") {
        let target = tab.dataset().get("tab").unwrap_or_default();
        if target.is_empty() {
            continue;
        }
        let target_clone = target.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            activate_tab(&target_clone);
        });
        let _ = tab.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn activate_tab(target: &str) {
    for t in query_all(".narrative-tab") {
        let id = t.dataset().get("tab").unwrap_or_default();
        let active = id == target;
        set_class(&t, "is-active", active);
        let _ = t.set_attribute("aria-selected", if active { "true" } else { "false" });
    }
    for el in query_all("[data-tab=\"narrative\"], [data-tab=\"graph\"], [data-tab=\"process\"]") {
        if el.tag_name() == "BUTTON" {
            continue;
        }
        let id = el.dataset().get("tab").unwrap_or_default();
        if id == target {
            remove_class(&el, "hidden");
        } else {
            add_class(&el, "hidden");
        }
    }
}
