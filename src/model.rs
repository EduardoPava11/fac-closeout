// Schema fields here are deserialized from TOML and serialized into the
// per-page JSON islands consumed by the WASM frontend; not all of them
// are read directly from Rust. The struct-level `allow(dead_code)`
// annotations below replace what used to be a single blanket
// `#![allow(dead_code)]` at the file level — narrower scope, same intent.

use serde::Deserialize;
use std::collections::BTreeMap;

// Wire-format DTOs live in the shared `site-dto` crate so the server
// (Serialize) and the WASM client (Deserialize) cannot drift.
pub use site_dto::{EdgeMeta, ManualRefDTO, StepMeta};

#[allow(dead_code)] // Reserved for the JSON-islands schema bumps; not read in Rust yet.
pub const DATA_SCHEMA_VERSION: &str = "v2";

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
    #[serde(default)]
    pub audience_filter: Vec<AudienceFilter>,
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

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // Consumed by the WASM role-pill filter via the JSON DataLayer, not in Rust.
pub struct AudienceFilter {
    pub role: String,
    pub title: String,
    pub keeps: Vec<String>,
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
            audience_filter: Vec::new(),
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
            merged.audience_filter.extend(frag.audience_filter);
        }
        Ok(merged)
    }

    /// step_id -> Vec<section_id> (in declared order; deduped).
    #[allow(dead_code)] // Section D will need this for step→clause cross-references.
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
    /// Surfaced through the WASM islands DTO (`SiteData.section_to_steps`)
    /// for `islands/src/detail.rs`. Not called from the server crate after
    /// the cited-by chip injection was removed, so dead-code is allowed
    /// here even though the DTO field downstream remains live.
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

    /// Build per-step DTOs joining step + lane + diagram + step-specific manual_refs.
    pub fn build_step_meta(&self) -> BTreeMap<String, StepMeta> {
        let diagram_by_id: BTreeMap<&str, &Diagram> =
            self.diagram.iter().map(|d| (d.id.as_str(), d)).collect();
        let lane_by_pair: BTreeMap<(&str, &str), &Lane> = self
            .lane
            .iter()
            .map(|l| ((l.diagram.as_str(), l.id.as_str()), l))
            .collect();

        let mut out: BTreeMap<String, StepMeta> = BTreeMap::new();
        for s in &self.step {
            let diagram = diagram_by_id.get(s.diagram.as_str());
            let lane = lane_by_pair.get(&(s.diagram.as_str(), s.lane.as_str()));
            let manual_refs: Vec<ManualRefDTO> = self
                .manual_ref
                .iter()
                .filter(|r| r.scope != "process" && r.step == s.id)
                .map(manual_ref_dto_from)
                .collect();
            out.insert(
                s.id.clone(),
                StepMeta {
                    id: s.id.clone(),
                    diagram: s.diagram.clone(),
                    diagram_title: diagram.map(|d| d.title.clone()).unwrap_or_default(),
                    lane: s.lane.clone(),
                    lane_title: lane.map(|l| l.title.clone()).unwrap_or_default(),
                    kind: format!("{:?}", s.kind).to_lowercase(),
                    label: s.label.clone(),
                    source_cell: s.source_cell.clone(),
                    participants: s.participants.clone(),
                    governing_source: diagram
                        .map(|d| d.governing_source.clone())
                        .unwrap_or_default(),
                    governing_note: diagram
                        .map(|d| d.governing_note.clone())
                        .unwrap_or_default(),
                    manual_refs,
                },
            );
        }
        out
    }

    /// Build edge DTOs with source/target labels filled in.
    #[allow(dead_code)] // Section D's redesigned diagram needs edge metadata for tooltips.
    pub fn build_edge_meta(&self) -> Vec<EdgeMeta> {
        let label_by_id: BTreeMap<(&str, &str), &str> = self
            .step
            .iter()
            .map(|s| ((s.diagram.as_str(), s.id.as_str()), s.label.as_str()))
            .collect();
        self.edge
            .iter()
            .map(|e| EdgeMeta {
                diagram: e.diagram.clone(),
                source: e.source.clone(),
                source_label: label_by_id
                    .get(&(e.diagram.as_str(), e.source.as_str()))
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
                target: e.target.clone(),
                target_label: label_by_id
                    .get(&(e.diagram.as_str(), e.target.as_str()))
                    .map(|s| s.to_string())
                    .unwrap_or_default(),
                condition: e.condition.clone(),
                kind: e.kind.clone(),
                note: e.note.clone(),
                source_cell: e.source_cell.clone(),
                branch_label_cell: e.branch_label_cell.clone(),
            })
            .collect()
    }

    /// Process-wide manual references (scope = "process") as DTOs.
    #[allow(dead_code)] // Consumed by WASM islands today; not embedded directly in Rust HTML.
    pub fn process_refs(&self) -> Vec<ManualRefDTO> {
        self.manual_ref
            .iter()
            .filter(|r| r.scope == "process")
            .map(manual_ref_dto_from)
            .collect()
    }
}

// DTO converter — kept here so `Model` builders stay inside this module.
fn manual_ref_dto_from(r: &ManualRef) -> ManualRefDTO {
    ManualRefDTO {
        section: r.section.clone(),
        anchor: section_anchor(&r.section),
        title: r.section_title.clone(),
        pdf_page: r.pdf_page,
        note: r.note.clone(),
        proposed: r.proposed,
    }
}
