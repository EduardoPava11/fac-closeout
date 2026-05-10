//! Reads the `<script type="application/json">` data layers emitted by
//! `build-site` and exposes them as a `DataLayer` struct.

use serde::Deserialize;
use std::collections::BTreeMap;

use site_dto::{EdgeMeta, ManualRefDTO, StepMeta};

use crate::dom::doc;

pub const EXPECTED_SCHEMA_VERSION: &str = "v2";

#[derive(Default, Clone, Debug)]
pub struct DataLayer {
    pub step_meta: BTreeMap<String, StepMeta>,
    pub edge_meta: Vec<EdgeMeta>,
    pub process_refs: Vec<ManualRefDTO>,
    pub audience_keeps: BTreeMap<String, Vec<String>>,
    /// Derived: step_id -> [section_anchor]
    pub step_to_section: BTreeMap<String, Vec<String>>,
    /// Derived: section_anchor -> [step_id]
    pub section_to_steps: BTreeMap<String, Vec<String>>,
}

fn read_json<T: for<'de> Deserialize<'de>>(id: &str) -> Option<T> {
    let el = doc().get_element_by_id(id)?;
    let txt = el.text_content().unwrap_or_default();
    match serde_json::from_str::<T>(&txt) {
        Ok(v) => Some(v),
        Err(e) => {
            web_sys::console::warn_1(&format!("islands: failed to parse #{}: {}", id, e).into());
            None
        }
    }
}

pub fn read_data() -> DataLayer {
    if let Some(version) = read_json::<String>("data-schema-version") {
        if version != EXPECTED_SCHEMA_VERSION {
            web_sys::console::warn_1(
                &format!(
                    "islands: data schema version mismatch: page={}, wasm={}. Rebuild with `make all`.",
                    version, EXPECTED_SCHEMA_VERSION
                )
                .into(),
            );
        }
    } else {
        web_sys::console::warn_1(
            &"islands: #data-schema-version missing — page may be from an old build.".into(),
        );
    }

    let mut data = DataLayer::default();
    if let Some(v) = read_json::<BTreeMap<String, StepMeta>>("data-step-meta") {
        data.step_meta = v;
    }
    if let Some(v) = read_json::<Vec<EdgeMeta>>("data-edge-meta") {
        data.edge_meta = v;
    }
    if let Some(v) = read_json::<Vec<ManualRefDTO>>("data-process-refs") {
        data.process_refs = v;
    }
    if let Some(v) = read_json::<BTreeMap<String, Vec<String>>>("data-audience-keeps") {
        data.audience_keeps = v;
    }

    // Derive step↔section indexes from step_meta.
    for (step, meta) in &data.step_meta {
        let mut anchors: Vec<String> = Vec::new();
        for r in &meta.manual_refs {
            if !r.anchor.is_empty() && !anchors.contains(&r.anchor) {
                anchors.push(r.anchor.clone());
            }
        }
        if !anchors.is_empty() {
            data.step_to_section.insert(step.clone(), anchors.clone());
            for a in anchors {
                data.section_to_steps
                    .entry(a)
                    .or_default()
                    .push(step.clone());
            }
        }
    }
    data
}
