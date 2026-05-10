//! Navigation: TOC clicks, TOC drawer open/close, scroll-spy, cited-by chips.

use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{HtmlElement, IntersectionObserver, IntersectionObserverInit};

use crate::data::DataLayer;
use crate::detail::{close_panel, flash_step, set_active_diagram_tab, set_active_section};
use crate::dom::{doc, query_all, query_one_html, set_class};

pub fn wire(data: Rc<DataLayer>, active_section: Rc<RefCell<String>>) {
    wire_toc_drawer();
    wire_toc_clicks(active_section.clone());
    wire_cited_by_chips(data.clone(), active_section.clone());
    wire_scrollspy(active_section, data);
}

// ---- TOC drawer (slide-in left overlay) ----

fn set_toc_open(open: bool) {
    if let Some(body) = doc().body() {
        set_class(&body, "toc-open", open);
    }
    if let Some(drawer) = doc().get_element_by_id("toc-drawer") {
        let _ = drawer.set_attribute("aria-hidden", if open { "false" } else { "true" });
    }
    if let Some(toggle) = doc().get_element_by_id("toc-toggle") {
        let _ = toggle.set_attribute("aria-expanded", if open { "true" } else { "false" });
    }
}

fn wire_toc_drawer() {
    if let Some(toggle) = query_one_html("#toc-toggle") {
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            let now_open = doc()
                .body()
                .map(|b| !b.class_list().contains("toc-open"))
                .unwrap_or(true);
            set_toc_open(now_open);
        });
        let _ = toggle.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    if let Some(close) = query_one_html(".toc-close") {
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| set_toc_open(false));
        let _ = close.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    if let Some(backdrop) = query_one_html("#toc-backdrop") {
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| set_toc_open(false));
        let _ = backdrop.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    if let Some(win) = web_sys::window() {
        let cb = Closure::<dyn FnMut(_)>::new(move |ev: web_sys::Event| {
            if let Ok(ke) = ev.dyn_into::<web_sys::KeyboardEvent>() {
                if ke.key() == "Escape" {
                    set_toc_open(false);
                }
            }
        });
        let _ = win.add_event_listener_with_callback("keydown", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    // Closing on TOC link click is wired in `wire_toc_clicks` below.
}

// ---- TOC link clicks ----

fn wire_toc_clicks(active_section: Rc<RefCell<String>>) {
    for link in query_all(".toc-link") {
        let anchor = link.dataset().get("anchor").unwrap_or_default();
        if anchor.is_empty() {
            continue;
        }
        let active_section = active_section.clone();
        let anchor_clone = anchor.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            *active_section.borrow_mut() = anchor_clone.clone();
            for l in query_all(".toc-link") {
                let a = l.dataset().get("anchor").unwrap_or_default();
                set_class(&l, "is-active", a == anchor_clone);
            }
            set_toc_open(false);
        });
        let _ = link.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

// ---- Cited-by chips (under each manual heading) ----

fn wire_cited_by_chips(data: Rc<DataLayer>, active_section: Rc<RefCell<String>>) {
    for chip in query_all(".cited-by-chip") {
        let step_id = chip.dataset().get("step-id").unwrap_or_default();
        let diagram = chip.dataset().get("diagram").unwrap_or_default();
        if step_id.is_empty() {
            continue;
        }
        let data = data.clone();
        let active_section = active_section.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            if !diagram.is_empty() {
                set_active_diagram_tab(&diagram);
            }
            close_panel();
            if let Some(g) = doc()
                .query_selector(&format!(r#"g.step[data-step-id="{}"]"#, step_id))
                .ok()
                .flatten()
                .and_then(|n| n.dyn_into::<HtmlElement>().ok())
            {
                let opts = web_sys::ScrollIntoViewOptions::new();
                opts.set_behavior(web_sys::ScrollBehavior::Smooth);
                opts.set_block(web_sys::ScrollLogicalPosition::Center);
                opts.set_inline(web_sys::ScrollLogicalPosition::Center);
                g.scroll_into_view_with_scroll_into_view_options(&opts);
                flash_step(&g);
            }
            if let Some(secs) = data.step_to_section.get(&step_id) {
                if let Some(first) = secs.first() {
                    *active_section.borrow_mut() = first.clone();
                }
            }
        });
        let _ = chip.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

// ---- Scroll-spy on the manual sections ----

fn wire_scrollspy(active_section: Rc<RefCell<String>>, data: Rc<DataLayer>) {
    let cb = Closure::<dyn FnMut(_, _)>::new(
        move |entries: js_sys::Array, _obs: IntersectionObserver| {
            let mut top_visible: Option<(f64, String)> = None;
            for i in 0..entries.length() {
                if let Ok(entry) = entries
                    .get(i)
                    .dyn_into::<web_sys::IntersectionObserverEntry>()
                {
                    if entry.is_intersecting() {
                        let rect = entry.bounding_client_rect();
                        let id = entry.target().id();
                        let top = rect.top();
                        match &top_visible {
                            Some((t, _)) if *t <= top => {}
                            _ => top_visible = Some((top, id)),
                        }
                    }
                }
            }
            if let Some((_, id)) = top_visible {
                if !id.is_empty() && *active_section.borrow() != id {
                    *active_section.borrow_mut() = id.clone();
                    set_active_section(&id, &data);
                }
            }
        },
    );
    let init = IntersectionObserverInit::new();
    init.set_root_margin("-80px 0px -60% 0px");
    init.set_threshold(&JsValue::from_f64(0.0));
    if let Ok(observer) = IntersectionObserver::new_with_options(cb.as_ref().unchecked_ref(), &init)
    {
        for sec in query_all(".manual-section") {
            observer.observe(&sec);
        }
        cb.forget();
        std::mem::forget(observer);
    } else {
        cb.forget();
    }
}
