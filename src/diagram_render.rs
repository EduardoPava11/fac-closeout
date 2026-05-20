//! Render the FAC General Process diagram from scratch in our own visual
//! brand using **layout coordinates and edge polylines** computed by the
//! `diagram_layout_engine` (which wraps `layout-rs` for graph layout).
//!
//! Previously this module did its own naive orthogonal routing
//! (`orthogonal_path`) that couldn't see other edges, producing visible
//! stroke overlap when multiple edges converged on the same target. The
//! routing now comes from a real layered-graph algorithm; this module
//! only emits the SVG.
//!
//! Visual brand: City of Edmonton. Three role colours (Edmonton Blue /
//! Green / Amber) drive per-step left borders. Clean white step cards
//! with rounded corners, soft shadows, and large hover targets. Edges
//! are orthogonal polylines (multi-segment paths) with arrowheads in
//! slate gray; on hover they thicken and brighten.
//!
//! Every visible element is wrapped in an `<a>`:
//!   - Step `<g class="fac-cell">`   → `manual.html#{primary_section_anchor}`
//!   - Edge `<g class="fac-edge">`   → `manual.html#{target_step_anchor}`
//!   - Branch label                  → inside the edge link, same href
//!
//! Swimlane backgrounds were dropped in this revision — `layout-rs`'s
//! dot-style layout doesn't preserve drawio's lane columns and fighting
//! the algorithm with hand-snapped x-coordinates re-introduced the
//! overlap class it was meant to solve. Role information is preserved
//! per step via the coloured left-border accent.

use std::collections::HashMap;

use maud::{html, Markup, PreEscaped};

use crate::diagram_layout_engine::{LaidOutEdge, LaidOutStep, LayoutResult};
use crate::model::{section_anchor, Model, StepKind};

pub struct RenderedDiagram {
    pub svg: Markup,
    /// Counts emitted into the build log so coverage drift is visible.
    pub steps: usize,
    pub edges: usize,
    pub branch_labels: usize,
    pub lanes: usize,
}

const STEP_CORNER: f64 = 8.0; // px corner radius
const STEP_BORDER: f64 = 4.0; // role-coloured left border thickness

pub fn render(layout: &LayoutResult, model: &Model) -> RenderedDiagram {
    // Each step's primary manual anchor — the first manual_ref's section
    // joined from the model's separate manual_ref table. Steps without any
    // ref fall back to manual.html (top of the manual).
    let step_sections = model.step_to_sections();
    let step_to_href: HashMap<&str, String> = layout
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

    let (vbx, vby, vbw, vbh) = layout.viewbox;
    let viewbox = format!("{vbx} {vby} {vbw} {vbh}");

    let branch_label_count = layout
        .edges
        .iter()
        .filter(|e| !e.condition.is_empty())
        .count();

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
                x=(vbx) y=(vby) width=(vbw) height=(vbh)
                fill="#FFFFFF" {}
            rect.fac-bg-grid
                x=(vbx) y=(vby) width=(vbw) height=(vbh)
                fill="url(#fac-grid)" {}

            // Edges first (lower z-index), then steps (top).
            @for edge in &layout.edges {
                (render_edge(edge, &step_to_href))
            }

            @for step in &layout.steps {
                (render_step(step, &step_to_href))
            }
        }
    };

    RenderedDiagram {
        svg,
        steps: layout.steps.len(),
        edges: layout.edges.len(),
        branch_labels: branch_label_count,
        lanes: 0, // Lanes are no longer rendered; layout-rs doesn't preserve them.
    }
}

fn render_step(step: &LaidOutStep, step_to_href: &HashMap<&str, String>) -> Markup {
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

    let label_lines = wrap_label(&step.label, step.w - 14.0);
    let line_height = 13.5;
    let total_h = (label_lines.len() as f64) * line_height;
    let cx = step.x + step.w / 2.0;
    let cy = step.y + step.h / 2.0;
    let first_y = cy - total_h / 2.0 + line_height * 0.75;

    html! {
        a.fac-cell-link href=(href) target="_top" {
            g.fac-cell.(role_class).(kind_class)
                data-step=(step.id)
                data-role=(step.role)
            {
                // Soft drop shadow: rendered as a slightly offset second rect.
                rect.fac-cell-shadow
                    x=(step.x + 1.0) y=(step.y + 2.0)
                    width=(step.w) height=(step.h)
                    rx=(STEP_CORNER) ry=(STEP_CORNER) {}
                // White card with subtle outer stroke.
                rect.fac-cell-card
                    x=(step.x) y=(step.y) width=(step.w) height=(step.h)
                    rx=(STEP_CORNER) ry=(STEP_CORNER) {}
                // Role-coloured left border accent.
                rect.fac-cell-accent
                    x=(step.x) y=(step.y) width=(STEP_BORDER) height=(step.h)
                    rx=(STEP_BORDER / 2.0) ry=(STEP_BORDER / 2.0) {}
                // Step label (multi-line, centered).
                text.fac-cell-label
                    x=(cx)
                    y=(first_y)
                    text-anchor="middle"
                {
                    @for (i, line) in label_lines.iter().enumerate() {
                        @if i == 0 {
                            (line)
                        } @else {
                            tspan x=(cx) dy=(line_height) { (line) }
                        }
                    }
                }
            }
        }
    }
}

fn render_edge(edge: &LaidOutEdge, step_to_href: &HashMap<&str, String>) -> Markup {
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

    let cond_text = edge.condition.to_uppercase();
    let badge_class = match cond_text.as_str() {
        "YES" => "branch-yes",
        "NO" => "branch-no",
        "" => "",
        _ => "branch-other",
    };

    let pill_w = 34.0_f64;
    let pill_h = 20.0_f64;
    let full_path = polyline_to_path(&edge.polyline);

    // For labeled edges: find the longest straight segment of the
    // polyline and place the pill on its midpoint, then split the
    // polyline into two sub-paths bracketing the pill.
    let split = if cond_text.is_empty() {
        None
    } else {
        polyline_label_anchor(&edge.polyline).and_then(|anchor| {
            polyline_split(&edge.polyline, &anchor, pill_w, pill_h, 3.0)
                .map(|(pre, post)| (pre, post, anchor))
        })
    };

    let label_anchor = split.as_ref().map(|(_, _, a)| (a.x, a.y));

    html! {
        a.fac-edge-link
            href=(href)
            target="_top"
            aria-label=(format!("Transition to {}", edge.target))
        {
            g.fac-edge.(cond_class)
                data-edge-source=(edge.source)
                data-edge-target=(edge.target)
            {
                // Wider transparent path = forgiving click target.
                path.fac-edge-hit d=(full_path) {}

                @if let Some((pre_d, post_d, _)) = &split {
                    path.fac-edge-stroke.fac-edge-stroke-pre d=(pre_d) {}
                    path.fac-edge-stroke.fac-edge-stroke-post
                        d=(post_d)
                        marker-end="url(#fac-arrow)" {}
                } @else {
                    path.fac-edge-stroke
                        d=(full_path)
                        marker-end="url(#fac-arrow)" {}
                }

                @if let Some((lx, ly)) = label_anchor {
                    g.fac-branch-label.(badge_class) {
                        rect.fac-branch-pill
                            x=(lx - pill_w / 2.0)
                            y=(ly - pill_h / 2.0)
                            width=(pill_w)
                            height=(pill_h)
                            rx="10" ry="10" {}
                        text.fac-branch-text
                            x=(lx)
                            y=(ly)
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

// ─── Polyline utilities ────────────────────────────────────────────────

/// Anchor information for a label on a polyline: position + which
/// segment the label is on + whether that segment is horizontal.
#[derive(Clone, Copy, Debug)]
struct PolylineAnchor {
    x: f64,
    y: f64,
    /// Index `i` such that segment `polyline[i] → polyline[i+1]` hosts
    /// the label.
    segment: usize,
    /// True if the host segment runs horizontally (dy < dx); used by
    /// `polyline_split` to decide pill orientation.
    horizontal: bool,
}

/// Convert a polyline (sequence of waypoints) into an SVG `d` attribute.
fn polyline_to_path(points: &[(f64, f64)]) -> String {
    let mut out = String::new();
    for (i, (x, y)) in points.iter().enumerate() {
        if i == 0 {
            out.push_str(&format!("M {x:.1} {y:.1}"));
        } else {
            out.push_str(&format!(" L {x:.1} {y:.1}"));
        }
    }
    out
}

/// Walk the polyline, find the longest segment, and return its midpoint
/// + which segment + axis orientation. Returns `None` if the polyline
///   has fewer than two points (no segments).
fn polyline_label_anchor(points: &[(f64, f64)]) -> Option<PolylineAnchor> {
    if points.len() < 2 {
        return None;
    }
    let mut best_idx = 0usize;
    let mut best_len = -1.0_f64;
    for i in 0..points.len() - 1 {
        let (x1, y1) = points[i];
        let (x2, y2) = points[i + 1];
        let dx = x2 - x1;
        let dy = y2 - y1;
        let len = (dx * dx + dy * dy).sqrt();
        if len > best_len {
            best_len = len;
            best_idx = i;
        }
    }
    let (x1, y1) = points[best_idx];
    let (x2, y2) = points[best_idx + 1];
    let dx = x2 - x1;
    let dy = y2 - y1;
    Some(PolylineAnchor {
        x: (x1 + x2) / 2.0,
        y: (y1 + y2) / 2.0,
        segment: best_idx,
        horizontal: dx.abs() >= dy.abs(),
    })
}

/// Split the polyline into two sub-paths bracketing the pill placed at
/// `anchor`. The pill occupies `pill_w × pill_h` centred on the anchor;
/// `gap` is the visual breathing room between stroke endpoint and pill
/// border on each side.
///
/// Returns `None` when the host segment is shorter than `pill_size +
/// 2·gap + 2` (defensive — falls back to a single uninterrupted
/// stroke).
fn polyline_split(
    points: &[(f64, f64)],
    anchor: &PolylineAnchor,
    pill_w: f64,
    pill_h: f64,
    gap: f64,
) -> Option<(String, String)> {
    if points.len() < 2 || anchor.segment >= points.len() - 1 {
        return None;
    }
    let i = anchor.segment;
    let (x1, y1) = points[i];
    let (x2, y2) = points[i + 1];
    let dx = x2 - x1;
    let dy = y2 - y1;

    // Pick the relevant pill dimension along the segment direction.
    let pill_along = if anchor.horizontal { pill_w } else { pill_h };
    let min_seg = pill_along + 2.0 * gap + 2.0;
    let seg_len = (dx * dx + dy * dy).sqrt();
    if seg_len < min_seg {
        return None;
    }

    // Unit direction along the segment.
    let ux = dx / seg_len;
    let uy = dy / seg_len;
    let half = pill_along / 2.0 + gap;
    let mid_x = (x1 + x2) / 2.0;
    let mid_y = (y1 + y2) / 2.0;
    let near_x = mid_x - ux * half;
    let near_y = mid_y - uy * half;
    let far_x = mid_x + ux * half;
    let far_y = mid_y + uy * half;

    // Pre-path: points[0..=i] then to the near endpoint of the pill gap.
    let mut pre = String::new();
    for (j, (x, y)) in points.iter().enumerate().take(i + 1) {
        if j == 0 {
            pre.push_str(&format!("M {x:.1} {y:.1}"));
        } else {
            pre.push_str(&format!(" L {x:.1} {y:.1}"));
        }
    }
    pre.push_str(&format!(" L {near_x:.1} {near_y:.1}"));

    // Post-path: from the far endpoint of the pill gap through points[i+1..].
    let mut post = format!("M {far_x:.1} {far_y:.1}");
    for (x, y) in points.iter().skip(i + 1) {
        post.push_str(&format!(" L {x:.1} {y:.1}"));
    }

    Some((pre, post))
}

// ─── Step-label wrapping ───────────────────────────────────────────────

/// Two-line greedy word wrap. Returns up to N lines so labels fit inside
/// the step's box width without overflowing horizontally.
fn wrap_label(s: &str, max_chars_px: f64) -> Vec<String> {
    // Approximate: 5.5 px per character at our 11px font weight 600.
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

// ─── SVG-internal style block ──────────────────────────────────────────

const SVG_STYLE: &str = r#"
.fac-svg { font-family: Inter, -apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif; -webkit-font-smoothing: antialiased; }
.fac-svg a { cursor: pointer; -webkit-tap-highlight-color: transparent; }
.fac-svg a:focus { outline: none; }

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

/* ── Edges ───────────────────────────────────────────────────────────── */
.fac-edge-stroke { fill: none; stroke: #475569; stroke-width: 1.4; stroke-linejoin: round; stroke-linecap: round; }
.fac-edge-hit    { fill: none; stroke: rgba(0,0,0,0); stroke-width: 14; }
.fac-edge.cond-yes .fac-edge-stroke { stroke: #00853F; }
.fac-edge.cond-no  .fac-edge-stroke { stroke: #B91C1C; }
.fac-edge-link:hover .fac-edge-stroke { stroke: #0768B1; stroke-width: 2; }
.fac-edge-link:hover .fac-edge-stroke[marker-end] { marker-end: url(#fac-arrow-hover); }

/* Branch pill (YES/NO) sits on the longest straight segment of the
   polyline. The stroke is split into pre/post sub-paths bracketing the
   pill, so no rendered stroke crosses the pill body — anti-aliasing
   artifacts impossible. */
.fac-branch-pill {
    fill: #FFFFFF;
    stroke: #475569;
    stroke-width: 1.5;
}
.fac-branch-label.branch-yes .fac-branch-pill { stroke: #00853F; stroke-width: 1.75; }
.fac-branch-label.branch-no  .fac-branch-pill { stroke: #B91C1C; stroke-width: 1.75; }
.fac-branch-text { font-size: 10.5px; font-weight: 700; letter-spacing: 0.8px; fill: #0F172A; pointer-events: none; }
.fac-branch-label.branch-yes .fac-branch-text { fill: #00853F; }
.fac-branch-label.branch-no  .fac-branch-text { fill: #B91C1C; }

/* ── Background ──────────────────────────────────────────────────────── */
.fac-bg-grid { opacity: 0.6; }
"#;
