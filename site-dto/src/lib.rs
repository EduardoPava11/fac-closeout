//! Typed row records for the TOML content files. Each struct mirrors one
//! `[[entries]]` block (or one of the three column types inside the
//! `QuickReference` envelope) and is deserialized by the corresponding
//! loader in the root crate:
//!
//!   * `QuickReference` ← `content/quick_reference.toml`
//!     (consumed by `crate::quick_reference`)
//!   * `DeficiencyEntry` ← `content/deficiencies.toml`
//!     (consumed by `crate::deficiencies`)
//!
//! The crate has no business logic — it exists only to keep the schemas
//! co-located in one file so a contributor can audit the wire shapes at
//! a glance.

use serde::{Deserialize, Serialize};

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

// ----------------- Deficiency photo library --------------------------------

/// One row of `content/deficiencies.toml` — a deficiency photo with its
/// material classification, defect family, editorial severity hint, and
/// the PDF section that defines it.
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
