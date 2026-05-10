//! TOC search input.

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlInputElement;

use crate::dom::{doc, query_all, remove_class, set_class};

pub fn wire() {
    let Some(el) = doc().get_element_by_id("search-input") else {
        return;
    };
    let Ok(input) = el.dyn_into::<HtmlInputElement>() else {
        return;
    };
    let cb = Closure::<dyn FnMut(_)>::new(move |ev: web_sys::Event| {
        if let Some(t) = ev.target() {
            if let Ok(i) = t.dyn_into::<HtmlInputElement>() {
                apply_search_filter(&i.value().to_lowercase());
            }
        }
    });
    let _ = input.add_event_listener_with_callback("input", cb.as_ref().unchecked_ref());
    cb.forget();
}

fn apply_search_filter(q: &str) {
    let toc_items = query_all(".toc-item");
    if q.is_empty() {
        for item in &toc_items {
            remove_class(item, "is-hidden");
        }
        return;
    }
    for item in &toc_items {
        let text = item.text_content().unwrap_or_default().to_lowercase();
        set_class(item, "is-hidden", !text.contains(q));
    }
}
