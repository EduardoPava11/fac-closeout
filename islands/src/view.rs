//! Per-diagram viewBox state for zoom + pan, plus the math that drives them.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use web_sys::Element;

use crate::dom::{doc, query_all, query_one_html};

#[derive(Clone, Copy, Debug)]
pub struct ViewBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

#[derive(Clone, Copy, Debug)]
pub struct ViewState {
    pub initial: ViewBox,
    pub current: ViewBox,
}

#[derive(Clone, Debug)]
pub struct DragState {
    pub diagram_id: String,
    pub last_client_x: f64,
    pub last_client_y: f64,
    pub scale: f64,
}

pub type ZoomState = Rc<RefCell<HashMap<String, ViewState>>>;

pub fn parse_viewbox(s: &str) -> Option<ViewBox> {
    let parts: Vec<f64> = s
        .split_ascii_whitespace()
        .filter_map(|p| p.parse::<f64>().ok())
        .collect();
    if parts.len() != 4 {
        return None;
    }
    Some(ViewBox {
        x: parts[0],
        y: parts[1],
        w: parts[2],
        h: parts[3],
    })
}

pub fn format_viewbox(v: ViewBox) -> String {
    format!("{} {} {} {}", v.x, v.y, v.w, v.h)
}

pub fn init_zoom_state(state: &ZoomState) {
    let mut map = state.borrow_mut();
    for svg in query_all("svg.diagram") {
        let id = svg.get_attribute("data-diagram").unwrap_or_default();
        let vb = svg.get_attribute("viewBox").and_then(|s| parse_viewbox(&s));
        if let (false, Some(v)) = (id.is_empty(), vb) {
            map.insert(
                id,
                ViewState {
                    initial: v,
                    current: v,
                },
            );
        }
    }
}

pub fn apply_viewbox(diagram_id: &str, vs: ViewState) {
    if let Some(svg) = doc()
        .query_selector(&format!(r#"svg.diagram[data-diagram="{}"]"#, diagram_id))
        .ok()
        .flatten()
    {
        let _ = svg.set_attribute("viewBox", &format_viewbox(vs.current));
    }
    if let Some(readout) = query_one_html(".zoom-readout") {
        let pct = (vs.initial.w / vs.current.w * 100.0).round() as i32;
        readout.set_text_content(Some(&format!("{}%", pct)));
    }
}

pub fn active_diagram_id() -> Option<String> {
    query_one_html(".diagram-tab.is-active")
        .and_then(|t| t.dataset().get("tab"))
        .map(|tab| match tab.as_str() {
            "general" => "fac_general".to_string(),
            "inquiry" => "fac_inquiry".to_string(),
            other => other.to_string(),
        })
}

pub fn zoom_at(state: &ZoomState, factor: f64, focus_xy: Option<(f64, f64)>) {
    let Some(id) = active_diagram_id() else {
        return;
    };
    let mut map = state.borrow_mut();
    let Some(vs) = map.get_mut(&id) else { return };
    let cur = vs.current;
    let new_w = (cur.w * factor).max(40.0).min(vs.initial.w * 8.0);
    let new_h = (cur.h * factor).max(20.0).min(vs.initial.h * 8.0);
    let (fx, fy) = focus_xy.unwrap_or((cur.x + cur.w / 2.0, cur.y + cur.h / 2.0));
    let new_x = fx - (fx - cur.x) * (new_w / cur.w);
    let new_y = fy - (fy - cur.y) * (new_h / cur.h);
    vs.current = ViewBox {
        x: new_x,
        y: new_y,
        w: new_w,
        h: new_h,
    };
    let snapshot = *vs;
    drop(map);
    apply_viewbox(&id, snapshot);
}

pub fn fit_diagram(state: &ZoomState) {
    let Some(id) = active_diagram_id() else {
        return;
    };
    let mut map = state.borrow_mut();
    let Some(vs) = map.get_mut(&id) else { return };
    vs.current = vs.initial;
    let snapshot = *vs;
    drop(map);
    apply_viewbox(&id, snapshot);
}

pub fn pan_by(state: &ZoomState, diagram_id: &str, dx_svg: f64, dy_svg: f64) {
    let mut map = state.borrow_mut();
    let Some(vs) = map.get_mut(diagram_id) else {
        return;
    };
    vs.current.x -= dx_svg;
    vs.current.y -= dy_svg;
    let snapshot = *vs;
    drop(map);
    apply_viewbox(diagram_id, snapshot);
}

pub fn cursor_to_svg(
    svg: &Element,
    client_x: f64,
    client_y: f64,
    vb: ViewBox,
) -> Option<(f64, f64)> {
    let rect = svg.get_bounding_client_rect();
    let rx = rect.left();
    let ry = rect.top();
    let rw = rect.width();
    let rh = rect.height();
    if rw <= 0.0 || rh <= 0.0 {
        return None;
    }
    // The SVG uses preserveAspectRatio="xMinYMin meet": uniform scale, anchored top-left.
    let scale = (rw / vb.w).min(rh / vb.h);
    let x = (client_x - rx) / scale + vb.x;
    let y = (client_y - ry) / scale + vb.y;
    Some((x, y))
}
