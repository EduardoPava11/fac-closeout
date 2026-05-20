//! Run the `layout-rs` Graphviz-`dot`-style layout algorithm over our
//! topology to compute step positions **and** non-overlapping edge
//! polylines. Build-time only; consumes the topology output of
//! `diagram_layout.rs` (drawio model parser) and feeds positions to
//! `diagram_render.rs`. Replaces the hand-rolled `orthogonal_path`
//! routing that couldn't see edges other than its own.
//!
//! See plan `polished-fluttering-nova.md` for the architectural
//! reasoning. The shipped site is unaffected — `layout-rs` runs in
//! `cargo run --bin build-site` and ships zero bytes into `dist/`.

use std::collections::HashMap;

use layout::core::base::Orientation;
use layout::core::format::{ClipHandle, RenderBackend};
use layout::core::geometry::Point;
use layout::core::style::StyleAttr;
use layout::std_shapes::shapes::{Arrow, Element, ShapeKind};
use layout::topo::layout::VisualGraph;

use crate::diagram_layout::DrawioGraph;
use crate::model::StepKind;

/// One step after layout. Coordinates are in the layout-rs output frame;
/// the renderer treats them as authoritative SVG coordinates.
#[derive(Clone, Debug)]
pub struct LaidOutStep {
    pub id: String,
    pub label: String,
    pub role: String,
    pub kind: StepKind,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// One edge after layout. `polyline` is a sequence of `(x, y)` waypoints
/// (≥ 2 points). For most edges this is a 4-point L or Z shape, but
/// `layout-rs` can produce richer polylines when edges curve around
/// other content — our renderer handles arbitrary polylines via
/// `path_label_anchor::for_polyline` and the polyline `compute_split_paths`.
#[derive(Clone, Debug)]
pub struct LaidOutEdge {
    pub source: String,
    pub target: String,
    pub condition: String, // "yes" / "no" / ""
    pub polyline: Vec<(f64, f64)>,
}

#[derive(Clone, Debug)]
pub struct LayoutResult {
    pub steps: Vec<LaidOutStep>,
    pub edges: Vec<LaidOutEdge>,
    pub viewbox: (f64, f64, f64, f64), // x, y, w, h — with margin
}

/// One captured arrow call: the polyline segments, the `properties`
/// string we set on the `Arrow` (encodes `edge:source->target`), and
/// the condition label text.
type CapturedArrow = (Vec<(Point, Point)>, Option<String>, String);

/// Capture backend for `layout-rs`. Records edge polylines (the only
/// thing we can't get from `vg.pos()` directly) and the geometry
/// bounding box. Everything else — rects, circles, text, lines — is
/// discarded; our own renderer will redraw all of it.
struct CaptureBackend {
    arrows: Vec<CapturedArrow>,
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

impl CaptureBackend {
    fn new() -> Self {
        Self {
            arrows: Vec::new(),
            min_x: f64::INFINITY,
            min_y: f64::INFINITY,
            max_x: f64::NEG_INFINITY,
            max_y: f64::NEG_INFINITY,
        }
    }

    fn track(&mut self, p: Point) {
        if p.x < self.min_x {
            self.min_x = p.x;
        }
        if p.y < self.min_y {
            self.min_y = p.y;
        }
        if p.x > self.max_x {
            self.max_x = p.x;
        }
        if p.y > self.max_y {
            self.max_y = p.y;
        }
    }
}

impl RenderBackend for CaptureBackend {
    fn draw_rect(
        &mut self,
        xy: Point,
        size: Point,
        _look: &StyleAttr,
        _properties: Option<String>,
        _clip: Option<ClipHandle>,
    ) {
        self.track(xy);
        self.track(Point::new(xy.x + size.x, xy.y + size.y));
    }

    fn draw_line(
        &mut self,
        _start: Point,
        _stop: Point,
        _look: &StyleAttr,
        _properties: Option<String>,
    ) {
        // No-op. Our renderer draws lines from the polylines captured by draw_arrow.
    }

    fn draw_circle(
        &mut self,
        xy: Point,
        size: Point,
        _look: &StyleAttr,
        _properties: Option<String>,
    ) {
        // layout-rs centres circles at xy; track the bounding rectangle.
        self.track(Point::new(xy.x - size.x / 2.0, xy.y - size.y / 2.0));
        self.track(Point::new(xy.x + size.x / 2.0, xy.y + size.y / 2.0));
    }

    fn draw_text(&mut self, _xy: Point, _text: &str, _look: &StyleAttr) {
        // No-op — labels come from our model, not the layout engine.
    }

    fn draw_arrow(
        &mut self,
        path: &[(Point, Point)],
        _dashed: bool,
        _head: (bool, bool),
        _look: &StyleAttr,
        properties: Option<String>,
        text: &str,
    ) {
        for (a, b) in path {
            self.track(*a);
            self.track(*b);
        }
        self.arrows
            .push((path.to_vec(), properties, text.to_string()));
    }

    fn create_clip(&mut self, _xy: Point, _size: Point, _rounded_px: usize) -> ClipHandle {
        0
    }
}

/// Build a `VisualGraph` from our topology, run the `dot`-style layout
/// algorithm, and return per-step positions + per-edge polylines. All
/// downstream rendering is done in `diagram_render.rs` using these
/// coordinates as authoritative.
pub fn compute_layout(graph: &DrawioGraph) -> LayoutResult {
    // ── Build the VisualGraph ───────────────────────────────────────
    // Orientation::TopToBottom matches the CCC → Warranty → FAC flow
    // direction of the manual. layout-rs treats this like `rankdir=TB`
    // in Graphviz.
    let mut vg = VisualGraph::new(Orientation::TopToBottom);

    let look = StyleAttr::simple();
    let step_size = Point::new(200.0, 64.0);

    // Tag each step with its semantic id via `properties` so we can
    // map captured arrows back to source/target. Node positions we
    // read straight off `vg.pos(handle)` after layout.
    let mut handles: HashMap<String, _> = HashMap::new();
    for step in &graph.steps {
        // layout-rs offers Box / Circle / DoubleCircle — no native
        // diamond. We use Circle for terminator nodes (matches dot's
        // convention) and Box for everything else; the renderer adds
        // the dashed border to decisions via CSS.
        let shape = match step.kind {
            StepKind::Terminator => ShapeKind::new_double_circle(&step.label),
            StepKind::Action | StepKind::Decision => ShapeKind::new_box(&step.label),
        };
        let prop = format!("step:{}", step.id);
        let elem = Element::create_with_properties(
            shape,
            look.clone(),
            Orientation::TopToBottom,
            step_size,
            prop,
        );
        let h = vg.add_node(elem);
        handles.insert(step.id.clone(), h);
    }

    // Edges carry their condition as the label text so the routing
    // algorithm can budget space for it; the properties string ties
    // each captured polyline back to its source→target pair.
    for edge in &graph.edges {
        let from = match handles.get(&edge.source) {
            Some(h) => *h,
            None => continue, // dangling edge — drop silently
        };
        let to = match handles.get(&edge.target) {
            Some(h) => *h,
            None => continue,
        };
        let mut arrow = Arrow::simple(&edge.condition);
        arrow.properties = Some(format!("edge:{}->{}", edge.source, edge.target));
        vg.add_edge(arrow, from, to);
    }

    // ── Run layout ──────────────────────────────────────────────────
    let mut backend = CaptureBackend::new();
    vg.do_it(false, false, false, &mut backend);

    // ── Read back step positions ────────────────────────────────────
    let mut steps: Vec<LaidOutStep> = Vec::with_capacity(graph.steps.len());
    for step in &graph.steps {
        let handle = match handles.get(&step.id) {
            Some(h) => *h,
            None => continue,
        };
        let pos = vg.pos(handle);
        // `with_halo: false` returns the visible bounding box without
        // the layout padding that layout-rs uses for spacing.
        let size = pos.size(false);
        let left = pos.left(false);
        let top = pos.top(false);
        steps.push(LaidOutStep {
            id: step.id.clone(),
            label: step.label.clone(),
            role: step.role.clone(),
            kind: step.kind,
            x: left,
            y: top,
            w: size.x,
            h: size.y,
        });
    }

    // ── Decode captured arrows into polylines ───────────────────────
    let mut edges: Vec<LaidOutEdge> = Vec::with_capacity(graph.edges.len());
    // Index our model edges by (source, target) so we can pair them
    // back to captured arrows by properties. layout-rs may invert an
    // arrow's direction during DAG-ification; we handle that by also
    // accepting reversed matches.
    let edge_by_key: HashMap<(String, String), &crate::diagram_layout::Edge> = graph
        .edges
        .iter()
        .map(|e| ((e.source.clone(), e.target.clone()), e))
        .collect();

    for (path, prop, _condition_text) in &backend.arrows {
        let prop = match prop.as_deref() {
            Some(p) => p,
            None => continue,
        };
        let rest = match prop.strip_prefix("edge:") {
            Some(r) => r,
            None => continue,
        };
        let (src, tgt) = match rest.split_once("->") {
            Some(parts) => parts,
            None => continue,
        };
        let condition = edge_by_key
            .get(&(src.to_string(), tgt.to_string()))
            .or_else(|| edge_by_key.get(&(tgt.to_string(), src.to_string())))
            .map(|e| e.condition.clone())
            .unwrap_or_default();

        // Reassemble the per-segment (from, to) pairs into a single
        // polyline of waypoints. Adjacent segments share endpoints, so
        // we take the first segment's start then every segment's end.
        let mut polyline: Vec<(f64, f64)> = Vec::with_capacity(path.len() + 1);
        if let Some((first, _)) = path.first() {
            polyline.push((first.x, first.y));
        }
        for (_, b) in path {
            polyline.push((b.x, b.y));
        }
        edges.push(LaidOutEdge {
            source: src.to_string(),
            target: tgt.to_string(),
            condition,
            polyline,
        });
    }

    // ── Compute viewbox with a small margin around the geometry. ────
    let margin = 24.0;
    let viewbox = if backend.min_x.is_finite() {
        (
            backend.min_x - margin,
            backend.min_y - margin,
            (backend.max_x - backend.min_x) + 2.0 * margin,
            (backend.max_y - backend.min_y) + 2.0 * margin,
        )
    } else {
        (0.0, 0.0, 100.0, 100.0)
    };

    LayoutResult {
        steps,
        edges,
        viewbox,
    }
}
