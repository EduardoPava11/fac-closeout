//! Shared DTOs serialized into JSON islands by `build-site` and deserialized
//! by the `islands` WASM frontend. Single source of truth for the wire format.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StepMeta {
    pub id: String,
    pub diagram: String,
    pub diagram_title: String,
    pub lane: String,
    pub lane_title: String,
    pub kind: String,
    pub label: String,
    #[serde(default)]
    pub source_cell: String,
    #[serde(default)]
    pub participants: Vec<String>,
    #[serde(default)]
    pub governing_source: String,
    #[serde(default)]
    pub governing_note: String,
    #[serde(default)]
    pub manual_refs: Vec<ManualRefDTO>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EdgeMeta {
    pub diagram: String,
    pub source: String,
    pub source_label: String,
    pub target: String,
    pub target_label: String,
    #[serde(default)]
    pub condition: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub source_cell: String,
    #[serde(default)]
    pub branch_label_cell: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ManualRefDTO {
    pub section: String,
    pub anchor: String,
    pub title: String,
    #[serde(default)]
    pub pdf_page: u32,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub proposed: bool,
}

// ----------------- "My graph" — user-authored graph viewed by egui_graphs ----

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MyGraph {
    #[serde(default)]
    pub title: String,
    /// `"hierarchical"` | `"force_directed"` | `"random"`
    #[serde(default)]
    pub layout: String,
    #[serde(default, rename = "node")]
    pub nodes: Vec<MyNode>,
    #[serde(default, rename = "edge")]
    pub edges: Vec<MyEdge>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MyNode {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub group: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MyEdge {
    pub source: String,
    pub target: String,
    #[serde(default)]
    pub label: String,
}

// ----------------- Quick Reference card (timings · thresholds · permits) ----

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuickReference {
    #[serde(default, rename = "timing")]
    pub timings: Vec<Timing>,
    #[serde(default, rename = "threshold")]
    pub thresholds: Vec<Threshold>,
    #[serde(default, rename = "permit")]
    pub permits: Vec<Permit>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Timing {
    pub label: String,
    pub event: String,
    #[serde(default)]
    pub ref_section: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Threshold {
    pub metric: String,
    pub limit: String,
    #[serde(default)]
    pub action: String,
    #[serde(default)]
    pub ref_section: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Permit {
    pub name: String,
    pub when: String,
    #[serde(default)]
    pub ref_section: String,
}

// ----------------- Deficiency photo library (Phase 7 / Section D-5) -------

/// One row of `content/deficiencies.toml` — a deficiency photo with its
/// material classification, defect family, editorial severity hint, and
/// the PDF section that defines it. Consumed by the redesigned filterable
/// photo gallery in Section D-5; the WASM islands layer filters this list
/// client-side by material × severity.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeficiencyEntry {
    pub file: String,
    pub material: String,
    pub defect_type: String,
    pub severity_hint: String,
    pub manual_section_ref: String,
    pub caption: String,
    pub alt_text: String,
}
