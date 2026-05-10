//! Thin wrappers over web-sys DOM access. Every other module routes through here.

use wasm_bindgen::JsCast;
use web_sys::{Document, Element, HtmlElement};

pub fn doc() -> Document {
    web_sys::window().unwrap().document().unwrap()
}

pub fn add_class(el: &HtmlElement, cls: &str) {
    let _ = el.class_list().add_1(cls);
}

pub fn remove_class(el: &HtmlElement, cls: &str) {
    let _ = el.class_list().remove_1(cls);
}

pub fn set_class(el: &HtmlElement, cls: &str, on: bool) {
    let _ = el.class_list().toggle_with_force(cls, on);
}

pub fn query_all(selector: &str) -> Vec<HtmlElement> {
    let mut v = Vec::new();
    if let Ok(list) = doc().query_selector_all(selector) {
        for i in 0..list.length() {
            if let Some(node) = list.get(i) {
                if let Ok(el) = node.dyn_into::<HtmlElement>() {
                    v.push(el);
                }
            }
        }
    }
    v
}

pub fn query_one_html(selector: &str) -> Option<HtmlElement> {
    doc()
        .query_selector(selector)
        .ok()
        .flatten()
        .and_then(|n| n.dyn_into::<HtmlElement>().ok())
}

/// Find a descendant `HtmlElement` matching `selector`, rooted at `parent`.
///
/// Replaces the verbose `parent.query_selector(sel).ok().flatten().and_then(...)`
/// chain that previously appeared ~15 times in `detail.rs`. Returning
/// `Option` so callers stay let-Some-friendly.
pub fn query_html(parent: &HtmlElement, selector: &str) -> Option<HtmlElement> {
    parent
        .query_selector(selector)
        .ok()
        .flatten()
        .and_then(|n| n.dyn_into::<HtmlElement>().ok())
}

pub fn set_text(parent: &HtmlElement, selector: &str, text: &str) {
    if let Some(el) = query_html(parent, selector) {
        el.set_text_content(Some(text));
    }
}

/// Toggle the HTML `hidden` attribute on `el`. `true` = visible
/// (attribute removed), `false` = hidden (attribute set to "").
pub fn show(el: &HtmlElement, visible: bool) {
    if visible {
        let _ = el.remove_attribute("hidden");
    } else {
        let _ = el.set_attribute("hidden", "");
    }
}

/// `show()` on a child found by selector, rooted at `parent`. No-op if the
/// selector doesn't resolve.
pub fn show_in(parent: &HtmlElement, selector: &str, visible: bool) {
    if let Some(el) = query_html(parent, selector) {
        show(&el, visible);
    }
}

/// Cast an `Element` (e.g., the return of `parent_element()`) to
/// `HtmlElement`. Most DOM APIs that return `Element` are upgradeable;
/// callers route through this so `dyn_into::<HtmlElement>` is centralized.
pub fn element_to_html(el: Element) -> Option<HtmlElement> {
    el.dyn_into::<HtmlElement>().ok()
}

pub fn make_element(tag: &str) -> Option<Element> {
    doc().create_element(tag).ok()
}
