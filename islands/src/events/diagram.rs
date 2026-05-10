//! Diagram-related click events: step + edge → detail card; tab switch;
//! collapse panel; back button.

use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::Element;

use crate::data::DataLayer;
use crate::detail::{
    close_panel, set_active_diagram_tab, set_active_section, show_edge_detail, show_step_detail,
};
use crate::dom::{doc, query_all, query_one_html, set_class};

pub fn wire(data: Rc<DataLayer>, active_section: Rc<RefCell<String>>) {
    wire_step_clicks(data.clone(), active_section.clone());
    wire_fac_cell_clicks(data.clone(), active_section);
    wire_edge_clicks(data);
    wire_back_button();
    wire_tabs();
    wire_collapse();
}

/// Click handler for steps in the inlined drawio FAC General Process diagram.
/// Each `<g class="fac-cell" data-step="...">` jumps the manual pane to the
/// step's first cited section and pulses the cell briefly.
fn wire_fac_cell_clicks(data: Rc<DataLayer>, active_section: Rc<RefCell<String>>) {
    for g in query_all("g.fac-cell") {
        let id = g.dataset().get("step").unwrap_or_default();
        if id.is_empty() {
            continue;
        }
        let data = data.clone();
        let active_section = active_section.clone();
        let id_clone = id.clone();
        let g_clone = g.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            // Pulse the clicked cell briefly so the user has feedback even
            // when the manual jump scrolls them away from the diagram.
            set_class(&g_clone, "is-pulsing", true);
            let g_for_clear = g_clone.clone();
            let clear = Closure::<dyn FnMut()>::new(move || {
                set_class(&g_for_clear, "is-pulsing", false);
            });
            let _ = web_sys::window().and_then(|w| {
                w.set_timeout_with_callback_and_timeout_and_arguments_0(
                    clear.as_ref().unchecked_ref(),
                    1300,
                )
                .ok()
            });
            clear.forget();

            if let Some(meta) = data.step_meta.get(&id_clone) {
                if let Some(first) = meta.manual_refs.first() {
                    *active_section.borrow_mut() = first.anchor.clone();
                    set_active_section(&first.anchor, &data);
                    if let Some(target) = doc().get_element_by_id(&first.anchor) {
                        let opts = web_sys::ScrollIntoViewOptions::new();
                        opts.set_behavior(web_sys::ScrollBehavior::Smooth);
                        opts.set_block(web_sys::ScrollLogicalPosition::Start);
                        target.scroll_into_view_with_scroll_into_view_options(&opts);
                    }
                }
            }
        });
        let _ = g.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn wire_step_clicks(data: Rc<DataLayer>, active_section: Rc<RefCell<String>>) {
    for g in query_all("g.step") {
        let id = g.dataset().get("step-id").unwrap_or_default();
        if id.is_empty() {
            continue;
        }
        let data = data.clone();
        let active_section = active_section.clone();
        let id_clone = id.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            if let Some(meta) = data.step_meta.get(&id_clone) {
                show_step_detail(meta, &data);
                if let Some(first) = meta.manual_refs.first() {
                    *active_section.borrow_mut() = first.anchor.clone();
                    set_active_section(&first.anchor, &data);
                }
            }
        });
        let _ = g.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn wire_edge_clicks(data: Rc<DataLayer>) {
    for g in query_all("g.edge-hit") {
        let src = g.dataset().get("edge-source").unwrap_or_default();
        let tgt = g.dataset().get("edge-target").unwrap_or_default();
        if src.is_empty() || tgt.is_empty() {
            continue;
        }
        let data = data.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |ev: web_sys::Event| {
            ev.stop_propagation();
            let diagram = closest_diagram_id(ev.target());
            for em in &data.edge_meta {
                if em.source == src
                    && em.target == tgt
                    && (diagram.is_empty() || em.diagram == diagram)
                {
                    show_edge_detail(em, &data);
                    return;
                }
            }
        });
        let _ = g.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn closest_diagram_id(target: Option<web_sys::EventTarget>) -> String {
    let Some(t) = target else {
        return String::new();
    };
    let Ok(node) = t.dyn_into::<Element>() else {
        return String::new();
    };
    if let Ok(Some(svg)) = node.closest("svg.diagram") {
        return svg.get_attribute("data-diagram").unwrap_or_default();
    }
    String::new()
}

fn wire_back_button() {
    let Some(btn) = query_one_html(".detail-back") else {
        return;
    };
    let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
        close_panel();
    });
    let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
}

fn wire_tabs() {
    for tab in query_all(".diagram-tab") {
        let target = tab.dataset().get("tab").unwrap_or_default();
        if target.is_empty() {
            continue;
        }
        let target_clone = target.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            close_panel();
            set_active_diagram_tab(&target_clone);
        });
        let _ = tab.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn wire_collapse() {
    let Some(html) = query_one_html(".diagram-collapse") else {
        return;
    };
    let collapsed = Rc::new(RefCell::new(false));
    let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
        let mut c = collapsed.borrow_mut();
        *c = !*c;
        let now = *c;
        if let Some(pane) = doc().get_element_by_id("island-diagram-host") {
            set_class(
                &pane.dyn_into::<web_sys::HtmlElement>().unwrap(),
                "is-collapsed",
                now,
            );
        }
        if let Some(b) = query_one_html(".diagram-collapse") {
            b.set_text_content(Some(if now { "Expand" } else { "Collapse" }));
        }
    });
    let _ = html.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
    cb.forget();
}
