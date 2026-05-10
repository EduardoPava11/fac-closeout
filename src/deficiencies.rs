//! Deficiency photo catalogue loader.
//!
//! Reads `content/deficiencies.toml` into a typed list of entries, then
//! validates every `manual_section_ref` resolves against the manual index
//! and every file in `content/images/` is accounted for (either by an
//! entry or by an explicit allowlist).
//!
//! The loaded list is the input to the Section D-5 redesigned filterable
//! gallery; today the build pipeline only validates and counts.

use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

pub use site_dto::DeficiencyEntry;

use crate::manual_index::ManualIndex;

#[derive(Debug, Deserialize)]
struct DeficienciesFile {
    entries: Vec<DeficiencyEntry>,
}

#[derive(Debug, Clone)]
pub struct Deficiencies {
    entries: Vec<DeficiencyEntry>,
}

impl Deficiencies {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
        let file: DeficienciesFile =
            toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
        Ok(Self {
            entries: file.entries,
        })
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[allow(dead_code)] // Section D-5 consumer.
    pub fn entries(&self) -> &[DeficiencyEntry] {
        &self.entries
    }

    /// Every entry's `manual_section_ref` must resolve to a manual_index
    /// entry by number. Returns a list of bad references for the caller
    /// to format.
    pub fn unresolved_section_refs(&self, idx: &ManualIndex) -> Vec<(String, String)> {
        self.entries
            .iter()
            .filter(|e| idx.by_number(&e.manual_section_ref).is_none())
            .map(|e| (e.file.clone(), e.manual_section_ref.clone()))
            .collect()
    }

    pub fn validate(&self, idx: &ManualIndex) -> Result<()> {
        let bad = self.unresolved_section_refs(idx);
        if !bad.is_empty() {
            anyhow::bail!(
                "deficiencies.toml has {} entries with unresolved manual_section_ref: {:?}",
                bad.len(),
                bad
            );
        }
        Ok(())
    }
}

/// Check that every file in `images_dir` is either listed in
/// `entries` or matches one of the `allowlist` basenames.
#[allow(dead_code)] // Used by tests; Section D-5 may consume from rendering code.
pub fn images_dir_consistency(
    images_dir: &Path,
    entries: &[DeficiencyEntry],
    allowlist: &[&str],
) -> Result<Vec<String>> {
    let listed: HashSet<&str> = entries.iter().map(|e| e.file.as_str()).collect();
    let allow: HashSet<&str> = allowlist.iter().copied().collect();
    let mut missing: Vec<String> = Vec::new();
    if !images_dir.is_dir() {
        return Ok(missing);
    }
    for entry in std::fs::read_dir(images_dir)
        .with_context(|| format!("reading {}", images_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        if !listed.contains(name) && !allow.contains(name) {
            missing.push(name.to_string());
        }
    }
    missing.sort();
    Ok(missing)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn deficiencies_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/deficiencies.toml")
    }

    fn manual_index_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/manual/manual_index.toml")
    }

    fn images_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/images")
    }

    #[test]
    fn loads_all_entries() {
        let d = Deficiencies::load(&deficiencies_path()).expect("deficiencies.toml must parse");
        assert!(
            d.len() >= 40,
            "expected at least 40 entries, got {}",
            d.len()
        );
    }

    #[test]
    fn every_section_ref_resolves() {
        let d = Deficiencies::load(&deficiencies_path()).unwrap();
        let idx = ManualIndex::load(&manual_index_path()).unwrap();
        d.validate(&idx)
            .expect("all manual_section_refs must resolve");
    }

    #[test]
    fn every_image_is_listed() {
        let d = Deficiencies::load(&deficiencies_path()).unwrap();
        // No allowlist today — every image in content/images/ must have
        // an entry. Add to the second argument here only if there's a
        // legitimate non-deficiency image (e.g., a brand mark).
        let missing = images_dir_consistency(&images_dir(), d.entries(), &[]).unwrap();
        assert!(
            missing.is_empty(),
            "{} image(s) in content/images/ have no deficiencies.toml entry: {:?}",
            missing.len(),
            missing
        );
    }

    #[test]
    fn material_classifications_are_known() {
        let d = Deficiencies::load(&deficiencies_path()).unwrap();
        let known = [
            "asphalt",
            "concrete",
            "drainage",
            "streetlight",
            "inspection",
        ];
        for e in d.entries() {
            assert!(
                known.contains(&e.material.as_str()),
                "unknown material {:?} for {}",
                e.material,
                e.file
            );
        }
    }
}
