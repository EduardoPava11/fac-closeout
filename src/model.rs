//! Typed view of `content/diagrams/fac_general.model.toml` — the semantic
//! overlay (diagrams, lanes, steps, edges, manual_refs) on top of the
//! drawio source SVG. Loaded once at build time; every renderer reads
//! through `Model::*` accessors rather than touching the TOML directly.
//!
//! Several fields carry a struct-level `#[allow(dead_code)]` so the Rust
//! types stay faithful to the TOML schema even when a particular field
//! has no Rust consumer today.

use serde::Deserialize;
use std::collections::BTreeMap;

/// Convert a section ID like "2.3.2" into the HTML anchor "sec-2-3-2".
pub fn section_anchor(section: &str) -> String {
    format!("sec-{}", section.replace('.', "-"))
}

#[derive(Debug, Deserialize)]
pub struct Model {
    #[serde(default)]
    pub diagram: Vec<Diagram>,
    #[serde(default)]
    pub lane: Vec<Lane>,
    #[serde(default)]
    pub step: Vec<Step>,
    #[serde(default)]
    pub edge: Vec<Edge>,
    #[serde(default)]
    pub manual_ref: Vec<ManualRef>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // source_page + order are TOML schema fields consumed only by WASM/UI today.
pub struct Diagram {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub source_page: String,
    #[serde(default)]
    pub order: u32,
    // Authority anchor. "manual:<section>" when the manual governs;
    // "administrative:none" when the flow is outside the manual's scope.
    #[serde(default)]
    pub governing_source: String,
    #[serde(default)]
    pub governing_note: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // `order` is a TOML schema field; only used by WASM/UI today.
pub struct Lane {
    pub diagram: String,
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub order: u32,
    #[serde(default)]
    pub source_cell: String,
}

#[derive(Debug, Deserialize, Clone)]
#[allow(dead_code)] // `participants` is a TOML schema field; no Rust consumer today.
pub struct Step {
    pub diagram: String,
    pub id: String,
    pub lane: String,
    pub kind: StepKind,
    pub label: String,
    #[serde(default)]
    pub participants: Vec<String>,
    #[serde(default)]
    pub source_cell: String,
}

#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum StepKind {
    Action,
    Decision,
    Terminator,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // `kind` and `note` are TOML schema fields piped through to WASM/UI.
pub struct Edge {
    pub diagram: String,
    pub source: String,
    pub target: String,
    #[serde(default)]
    pub condition: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub source_cell: String,
    // ID of the orphan "Yes"/"No" text cell in drawio that labels this branch.
    #[serde(default)]
    pub branch_label_cell: String,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // `section_title`, `proposed`, `note`, `pdf_page` are
                    // TOML schema fields kept for documentation/forward
                    // compatibility. Today Rust only reads `step`, `section`,
                    // and `scope`.
pub struct ManualRef {
    pub step: String,
    pub section: String,
    pub section_title: String,
    #[serde(default)]
    pub proposed: bool,
    #[serde(default)]
    pub scope: String,
    #[serde(default)]
    pub note: String,
    // Page in closeout_manual_2023.pdf where this section starts. 0 = unset.
    #[serde(default)]
    pub pdf_page: u32,
}

impl Model {
    pub fn load(path: &str) -> anyhow::Result<Self> {
        let text = std::fs::read_to_string(path)?;
        Ok(toml::from_str(&text)?)
    }

    pub fn load_many(paths: &[&str]) -> anyhow::Result<Self> {
        let mut merged = Model {
            diagram: Vec::new(),
            lane: Vec::new(),
            step: Vec::new(),
            edge: Vec::new(),
            manual_ref: Vec::new(),
        };
        for p in paths {
            let frag = Self::load(p)?;
            for d in &frag.diagram {
                if merged.diagram.iter().any(|e| e.id == d.id) {
                    anyhow::bail!("duplicate diagram id `{}` while loading {}", d.id, p);
                }
            }
            merged.diagram.extend(frag.diagram);
            merged.lane.extend(frag.lane);
            merged.step.extend(frag.step);
            merged.edge.extend(frag.edge);
            merged.manual_ref.extend(frag.manual_ref);
        }
        Ok(merged)
    }

    /// step_id -> Vec<section_id> (in declared order; deduped).
    ///
    /// The SVG diagram and the role-page step list both use the first entry
    /// here (with `section_anchor()`) to deeplink each step into the
    /// corresponding `manual.html#sec-X-X` anchor.
    pub fn step_to_sections(&self) -> BTreeMap<String, Vec<String>> {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for r in &self.manual_ref {
            if r.scope == "process" {
                continue;
            }
            let v = map.entry(r.step.clone()).or_default();
            if !v.contains(&r.section) {
                v.push(r.section.clone());
            }
        }
        map
    }

    /// section_anchor ("sec-2-3-2") -> Vec<step_id> citing it (scope != "process").
    /// Order: by step declaration order in the TOML.
    ///
    /// Currently has no caller. Kept because the inverse map
    /// (`step_to_sections`) is the SVG diagram's deeplink lookup, and
    /// this helper is the natural complement — a redesign that surfaces
    /// "which steps cite this section" would consume it.
    #[allow(dead_code)]
    pub fn section_to_steps(&self) -> BTreeMap<String, Vec<String>> {
        let mut map: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for r in &self.manual_ref {
            if r.scope == "process" {
                continue;
            }
            let anchor = section_anchor(&r.section);
            let v = map.entry(anchor).or_default();
            if !v.contains(&r.step) {
                v.push(r.step.clone());
            }
        }
        map
    }
}
