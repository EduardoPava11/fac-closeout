//! Render the FAC General Process diagram from scratch in our own visual
//! brand. Takes the position-resolved `DrawioGraph` from `diagram_layout` and
//! emits a complete `<svg>` body via Maud — no drawio output reaches the
//! browser.
//!
//! Visual brand: City of Edmonton. Three role colours (Edmonton Blue / Green /
//! Amber) drive swimlane headers and per-step left borders. Clean white step
//! cards with rounded corners, soft shadows, and large hover targets. Edges
//! are orthogonal connectors with arrowheads in slate gray; on hover they
//! thicken and brighten.
//!
//! Every visible element is wrapped in an `<a>`:
//!   - Step `<g class="fac-cell">`   → `manual.html#{primary_section_anchor}`
//!   - Edge `<g class="fac-edge">`   → `manual.html#{target_step_anchor}`
//!   - Branch label                  → `manual.html#{target_step_anchor}`
//!   - Swimlane                       → `role/{role_id}.html`
//!
//! The SVG is illustrative — the authoritative content lives in
//! `manual.html`. Each clickable element jumps the reader into the
//! relevant manual section rather than into a per-step scaffold page.

use std::collections::HashMap;

use maud::{html, Markup, PreEscaped};

use crate::diagram_layout::{Box2D, DrawioGraph, Edge, Lane, Step};
use crate::model::{section_anchor, Model, StepKind};

pub struct RenderedDiagram {
    pub svg: Markup,
    /// Counts emitted into the build log so coverage drift is visible.
    pub steps: usize,
    pub edges: usize,
    pub branch_labels: usize,
    pub lanes: usize,
}

const LANE_HEADER_W: f64 = 36.0; // width of the coloured lane title bar
const STEP_CORNER: f64 = 8.0; // px corner radius
const STEP_BORDER: f64 = 4.0; // role-coloured left border thickness

pub fn render(graph: &DrawioGraph, model: &Model) -> RenderedDiagram {
    // Build a step lookup so edges can locate source/target geometry.
    let step_by_id: HashMap<&str, &Step> = graph.steps.iter().map(|s| (s.id.as_str(), s)).collect();

    // Each step's primary manual anchor — the first manual_ref's section
    // joined from the model's separate manual_ref table. Steps without any
    // ref fall back to manual.html (top of the manual).
    let step_sections = model.step_to_sections();
    let step_to_href: HashMap<&str, String> = graph
        .steps
        .iter()
        .map(|s| {
            let primary = step_sections
                .get(&s.id)
                .and_then(|sections| sections.first())
                .map(|sec| format!("manual.html#{}", section_anchor(sec)))
                .unwrap_or_else(|| "manual.html".to_string());
            (s.id.as_str(), primary)
        })
        .collect();

    let vb = graph.viewbox;
    let viewbox = format!("{} {} {} {}", vb.x, vb.y, vb.w, vb.h);

    let svg = html! {
        svg.fac-svg
            xmlns="http://www.w3.org/2000/svg"
            viewBox=(viewbox)
            preserveAspectRatio="xMinYMin meet"
            role="img"
            aria-label="FAC General Process — clickable swimlane diagram"
        {
            // SVG-internal style block. Every visual decision lives here.
            style { (PreEscaped(SVG_STYLE)) }

            // Reusable arrowhead marker.
            defs {
                marker
                    id="fac-arrow"
                    markerWidth="10"
                    markerHeight="10"
                    refX="9"
                    refY="5"
                    orient="auto-start-reverse"
                    markerUnits="userSpaceOnUse"
                {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="var(--coe-line, #475569)" {}
                }
                marker
                    id="fac-arrow-hover"
                    markerWidth="10"
                    markerHeight="10"
                    refX="9"
                    refY="5"
                    orient="auto-start-reverse"
                    markerUnits="userSpaceOnUse"
                {
                    path d="M 0 0 L 10 5 L 0 10 z" fill="var(--coe-blue, #0768B1)" {}
                }
                pattern
                    id="fac-grid"
                    width="24"
                    height="24"
                    patternUnits="userSpaceOnUse"
                {
                    circle cx="2" cy="2" r="1" fill="var(--coe-bg-grid, #E2E8F0)" {}
                }
            }

            // Diagram background — clean white with subtle dot grid.
            rect.fac-bg
                x=(vb.x) y=(vb.y) width=(vb.w) height=(vb.h)
                fill="#FFFFFF" {}
            rect.fac-bg-grid
                x=(vb.x) y=(vb.y) width=(vb.w) height=(vb.h)
                fill="url(#fac-grid)" {}

            // Swimlanes — each is a clickable region linking to /role/{id}.html.
            // Order them so they paint underneath everything else.
            @for lane in &graph.lanes {
                (render_lane(lane))
            }

            // Edges first (lower z-index), then steps (top), then branch labels.
            @for edge in &graph.edges {
                @if let (Some(src), Some(tgt)) = (step_by_id.get(edge.source.as_str()).copied(), step_by_id.get(edge.target.as_str()).copied()) {
                    (render_edge(edge, src, tgt, &step_to_href))
                }
            }

            @for step in &graph.steps {
                (render_step(step, &step_to_href))
            }

            // Branch labels (YES/NO) are now drawn inline on each edge by
            // render_edge — see graph.branch_labels intentionally unused.
        }
    };

    RenderedDiagram {
        svg,
        steps: graph.steps.len(),
        edges: graph.edges.len(),
        branch_labels: graph.branch_labels.len(),
        lanes: graph.lanes.len(),
    }
}

fn render_lane(lane: &Lane) -> Markup {
    let role_class = format!("role-{}", lane.id);
    let href = format!("role/{}.html", lane.id);
    let b = lane.bounds;
    // Header bar runs vertically along the left edge of the lane (drawio's
    // swimlanes are "horizontal=0" — title rotates 90°).
    let header_w = LANE_HEADER_W;
    let title_y = b.cy();
    html! {
        a.fac-lane-link href=(href) target="_top" {
            g.fac-lane.(role_class) data-role=(lane.id) {
                // Lane background (faint role-colour wash).
                rect.fac-lane-bg
                    x=(b.x) y=(b.y) width=(b.w) height=(b.h)
                    rx="4" ry="4" {}
                // Vertical header bar with role label.
                rect.fac-lane-header
                    x=(b.x) y=(b.y) width=(header_w) height=(b.h)
                    rx="4" ry="4" {}
                text.fac-lane-title
                    x=(b.x + header_w / 2.0)
                    y=(title_y)
                    transform=(format!("rotate(-90 {} {})", b.x + header_w / 2.0, title_y))
                    text-anchor="middle"
                    dominant-baseline="middle"
                {
                    (lane.title.to_uppercase())
                }
            }
        }
    }
}

fn render_step(step: &Step, step_to_href: &HashMap<&str, String>) -> Markup {
    let role_class = format!("role-{}", step.role);
    let kind_class = match step.kind {
        StepKind::Action => "kind-action",
        StepKind::Decision => "kind-decision",
        StepKind::Terminator => "kind-terminator",
    };
    let href = step_to_href
        .get(step.id.as_str())
        .cloned()
        .unwrap_or_else(|| "manual.html".to_string());
    let b = step.bounds;

    let label_lines = wrap_label(&step.label, b.w - 14.0);
    let line_height = 13.5;
    let total_h = (label_lines.len() as f64) * line_height;
    let first_y = b.cy() - total_h / 2.0 + line_height * 0.75;

    html! {
        a.fac-cell-link href=(href) target="_top" {
            g.fac-cell.(role_class).(kind_class)
                data-step=(step.id)
                data-role=(step.role)
            {
                // Soft drop shadow: rendered as a slightly offset second rect
                // (avoids depending on filter support and keeps zoom crisp).
                rect.fac-cell-shadow
                    x=(b.x + 1.0) y=(b.y + 2.0)
                    width=(b.w) height=(b.h)
                    rx=(STEP_CORNER) ry=(STEP_CORNER) {}
                // White card with subtle outer stroke.
                rect.fac-cell-card
                    x=(b.x) y=(b.y) width=(b.w) height=(b.h)
                    rx=(STEP_CORNER) ry=(STEP_CORNER) {}
                // Role-coloured left border accent.
                rect.fac-cell-accent
                    x=(b.x) y=(b.y) width=(STEP_BORDER) height=(b.h)
                    rx=(STEP_BORDER / 2.0) ry=(STEP_BORDER / 2.0) {}
                // Step label (multi-line, centered).
                text.fac-cell-label
                    x=(b.cx())
                    y=(first_y)
                    text-anchor="middle"
                {
                    @for (i, line) in label_lines.iter().enumerate() {
                        @if i == 0 {
                            (line)
                        } @else {
                            tspan x=(b.cx()) dy=(line_height) { (line) }
                        }
                    }
                }
            }
        }
    }
}

fn render_edge(
    edge: &Edge,
    src: &Step,
    tgt: &Step,
    step_to_href: &HashMap<&str, String>,
) -> Markup {
    let path = orthogonal_path(src.bounds, tgt.bounds);
    let href = step_to_href
        .get(edge.target.as_str())
        .cloned()
        .unwrap_or_else(|| "manual.html".to_string());
    let cond_lower = edge.condition.to_lowercase();
    let cond_class = if cond_lower.is_empty() {
        String::new()
    } else {
        format!("cond-{cond_lower}")
    };

    // Condition badge (YES / NO / etc) placed on the edge midpoint so the
    // label is *part of* the arrow rather than a floating pill in the gutter.
    let cond_text = edge.condition.to_uppercase();
    let badge_class = match cond_text.as_str() {
        "YES" => "branch-yes",
        "NO" => "branch-no",
        "" => "",
        _ => "branch-other",
    };
    let mid_x = (src.bounds.cx() + tgt.bounds.cx()) / 2.0;
    let mid_y = (src.bounds.cy() + tgt.bounds.cy()) / 2.0;
    let pill_w = 30.0_f64;
    let pill_h = 18.0_f64;

    html! {
        a.fac-edge-link
            href=(href)
            target="_top"
            aria-label=(format!("Transition: {} → {}", src.label, tgt.label))
        {
            g.fac-edge.(cond_class)
                data-edge-source=(edge.source)
                data-edge-target=(edge.target)
            {
                // Wider transparent path = forgiving click target.
                path.fac-edge-hit d=(path) {}
                // Visible stroke.
                path.fac-edge-stroke
                    d=(path)
                    marker-end="url(#fac-arrow)" {}
                @if !cond_text.is_empty() {
                    g.fac-branch-label.(badge_class) {
                        rect.fac-branch-pill
                            x=(mid_x - pill_w / 2.0)
                            y=(mid_y - pill_h / 2.0)
                            width=(pill_w)
                            height=(pill_h)
                            rx="9" ry="9" {}
                        text.fac-branch-text
                            x=(mid_x)
                            y=(mid_y)
                            text-anchor="middle"
                            dominant-baseline="middle"
                        {
                            (cond_text)
                        }
                    }
                }
            }
        }
    }
}

/// Compute an orthogonal connector path between two step boxes. Picks an
/// exit/enter side per box based on relative position, then draws an L- or
/// Z-shaped path.
fn orthogonal_path(src: Box2D, tgt: Box2D) -> String {
    // Determine connection points.
    let (sx, sy, tx, ty);
    let dx = tgt.cx() - src.cx();
    let dy = tgt.cy() - src.cy();

    if dy.abs() > dx.abs() {
        // Mostly vertical — connect bottom→top or top→bottom.
        if dy > 0.0 {
            sx = src.cx();
            sy = src.bottom();
            tx = tgt.cx();
            ty = tgt.y;
        } else {
            sx = src.cx();
            sy = src.y;
            tx = tgt.cx();
            ty = tgt.bottom();
        }
    } else {
        // Mostly horizontal — connect right→left or left→right.
        if dx > 0.0 {
            sx = src.right();
            sy = src.cy();
            tx = tgt.x;
            ty = tgt.cy();
        } else {
            sx = src.x;
            sy = src.cy();
            tx = tgt.right();
            ty = tgt.cy();
        }
    }

    // Z-shape: midpoint elbow.
    if (sy - ty).abs() < 0.5 {
        // Same row — straight horizontal line.
        return format!("M {sx:.1} {sy:.1} L {tx:.1} {ty:.1}");
    }
    if (sx - tx).abs() < 0.5 {
        // Same column — straight vertical.
        return format!("M {sx:.1} {sy:.1} L {tx:.1} {ty:.1}");
    }
    if dy.abs() > dx.abs() {
        // Vertical-dominant: elbow at midpoint of vertical span. mid_x = sx,
        // so the path is (sx,sy) → (sx,mid_y) → (tx,mid_y) → (tx,ty).
        let mid_y = (sy + ty) / 2.0;
        format!("M {sx:.1} {sy:.1} L {sx:.1} {mid_y:.1} L {tx:.1} {mid_y:.1} L {tx:.1} {ty:.1}")
    } else {
        // Horizontal-dominant: elbow at midpoint of horizontal span. mid_y = sy,
        // so the path is (sx,sy) → (mid_x,sy) → (mid_x,ty) → (tx,ty).
        let mid_x = (sx + tx) / 2.0;
        format!("M {sx:.1} {sy:.1} L {mid_x:.1} {sy:.1} L {mid_x:.1} {ty:.1} L {tx:.1} {ty:.1}")
    }
}

/// Two-line greedy word wrap. Returns up to N lines so labels fit inside the
/// step's box width without overflowing horizontally.
fn wrap_label(s: &str, max_chars_px: f64) -> Vec<String> {
    // Approximate: 6 px per character at our 11px font weight 600.
    let max_chars = ((max_chars_px / 5.5).floor() as usize).max(8);
    let words: Vec<&str> = s.split_whitespace().collect();
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for w in words {
        if cur.is_empty() {
            cur.push_str(w);
        } else if cur.len() + 1 + w.len() <= max_chars {
            cur.push(' ');
            cur.push_str(w);
        } else {
            lines.push(cur);
            cur = w.to_string();
        }
        if lines.len() >= 3 {
            break;
        }
    }
    if !cur.is_empty() && lines.len() < 4 {
        lines.push(cur);
    }
    if lines.is_empty() {
        lines.push(s.to_string());
    }
    lines
}

const SVG_STYLE: &str = r#"
.fac-svg { font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif; -webkit-font-smoothing: antialiased; }
.fac-svg a { cursor: pointer; -webkit-tap-highlight-color: transparent; }
.fac-svg a:focus { outline: none; }

/* ── Lanes ───────────────────────────────────────────────────────────── */
.fac-lane-bg { fill: #FFFFFF; stroke: #E2E8F0; stroke-width: 1; }
.fac-lane.role-pm         .fac-lane-bg { fill: #F4F8FC; }
.fac-lane.role-fac_team   .fac-lane-bg { fill: #F2FAF5; }
.fac-lane.role-contractor .fac-lane-bg { fill: #FEFAF1; }
.fac-lane.role-pm         .fac-lane-header { fill: #0768B1; }
.fac-lane.role-fac_team   .fac-lane-header { fill: #00853F; }
.fac-lane.role-contractor .fac-lane-header { fill: #D97706; }
.fac-lane-title { fill: #FFFFFF; font-size: 11px; font-weight: 700; letter-spacing: 1.2px; text-transform: uppercase; pointer-events: none; }
.fac-lane-link:hover .fac-lane-bg { fill: rgba(7, 104, 177, 0.04); }
.fac-lane-link:hover .fac-lane-header { filter: brightness(1.1); }

/* ── Steps ───────────────────────────────────────────────────────────── */
.fac-cell-shadow { fill: rgba(15, 23, 42, 0.08); }
.fac-cell-card   { fill: #FFFFFF; stroke: #CBD5E1; stroke-width: 0.75; }
.fac-cell-accent { stroke: none; }
.fac-cell.role-pm         .fac-cell-accent { fill: #0768B1; }
.fac-cell.role-fac_team   .fac-cell-accent { fill: #00853F; }
.fac-cell.role-contractor .fac-cell-accent { fill: #D97706; }
.fac-cell-label { fill: #0F172A; font-size: 11px; font-weight: 600; pointer-events: none; }
.fac-cell.kind-decision .fac-cell-card { stroke-dasharray: 4 3; }
.fac-cell-link { transition: filter 140ms ease; }
.fac-cell-link:hover .fac-cell-card { stroke: #0768B1; stroke-width: 1.5; }
.fac-cell-link:hover .fac-cell-shadow { fill: rgba(7, 104, 177, 0.22); }
.fac-cell-link:focus-visible .fac-cell-card { stroke: #0768B1; stroke-width: 2; }

/* ── Edges ───────────────────────────────────────────────────────────── */
.fac-edge-stroke { fill: none; stroke: #475569; stroke-width: 1.4; stroke-linejoin: round; stroke-linecap: round; }
.fac-edge-hit    { fill: none; stroke: rgba(0,0,0,0); stroke-width: 14; }
.fac-edge.cond-yes .fac-edge-stroke { stroke: #00853F; }
.fac-edge.cond-no  .fac-edge-stroke { stroke: #B91C1C; }
.fac-edge-link:hover .fac-edge-stroke { stroke: #0768B1; stroke-width: 2.4; }
.fac-edge-link:hover .fac-edge-stroke[marker-end] { marker-end: url(#fac-arrow-hover); }

/* ── Branch labels (Yes / No pills) ─────────────────────────────────── */
.fac-branch-pill { fill: #FFFFFF; stroke: #475569; stroke-width: 1; }
.fac-branch-label.branch-yes .fac-branch-pill { stroke: #00853F; }
.fac-branch-label.branch-no  .fac-branch-pill { stroke: #B91C1C; }
.fac-branch-text { font-size: 9.5px; font-weight: 700; letter-spacing: 0.6px; fill: #0F172A; pointer-events: none; }
.fac-branch-label.branch-yes .fac-branch-text { fill: #00853F; }
.fac-branch-label.branch-no  .fac-branch-text { fill: #B91C1C; }
.fac-branch-link:hover .fac-branch-pill { stroke-width: 2; }
"#;
