//! Parse the embedded mxfile XML from the drawio-exported SVG and produce a
//! semantic, position-resolved graph that downstream Maud rendering consumes.
//!
//! Drawio exports its SVG with the full authoring mxfile in the root
//! `<svg content="...">` attribute. We parse that XML once at build time and
//! join it with the editorial `fac_general.model.toml` (which carries the
//! semantic step / lane / edge IDs and the `source_cell` mapping back to
//! drawio cell IDs). The result is fed to `diagram_render.rs`, which discards
//! drawio's rendered output entirely and emits a brand-new SVG body.

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs;

use crate::model::{Model, StepKind};

/// A box in diagram coordinate space (absolute, after resolving swimlane
/// parents). `viewbox` on `DrawioGraph` is the union of every lane's bounds.
#[derive(Clone, Copy, Debug)]
pub struct Box2D {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Box2D {
    pub fn cx(&self) -> f64 {
        self.x + self.w / 2.0
    }
    pub fn cy(&self) -> f64 {
        self.y + self.h / 2.0
    }
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

/// Drawio's authored viewBox. Retained for topology-debug logs only —
/// the rendered diagram now uses `LayoutResult.viewbox` from
/// `diagram_layout_engine`, which computes a tight box around the
/// `layout-rs`-generated geometry.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code)]
pub struct ViewBox {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// Drawio swimlane. `title` is preserved from the source for future
/// re-use (e.g. when we add a hybrid swimlane-aware layout) but
/// nothing consumes it today — `layout-rs` doesn't preserve lanes.
#[derive(Debug)]
pub struct Lane {
    pub id: String, // semantic id (e.g. "pm")
    #[allow(dead_code)]
    pub title: String, // "Project Manager (PM)"
    pub bounds: Box2D,
}

#[derive(Debug)]
pub struct Step {
    pub id: String, // semantic id (e.g. "ccc_released")
    pub label: String,
    pub role: String, // matches Lane.id
    pub kind: StepKind,
    pub bounds: Box2D,
}

#[derive(Debug)]
pub struct Edge {
    pub source: String,    // semantic step id
    pub target: String,    // semantic step id
    pub condition: String, // "yes" / "no" / ""
}

#[derive(Debug)]
pub struct BranchLabel {
    pub text: String, // "Yes" / "No"
    pub bounds: Box2D,
    pub source: String, // owning edge's source step
    pub target: String, // owning edge's target step
}

#[derive(Debug)]
pub struct DrawioGraph {
    pub lanes: Vec<Lane>,
    pub steps: Vec<Step>,
    pub edges: Vec<Edge>,
    pub branch_labels: Vec<BranchLabel>,
    pub unmapped: Vec<String>,
    pub viewbox: ViewBox,
}

/// Raw mxCell as parsed from the drawio mxfile, with no semantic
/// interpretation. Public so integration tests can exercise the parser
/// directly against a fixture.
#[derive(Debug, Clone)]
pub struct RawCell {
    pub id: String,
    pub parent: String,
    pub value: String,
    pub is_vertex: bool,
    pub is_edge: bool,
    pub geom: Option<Box2D>,
}

pub fn parse(svg_path: &str, model: &Model, diagram_id: &str) -> Result<DrawioGraph> {
    let raw = fs::read_to_string(svg_path).with_context(|| format!("reading {svg_path}"))?;
    let mxfile =
        extract_mxfile(&raw).with_context(|| format!("extracting mxfile from {svg_path}"))?;

    let cells = parse_cells(&mxfile).with_context(|| format!("parsing mxCells from {svg_path}"))?;

    // ── Lanes: from model.lane (filtered by diagram), resolved via source_cell.
    let lane_cells: HashMap<&str, &RawCell> = cells.iter().map(|c| (c.id.as_str(), c)).collect();

    let mut lanes: Vec<Lane> = Vec::new();
    let mut role_lane_box: HashMap<String, Box2D> = HashMap::new();
    for l in model.lane.iter().filter(|l| l.diagram == diagram_id) {
        if l.source_cell.is_empty() {
            continue;
        }
        let Some(c) = lane_cells.get(l.source_cell.as_str()) else {
            continue;
        };
        let Some(b) = c.geom else { continue };
        // Lane geometry in drawio is absolute (parent="1") — its x/y is the
        // top-left of the swimlane in diagram coordinates.
        lanes.push(Lane {
            id: l.id.clone(),
            title: clean_text(&c.value),
            bounds: b,
        });
        role_lane_box.insert(l.source_cell.clone(), b);
    }

    // ── Steps: from model.step, resolved via source_cell. Coordinates are
    //    relative to the swimlane parent — convert to absolute by adding the
    //    parent lane's x/y.
    let mut steps: Vec<Step> = Vec::new();
    // Default placeholder bounds for model-only steps (no drawio cell).
    // Layout engines (`diagram_layout_engine` running `layout-rs`) compute
    // real positions from topology + kind + role; the placeholder is just
    // a schema-valid stub so the step survives the pipeline.
    let placeholder = Box2D {
        x: 0.0,
        y: 0.0,
        w: 160.0,
        h: 60.0,
    };
    for s in model.step.iter().filter(|s| s.diagram == diagram_id) {
        let abs = if s.source_cell.is_empty() {
            // Model-only step (e.g. structural terminator added in v3 TOML
            // restructure without a drawio counterpart). The layout engine
            // assigns real coordinates from topology.
            placeholder
        } else {
            match lane_cells.get(s.source_cell.as_str()) {
                Some(c) => match c.geom {
                    Some(b) => match role_lane_box.get(&c.parent).copied() {
                        Some(p) => Box2D {
                            x: p.x + b.x,
                            y: p.y + b.y,
                            w: b.w,
                            h: b.h,
                        },
                        None => b,
                    },
                    None => placeholder,
                },
                None => placeholder,
            }
        };
        steps.push(Step {
            id: s.id.clone(),
            label: clean_text(&s.label),
            role: s.lane.clone(),
            kind: s.kind,
            bounds: abs,
        });
    }

    // ── Edges: just from the model. Geometry is computed downstream from
    //    source/target step centers; drawio's waypoints are not preserved.
    let mut edges: Vec<Edge> = Vec::new();
    for e in model.edge.iter().filter(|e| e.diagram == diagram_id) {
        edges.push(Edge {
            source: e.source.clone(),
            target: e.target.clone(),
            condition: e.condition.clone(),
        });
    }

    // ── Branch labels: cells whose IDs are listed in model.edge.branch_label_cell.
    //    Position resolves via parent (typically also a swimlane).
    let mut branch_labels: Vec<BranchLabel> = Vec::new();
    for e in model.edge.iter().filter(|e| e.diagram == diagram_id) {
        if e.branch_label_cell.is_empty() {
            continue;
        }
        let Some(c) = lane_cells.get(e.branch_label_cell.as_str()) else {
            continue;
        };
        let Some(b) = c.geom else { continue };
        let parent_box = role_lane_box.get(&c.parent).copied();
        let abs = match parent_box {
            Some(p) => Box2D {
                x: p.x + b.x,
                y: p.y + b.y,
                w: b.w,
                h: b.h,
            },
            None => b,
        };
        let text = if !c.value.is_empty() {
            clean_text(&c.value)
        } else if !e.condition.is_empty() {
            e.condition.to_uppercase()
        } else {
            String::new()
        };
        branch_labels.push(BranchLabel {
            text,
            bounds: abs,
            source: e.source.clone(),
            target: e.target.clone(),
        });
    }

    // ── Unmapped: every drawio cell that has a vertex/edge flag and a real
    //    id (excluding "0", "1") but does not appear in any model entry.
    let known: std::collections::HashSet<&str> = model
        .step
        .iter()
        .filter(|s| s.diagram == diagram_id)
        .map(|s| s.source_cell.as_str())
        .chain(
            model
                .lane
                .iter()
                .filter(|l| l.diagram == diagram_id)
                .map(|l| l.source_cell.as_str()),
        )
        .chain(
            model
                .edge
                .iter()
                .filter(|e| e.diagram == diagram_id)
                .map(|e| e.source_cell.as_str()),
        )
        .chain(
            model
                .edge
                .iter()
                .filter(|e| e.diagram == diagram_id)
                .map(|e| e.branch_label_cell.as_str()),
        )
        .filter(|s| !s.is_empty())
        .collect();
    let mut unmapped: Vec<String> = Vec::new();
    for c in &cells {
        if c.id == "0" || c.id == "1" {
            continue;
        }
        if !c.is_vertex && !c.is_edge {
            continue;
        }
        if known.contains(c.id.as_str()) {
            continue;
        }
        unmapped.push(c.id.clone());
    }

    // ── ViewBox: union of every lane's bounds, padded.
    let viewbox = compute_viewbox(&lanes);

    let mut graph = DrawioGraph {
        lanes,
        steps,
        edges,
        branch_labels,
        unmapped,
        viewbox,
    };

    // Re-lay-out from the model into a clean web-native grid. Drawio's
    // exact x/y stay only as ordering hints (we sort steps within each lane
    // by their original x, then place them on a generous grid).
    auto_layout(&mut graph);
    Ok(graph)
}

// ─── Web-native auto-layout (overrides drawio's positions) ───────────────
//
// Drawio's exact x/y are kept only as ordering hints. `auto_layout` does:
//   1. Cluster steps' drawio x into a column grid (`assign_columns`).
//   2. Within each lane, compute (column, row) per step (`assign_grid_positions`).
//   3. Compute lane vertical positions + total layout box (`compute_lane_layout`).
//   4. Apply positions to lanes + steps (inline below).
//   5. Reposition branch labels into the inter-card gaps (`place_branch_labels`).

const CARD_W: f64 = 168.0;
const CARD_H: f64 = 72.0;
const COL_WIDTH: f64 = 224.0; // center-to-center column spacing (gap = 56 px)
const ROW_HEIGHT: f64 = 104.0; // row-to-row spacing inside a lane (gap = 32 px)
const LANE_HEADER: f64 = 60.0; // width of the left vertical header bar
const LANE_PAD_TOP: f64 = 32.0;
const LANE_PAD_BOT: f64 = 24.0;
const DIAGRAM_PAD: f64 = 28.0;

/// Two drawio x's within this many px are considered the same column.
const COL_TOLERANCE: f64 = 12.0;

const PILL_W: f64 = 30.0;
const PILL_H: f64 = 18.0;

const COL_GAP: f64 = COL_WIDTH - CARD_W; // 56 px between cards horizontally
const ROW_GAP: f64 = ROW_HEIGHT - CARD_H; // 32 px between cards vertically

/// Per-step grid placement: column index + row index within its lane.
#[derive(Debug, Clone, Copy)]
struct GridSlot {
    col: usize,
    row: usize,
}

/// Per-lane layout: top-edge y, height. Indexed by lane id (matching `Lane.id`).
#[derive(Debug, Clone, Copy)]
struct LaneSlot {
    top_y: f64,
    height: f64,
}

fn auto_layout(g: &mut DrawioGraph) {
    if g.steps.is_empty() || g.lanes.is_empty() {
        return;
    }

    let columns = assign_columns(&g.steps);
    let (per_step, max_rows_in_lane) = assign_grid_positions(&g.steps, &columns);
    let (lanes_layout, total_height) = compute_lane_layout(&g.lanes, &max_rows_in_lane);

    let total_cols = columns.len().max(1);
    let lane_w = LANE_HEADER + (total_cols as f64) * COL_WIDTH + DIAGRAM_PAD;

    // Apply step positions.
    for (i, s) in g.steps.iter_mut().enumerate() {
        let slot = per_step
            .get(&i)
            .copied()
            .unwrap_or(GridSlot { col: 0, row: 0 });
        let lane_top = lanes_layout.get(&s.role).map(|l| l.top_y).unwrap_or(0.0);
        s.bounds = Box2D {
            x: DIAGRAM_PAD
                + LANE_HEADER
                + (slot.col as f64) * COL_WIDTH
                + (COL_WIDTH - CARD_W) / 2.0,
            y: lane_top
                + LANE_PAD_TOP
                + (slot.row as f64) * ROW_HEIGHT
                + (ROW_HEIGHT - CARD_H) / 2.0,
            w: CARD_W,
            h: CARD_H,
        };
    }

    // Apply lane positions.
    for l in g.lanes.iter_mut() {
        let slot = lanes_layout.get(&l.id).copied().unwrap_or(LaneSlot {
            top_y: 0.0,
            height: 100.0,
        });
        l.bounds = Box2D {
            x: DIAGRAM_PAD,
            y: slot.top_y,
            w: lane_w,
            h: slot.height,
        };
    }

    place_branch_labels(g);

    g.viewbox = ViewBox {
        x: 0.0,
        y: 0.0,
        w: lane_w + 2.0 * DIAGRAM_PAD,
        h: total_height,
    };
}

/// Cluster step.bounds.x values into column centers. Two x's within
/// `COL_TOLERANCE` share a column, preserving the source diagram's
/// inter-lane vertical alignment.
fn assign_columns(steps: &[Step]) -> Vec<f64> {
    let mut xs: Vec<f64> = steps.iter().map(|s| s.bounds.x).collect();
    xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut centers: Vec<f64> = Vec::new();
    for x in &xs {
        if centers.iter().all(|c| (c - x).abs() > COL_TOLERANCE) {
            centers.push(*x);
        }
    }
    centers.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    centers
}

/// For a given drawio x, return the index of its column in `columns`.
fn column_index_of(orig_x: f64, columns: &[f64]) -> usize {
    columns
        .iter()
        .enumerate()
        .min_by(|a, b| {
            (a.1 - orig_x)
                .abs()
                .partial_cmp(&(b.1 - orig_x).abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|(i, _)| i)
        .unwrap_or(0)
}

/// For each step, decide its column (from the global column grid) and its
/// row within its lane (incrementing across multiple steps that fall into
/// the same column of the same lane). Returns:
///  * `per_step`: step-index → GridSlot
///  * `max_rows_in_lane`: lane id → maximum (row + 1) value, used to size
///    the lane vertically.
fn assign_grid_positions(
    steps: &[Step],
    columns: &[f64],
) -> (HashMap<usize, GridSlot>, HashMap<String, usize>) {
    // Group step indices by lane, sorted by their original x.
    let mut per_lane: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, s) in steps.iter().enumerate() {
        per_lane.entry(s.role.clone()).or_default().push(i);
    }
    for idxs in per_lane.values_mut() {
        idxs.sort_by(|&a, &b| {
            steps[a]
                .bounds
                .x
                .partial_cmp(&steps[b].bounds.x)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
    }

    let mut per_step: HashMap<usize, GridSlot> = HashMap::new();
    let mut max_rows_in_lane: HashMap<String, usize> = HashMap::new();
    for (lane_id, idxs) in &per_lane {
        let mut col_used: HashMap<usize, usize> = HashMap::new();
        let mut max_rows = 1usize;
        for &i in idxs {
            let col = column_index_of(steps[i].bounds.x, columns);
            let row = *col_used.entry(col).or_insert(0);
            per_step.insert(i, GridSlot { col, row });
            col_used.insert(col, row + 1);
            max_rows = max_rows.max(row + 1);
        }
        max_rows_in_lane.insert(lane_id.clone(), max_rows);
    }
    (per_step, max_rows_in_lane)
}

/// Compute each lane's top-edge y + height, packed top-to-bottom in the
/// existing `lanes` slice order. Returns the per-lane layout map and the
/// total diagram height (top padding + sum of lane heights + bottom padding).
fn compute_lane_layout(
    lanes: &[Lane],
    max_rows_in_lane: &HashMap<String, usize>,
) -> (HashMap<String, LaneSlot>, f64) {
    let mut out: HashMap<String, LaneSlot> = HashMap::new();
    let mut running_y = DIAGRAM_PAD;
    for l in lanes {
        let rows = *max_rows_in_lane.get(&l.id).unwrap_or(&1);
        let height = LANE_PAD_TOP + (rows as f64) * ROW_HEIGHT + LANE_PAD_BOT;
        out.insert(
            l.id.clone(),
            LaneSlot {
                top_y: running_y,
                height,
            },
        );
        running_y += height;
    }
    (out, running_y + DIAGRAM_PAD)
}

/// Reposition every branch label into the inter-card gap PERPENDICULAR to
/// the edge's dominant direction. The label always lands in actual empty
/// space (a column gap for vertical edges, a row gap for horizontal edges),
/// and NO labels stagger to the opposite side from YES so a single source
/// with two outgoing branches doesn't collide on itself.
fn place_branch_labels(g: &mut DrawioGraph) {
    let step_by_id: HashMap<&str, &Step> = g.steps.iter().map(|s| (s.id.as_str(), s)).collect();

    for bl in g.branch_labels.iter_mut() {
        let (Some(src), Some(tgt)) = (
            step_by_id.get(bl.source.as_str()),
            step_by_id.get(bl.target.as_str()),
        ) else {
            continue;
        };
        let dx = tgt.bounds.cx() - src.bounds.cx();
        let dy = tgt.bounds.cy() - src.bounds.cy();
        let is_no = bl.text.to_uppercase() == "NO";

        let (label_cx, label_cy) = if dy.abs() > dx.abs() {
            // Vertical-dominant: pill in the column gap beside the source.
            let edge_y = if dy > 0.0 {
                (src.bounds.bottom() + tgt.bounds.y) / 2.0
            } else {
                (tgt.bounds.bottom() + src.bounds.y) / 2.0
            };
            let lx = if is_no {
                src.bounds.x - COL_GAP / 2.0
            } else {
                src.bounds.right() + COL_GAP / 2.0
            };
            (lx, edge_y)
        } else {
            // Horizontal-dominant: pill in the row gap above/below the source.
            let edge_x = if dx > 0.0 {
                (src.bounds.right() + tgt.bounds.x) / 2.0
            } else {
                (tgt.bounds.right() + src.bounds.x) / 2.0
            };
            let ly = if is_no {
                src.bounds.bottom() + ROW_GAP / 2.0
            } else {
                src.bounds.y - ROW_GAP / 2.0
            };
            (edge_x, ly)
        };

        bl.bounds = Box2D {
            x: label_cx - PILL_W / 2.0,
            y: label_cy - PILL_H / 2.0,
            w: PILL_W,
            h: PILL_H,
        };
    }
}

// ─── XML extraction (quick-xml) ──────────────────────────────────────────

use quick_xml::events::{BytesStart, Event};
use quick_xml::reader::Reader;

/// Read the outer SVG and return the mxfile XML payload from its
/// `content="..."` attribute. drawio escapes the payload exactly once;
/// quick-xml's `unescape_value()` handles that, so the returned string is
/// regular XML ready for a second `Reader` pass.
pub fn extract_mxfile(svg: &str) -> Result<String> {
    let mut reader = Reader::from_str(svg);
    reader.config_mut().trim_text(false);
    let mut buf = Vec::new();
    loop {
        let evt = reader
            .read_event_into(&mut buf)
            .context("read outer svg event")?;
        match evt {
            Event::Start(ref e) | Event::Empty(ref e) if e.name().as_ref() == b"svg" => {
                for attr in e.attributes() {
                    let attr = attr.context("svg attribute")?;
                    if attr.key.as_ref() == b"content" {
                        return Ok(attr
                            .unescape_value()
                            .context("unescape content attribute")?
                            .into_owned());
                    }
                }
                anyhow::bail!("<svg> root has no content attribute");
            }
            Event::Eof => anyhow::bail!("no <svg> element found"),
            _ => {}
        }
        buf.clear();
    }
}

/// Walk the mxfile XML. For each `<mxCell>`, capture its attributes and
/// pair it with its enclosed `<mxGeometry>` (if any). Returns the flat list
/// of cells preserving document order.
pub fn parse_cells(mxfile: &str) -> Result<Vec<RawCell>> {
    let mut reader = Reader::from_str(mxfile);
    reader.config_mut().trim_text(false);
    let mut cells = Vec::new();
    let mut buf = Vec::new();
    let mut current: Option<RawCell> = None;

    loop {
        let evt = reader
            .read_event_into(&mut buf)
            .context("read mxfile event")?;
        match evt {
            Event::Start(ref e) if e.name().as_ref() == b"mxCell" => {
                current = Some(read_cell_attrs(e)?);
            }
            Event::Empty(ref e) if e.name().as_ref() == b"mxCell" => {
                cells.push(read_cell_attrs(e)?);
            }
            Event::Start(ref e) | Event::Empty(ref e) if e.name().as_ref() == b"mxGeometry" => {
                if let Some(ref mut c) = current {
                    c.geom = read_geometry_attrs(e)?;
                }
            }
            Event::End(ref e) if e.name().as_ref() == b"mxCell" => {
                if let Some(c) = current.take() {
                    cells.push(c);
                }
            }
            Event::Eof => break,
            _ => {}
        }
        buf.clear();
    }
    Ok(cells)
}

fn read_cell_attrs(e: &BytesStart<'_>) -> Result<RawCell> {
    let mut cell = RawCell {
        id: String::new(),
        parent: String::new(),
        value: String::new(),
        is_vertex: false,
        is_edge: false,
        geom: None,
    };
    for attr in e.attributes() {
        let attr = attr.context("mxCell attribute parse")?;
        let raw = attr.unescape_value().context("mxCell attribute unescape")?;
        match attr.key.as_ref() {
            b"id" => cell.id = raw.into_owned(),
            b"parent" => cell.parent = raw.into_owned(),
            b"value" => cell.value = raw.into_owned(),
            b"vertex" => cell.is_vertex = &*raw == "1",
            b"edge" => cell.is_edge = &*raw == "1",
            _ => {}
        }
    }
    Ok(cell)
}

fn read_geometry_attrs(e: &BytesStart<'_>) -> Result<Option<Box2D>> {
    let mut x = 0.0_f64;
    let mut y = 0.0_f64;
    let mut w = 0.0_f64;
    let mut h = 0.0_f64;
    for attr in e.attributes() {
        let attr = attr.context("mxGeometry attribute parse")?;
        let raw = attr
            .unescape_value()
            .context("mxGeometry attribute unescape")?;
        let f: f64 = raw.parse().unwrap_or(0.0);
        match attr.key.as_ref() {
            b"x" => x = f,
            b"y" => y = f,
            b"width" => w = f,
            b"height" => h = f,
            _ => {}
        }
    }
    // Match the prior semantics: drop the geometry entirely if every axis
    // is zero (drawio occasionally emits such placeholders).
    if w > 0.0 || h > 0.0 || x != 0.0 || y != 0.0 {
        Ok(Some(Box2D { x, y, w, h }))
    } else {
        Ok(None)
    }
}

/// Strip drawio's HTML markup from cell `value` strings (which often wrap
/// labels in <font> or <b>) and collapse whitespace.
/// Inputs reach here AFTER quick-xml's XML-entity unescape, so `<` here is
/// a literal HTML open-tag and is safe to remove.
fn clean_text(s: &str) -> String {
    let no_tags = strip_html_tags(s);
    let mut out = String::with_capacity(no_tags.len());
    let mut last_was_ws = false;
    for ch in no_tags.chars() {
        if ch.is_whitespace() {
            if !last_was_ws && !out.is_empty() {
                out.push(' ');
            }
            last_was_ws = true;
        } else {
            out.push(ch);
            last_was_ws = false;
        }
    }
    out.trim().to_string()
}

fn strip_html_tags(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    out
}

/// Compute a single viewBox covering every lane, with a small margin.
fn compute_viewbox(lanes: &[Lane]) -> ViewBox {
    if lanes.is_empty() {
        return ViewBox {
            x: 0.0,
            y: 0.0,
            w: 1100.0,
            h: 850.0,
        };
    }
    let mut min_x = f64::MAX;
    let mut min_y = f64::MAX;
    let mut max_x = f64::MIN;
    let mut max_y = f64::MIN;
    for l in lanes {
        min_x = min_x.min(l.bounds.x);
        min_y = min_y.min(l.bounds.y);
        max_x = max_x.max(l.bounds.right());
        max_y = max_y.max(l.bounds.bottom());
    }
    let pad = 8.0;
    ViewBox {
        x: min_x - pad,
        y: min_y - pad,
        w: (max_x - min_x) + 2.0 * pad,
        h: (max_y - min_y) + 2.0 * pad,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 5-vertex chain fixture, hand-authored at `tests/fixtures/minimal.drawio.svg`.
    /// Loaded at compile time so tests fail loudly if the fixture is moved/deleted.
    const MINIMAL_SVG: &str = include_str!("../tests/fixtures/minimal.drawio.svg");

    #[test]
    fn extracts_mxfile_payload() {
        let mxfile = extract_mxfile(MINIMAL_SVG).expect("extract_mxfile");
        assert!(
            mxfile.starts_with("<mxfile"),
            "expected mxfile payload, got: {}",
            &mxfile[..mxfile.len().min(40)]
        );
        // Round-trip check: the inner XML still has `<mxCell` tags.
        assert!(mxfile.contains("<mxCell"));
    }

    #[test]
    fn parses_expected_cell_set() {
        let mxfile = extract_mxfile(MINIMAL_SVG).unwrap();
        let cells = parse_cells(&mxfile).expect("parse_cells");
        // The fixture has: cell 0, cell 1 (layer), 5 vertices (n1-n5), 4 edges (e1-e4) = 11.
        assert_eq!(cells.len(), 11, "expected 11 cells, got {}", cells.len());

        let by_id: std::collections::HashMap<&str, &RawCell> =
            cells.iter().map(|c| (c.id.as_str(), c)).collect();
        for id in [
            "0", "1", "n1", "n2", "n3", "n4", "n5", "e1", "e2", "e3", "e4",
        ] {
            assert!(by_id.contains_key(id), "missing cell id={id}");
        }
    }

    #[test]
    fn parses_vertex_flags_and_geometry() {
        let mxfile = extract_mxfile(MINIMAL_SVG).unwrap();
        let cells = parse_cells(&mxfile).unwrap();
        let by_id: std::collections::HashMap<&str, &RawCell> =
            cells.iter().map(|c| (c.id.as_str(), c)).collect();

        for id in ["n1", "n2", "n3", "n4", "n5"] {
            let c = by_id[id];
            assert!(c.is_vertex, "{id} should be a vertex");
            assert!(!c.is_edge, "{id} should not be an edge");
            let g = c
                .geom
                .unwrap_or_else(|| panic!("{id} should have geometry"));
            assert!(
                g.w > 0.0 && g.h > 0.0,
                "{id} geometry should have positive size"
            );
        }

        // n1..n5 form a vertical chain — same x, increasing y.
        let n1 = by_id["n1"].geom.unwrap();
        let n5 = by_id["n5"].geom.unwrap();
        assert_eq!(n1.x, n5.x, "n1 and n5 should share a column");
        assert!(n5.y > n1.y, "n5 should be below n1");
    }

    #[test]
    fn parses_edge_flags() {
        let mxfile = extract_mxfile(MINIMAL_SVG).unwrap();
        let cells = parse_cells(&mxfile).unwrap();
        let by_id: std::collections::HashMap<&str, &RawCell> =
            cells.iter().map(|c| (c.id.as_str(), c)).collect();

        for id in ["e1", "e2", "e3", "e4"] {
            let c = by_id[id];
            assert!(c.is_edge, "{id} should be an edge");
            assert!(!c.is_vertex, "{id} should not be a vertex");
        }
    }

    #[test]
    fn assign_columns_clusters_within_tolerance() {
        // Steps with the same lane id but x values within COL_TOLERANCE
        // should collapse to one column.
        let steps = vec![
            mock_step("a", "lane1", 100.0),
            mock_step("b", "lane1", 105.0), // within tolerance
            mock_step("c", "lane1", 300.0), // distinct column
            mock_step("d", "lane1", 308.0), // within tolerance of c
            mock_step("e", "lane1", 500.0), // distinct column
        ];
        let cols = assign_columns(&steps);
        assert_eq!(cols.len(), 3, "expected 3 column centers, got {cols:?}");
    }

    #[test]
    fn auto_layout_produces_non_overlapping_cards() {
        // Build a tiny DrawioGraph and exercise auto_layout. Assert every
        // pair of placed cards is either in a different row, different
        // column, or strictly separated.
        let mut g = DrawioGraph {
            lanes: vec![Lane {
                id: "lane1".into(),
                title: "Lane One".into(),
                bounds: Box2D {
                    x: 0.0,
                    y: 0.0,
                    w: 100.0,
                    h: 100.0,
                },
            }],
            steps: vec![
                mock_step("a", "lane1", 40.0),
                mock_step("b", "lane1", 40.0),
                mock_step("c", "lane1", 200.0),
            ],
            edges: vec![],
            branch_labels: vec![],
            unmapped: vec![],
            viewbox: ViewBox {
                x: 0.0,
                y: 0.0,
                w: 0.0,
                h: 0.0,
            },
        };
        auto_layout(&mut g);

        // All cards should be placed inside the diagram viewbox.
        for s in &g.steps {
            assert!(s.bounds.x >= 0.0, "step {} has negative x", s.id);
            assert!(s.bounds.y >= 0.0, "step {} has negative y", s.id);
            assert!(
                s.bounds.right() <= g.viewbox.w,
                "step {} overflows viewbox right",
                s.id
            );
            assert!(
                s.bounds.bottom() <= g.viewbox.h,
                "step {} overflows viewbox bottom",
                s.id
            );
        }

        // No two cards should occupy the exact same (col, row) slot.
        // (Two steps at x=40 should land in the same column but different rows.)
        for i in 0..g.steps.len() {
            for j in (i + 1)..g.steps.len() {
                let a = &g.steps[i].bounds;
                let b = &g.steps[j].bounds;
                let same = (a.x - b.x).abs() < 0.1 && (a.y - b.y).abs() < 0.1;
                assert!(
                    !same,
                    "steps {} and {} overlap exactly",
                    g.steps[i].id, g.steps[j].id
                );
            }
        }
    }

    fn mock_step(id: &str, lane: &str, x: f64) -> Step {
        Step {
            id: id.into(),
            label: id.into(),
            role: lane.into(),
            kind: StepKind::Action,
            bounds: Box2D {
                x,
                y: 0.0,
                w: 100.0,
                h: 50.0,
            },
        }
    }
}
