//! Diagram zoom + pan: button toolbar, wheel zoom, click-drag pan.

use std::cell::RefCell;
use std::rc::Rc;
use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use crate::dom::{add_class, doc, query_all, remove_class};
use crate::view::{
    active_diagram_id, apply_viewbox, cursor_to_svg, fit_diagram, pan_by, zoom_at, DragState,
    ZoomState,
};

pub fn wire(state: ZoomState) {
    wire_buttons(state.clone());
    wire_wheel(state.clone());
    wire_drag(state);
}

fn wire_buttons(state: ZoomState) {
    for btn in query_all(".zoom-btn") {
        let action = btn.dataset().get("zoom-action").unwrap_or_default();
        if action.is_empty() {
            continue;
        }
        let state = state.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| match action.as_str() {
            "in" => zoom_at(&state, 0.83, None),
            "out" => zoom_at(&state, 1.2, None),
            "fit" | "reset" => fit_diagram(&state),
            _ => {}
        });
        let _ = btn.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
    // Initialise the readout for whichever diagram is currently active.
    if let Some(id) = active_diagram_id() {
        if let Some(vs) = state.borrow().get(&id).copied() {
            apply_viewbox(&id, vs);
        }
    }
}

fn wire_wheel(state: ZoomState) {
    for frame in query_all(".diagram-frame") {
        let state = state.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |ev: web_sys::Event| {
            let Ok(we) = ev.dyn_into::<web_sys::WheelEvent>() else {
                return;
            };
            we.prevent_default();
            let target_diagram = {
                let tab_id = we
                    .current_target()
                    .and_then(|t| t.dyn_into::<HtmlElement>().ok())
                    .and_then(|e| e.dataset().get("tab"))
                    .unwrap_or_default();
                match tab_id.as_str() {
                    "general" => "fac_general".to_string(),
                    "inquiry" => "fac_inquiry".to_string(),
                    _ => return,
                }
            };
            let svg = match doc()
                .query_selector(&format!(
                    r#"svg.diagram[data-diagram="{}"]"#,
                    target_diagram
                ))
                .ok()
                .flatten()
            {
                Some(s) => s,
                None => return,
            };
            let cur = state.borrow().get(&target_diagram).copied();
            let Some(vs) = cur else { return };
            let focus = cursor_to_svg(&svg, we.client_x() as f64, we.client_y() as f64, vs.current);
            let delta = we.delta_y();
            let factor = if delta < 0.0 { 0.9 } else { 1.1 };
            zoom_at(&state, factor, focus);
        });
        let opts = web_sys::AddEventListenerOptions::new();
        opts.set_passive(false);
        let _ = frame.add_event_listener_with_callback_and_add_event_listener_options(
            "wheel",
            cb.as_ref().unchecked_ref(),
            &opts,
        );
        cb.forget();
    }
}

fn wire_drag(state: ZoomState) {
    let dragging: Rc<RefCell<Option<DragState>>> = Rc::new(RefCell::new(None));

    for frame in query_all(".diagram-frame") {
        let state = state.clone();
        let dragging = dragging.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |ev: web_sys::Event| {
            let Ok(me) = ev.dyn_into::<web_sys::MouseEvent>() else {
                return;
            };
            // Ignore drags initiated on a clickable element (step or edge).
            if let Some(t) = me.target() {
                if let Ok(el) = t.dyn_into::<Element>() {
                    if el.closest("g.step").ok().flatten().is_some()
                        || el.closest("g.edge-hit").ok().flatten().is_some()
                    {
                        return;
                    }
                }
            }
            let frame_el = me
                .current_target()
                .and_then(|t| t.dyn_into::<HtmlElement>().ok());
            let tab_id = frame_el
                .as_ref()
                .and_then(|e| e.dataset().get("tab"))
                .unwrap_or_default();
            let diagram_id = match tab_id.as_str() {
                "general" => "fac_general".to_string(),
                "inquiry" => "fac_inquiry".to_string(),
                _ => return,
            };
            let svg = match doc()
                .query_selector(&format!(r#"svg.diagram[data-diagram="{}"]"#, diagram_id))
                .ok()
                .flatten()
            {
                Some(s) => s,
                None => return,
            };
            let rect = svg.get_bounding_client_rect();
            let cur = state.borrow().get(&diagram_id).copied();
            let Some(vs) = cur else { return };
            let scale = (rect.width() / vs.current.w).min(rect.height() / vs.current.h);
            *dragging.borrow_mut() = Some(DragState {
                diagram_id,
                last_client_x: me.client_x() as f64,
                last_client_y: me.client_y() as f64,
                scale,
            });
            if let Some(f) = frame_el {
                add_class(&f, "is-panning");
            }
        });
        let _ = frame.add_event_listener_with_callback("mousedown", cb.as_ref().unchecked_ref());
        cb.forget();
    }

    // Document-level mousemove + mouseup so the drag follows the cursor.
    let state_mm = state.clone();
    let dragging_mm = dragging.clone();
    let cb_mm = Closure::<dyn FnMut(_)>::new(move |ev: web_sys::Event| {
        let Ok(me) = ev.dyn_into::<web_sys::MouseEvent>() else {
            return;
        };
        let active = dragging_mm.borrow().clone();
        let Some(active) = active else { return };
        let dx_screen = me.client_x() as f64 - active.last_client_x;
        let dy_screen = me.client_y() as f64 - active.last_client_y;
        if active.scale <= 0.0 {
            return;
        }
        let dx_svg = dx_screen / active.scale;
        let dy_svg = dy_screen / active.scale;
        pan_by(&state_mm, &active.diagram_id, dx_svg, dy_svg);
        if let Some(d) = dragging_mm.borrow_mut().as_mut() {
            d.last_client_x = me.client_x() as f64;
            d.last_client_y = me.client_y() as f64;
        }
    });
    if let Some(win) = web_sys::window() {
        let _ = win.add_event_listener_with_callback("mousemove", cb_mm.as_ref().unchecked_ref());
    }
    cb_mm.forget();

    let dragging_mu = dragging;
    let cb_mu = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
        if dragging_mu.borrow().is_some() {
            *dragging_mu.borrow_mut() = None;
            for f in query_all(".diagram-frame") {
                remove_class(&f, "is-panning");
            }
        }
    });
    if let Some(win) = web_sys::window() {
        let _ = win.add_event_listener_with_callback("mouseup", cb_mu.as_ref().unchecked_ref());
    }
    cb_mu.forget();
}
