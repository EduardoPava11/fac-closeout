//! Authoritative structural index of the 2023 Transportation Contract Close
//! Out Manual PDF. Loaded from `content/manual/manual_index.toml` at build
//! time. Used by (in order of arrival):
//!
//! * Phase 2 (this file) — sanity-check that every heading in the markdown
//!   transcription resolves to a known section.
//! * Phase 7 — cross-reference deficiency photos to the correct PDF
//!   subsection (`manual_section_ref`).
//! * Section D (redesign) — render "Manual §3.3.4" deeplinks on every
//!   subsection page, plus PDF page-range download offers.
//!
//! See `content/manual/RECONCILIATION.md` for the editorial rules that
//! govern divergences between this index and the markdown transcription.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

/// One row of `manual_index.toml`. Several fields are not read yet; they are
/// consumed in later phases of the cleanup plan:
///   * `title`, `has_tables`, `pdf_toc_listed` — Section D (redesigned manual
///     subsection template), for "Manual §3.3.4 — Vertical Displacement"
///     deeplinks and "Download this section (PDF, pages 17)" affordances.
///   * `has_figures` — Phase 7 (deficiency photo gallery), as the cross-check
///     when validating `deficiencies.toml` entries.
///
/// The field-level `dead_code` allow is preferable to deleting fields,
/// because the upstream PDF will keep emitting them and the test
/// `every_md_heading_maps_to_index` exercises the parse path end-to-end.
#[allow(dead_code)]
#[derive(Debug, Clone, Deserialize)]
pub struct ManualIndexEntry {
    pub number: String,
    pub slug: String,
    pub title: String,
    pub parent: String,
    pub pdf_page_start: u32,
    pub pdf_page_end: u32,
    pub has_tables: bool,
    pub has_figures: bool,
    pub pdf_toc_listed: bool,
}

#[derive(Debug, Clone, Deserialize)]
struct ManualIndexFile {
    entries: Vec<ManualIndexEntry>,
}

#[derive(Debug, Clone)]
pub struct ManualIndex {
    entries: Vec<ManualIndexEntry>,
    by_slug: BTreeMap<String, usize>,
    by_number: BTreeMap<String, usize>,
}

impl ManualIndex {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("read manual_index.toml at {}", path.display()))?;
        let file: ManualIndexFile = toml::from_str(&text)
            .with_context(|| format!("parse manual_index.toml at {}", path.display()))?;
        Self::from_entries(file.entries)
    }

    pub fn from_entries(entries: Vec<ManualIndexEntry>) -> Result<Self> {
        let mut by_slug = BTreeMap::new();
        let mut by_number = BTreeMap::new();
        for (i, e) in entries.iter().enumerate() {
            if by_slug.insert(e.slug.clone(), i).is_some() {
                anyhow::bail!("duplicate slug in manual_index.toml: {}", e.slug);
            }
            if by_number.insert(e.number.clone(), i).is_some() {
                anyhow::bail!("duplicate number in manual_index.toml: {}", e.number);
            }
        }
        // Validate parent references resolve.
        for e in &entries {
            if !e.parent.is_empty() && !by_number.contains_key(&e.parent) {
                anyhow::bail!(
                    "manual_index.toml entry {} has unknown parent {}",
                    e.number,
                    e.parent
                );
            }
            // Page range sanity.
            if e.pdf_page_end < e.pdf_page_start {
                anyhow::bail!(
                    "manual_index.toml entry {} has end<start ({}..{})",
                    e.number,
                    e.pdf_page_start,
                    e.pdf_page_end
                );
            }
        }
        Ok(Self {
            entries,
            by_slug,
            by_number,
        })
    }

    #[allow(dead_code)] // Used in tests today; Section D will consume from rendering code.
    pub fn by_slug(&self, slug: &str) -> Option<&ManualIndexEntry> {
        self.by_slug.get(slug).and_then(|&i| self.entries.get(i))
    }

    #[allow(dead_code)]
    pub fn by_number(&self, number: &str) -> Option<&ManualIndexEntry> {
        self.by_number
            .get(number)
            .and_then(|&i| self.entries.get(i))
    }

    #[allow(dead_code)] // Section D consumer.
    pub fn entries(&self) -> &[ManualIndexEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[allow(dead_code)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn index_path() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/manual/manual_index.toml")
    }

    #[test]
    fn loads() {
        let idx = ManualIndex::load(&index_path()).expect("manual_index.toml must parse");
        assert!(idx.len() > 50, "expected many entries, got {}", idx.len());
    }

    #[test]
    fn part_anchors_present() {
        let idx = ManualIndex::load(&index_path()).unwrap();
        for slug in ["part-1", "part-2", "part-3"] {
            assert!(idx.by_slug(slug).is_some(), "missing {slug}");
        }
    }

    #[test]
    fn deficiency_photo_subsections_have_figures() {
        let idx = ManualIndex::load(&index_path()).unwrap();
        for n in [
            "3.3.1", "3.3.2", "3.3.3", "3.3.4", "3.3.5", "3.3.6", "3.3.7", "3.3.8", "3.4.1",
            "3.4.2", "3.4.3", "3.4.4", "3.4.5", "3.4.6", "3.4.7", "3.4.8",
        ] {
            let e = idx
                .by_number(n)
                .unwrap_or_else(|| panic!("missing entry {n}"));
            assert!(
                e.has_figures,
                "§{} should be marked has_figures=true (deficiency photo subsection)",
                n
            );
        }
    }

    #[test]
    fn parents_resolve() {
        // Constructor validates parent refs; this just exercises it on the real file.
        let _ = ManualIndex::load(&index_path()).expect("parents must resolve");
    }

    /// Every `### N.N.N` (or `## N.N`, `#### N.N.N.N`) heading in the
    /// markdown transcription resolves to a `manual_index.toml` entry by
    /// slug. If this fails after an edit, either update the index or the
    /// markdown's `{#sec-...}` anchor.
    #[test]
    fn every_md_heading_maps_to_index() {
        let idx = ManualIndex::load(&index_path()).unwrap();
        let md_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("content/manual/closeout_manual.md");
        let md = std::fs::read_to_string(&md_path).expect("read closeout_manual.md");

        let mut missing: Vec<String> = Vec::new();
        for line in md.lines() {
            let trimmed = line.trim_start();
            if !trimmed.starts_with('#') {
                continue;
            }
            // Heading lines have a trailing `{#slug}`. Extract it.
            let Some(start) = trimmed.find("{#") else {
                continue;
            };
            let after = &trimmed[start + 2..];
            let Some(end) = after.find('}') else {
                continue;
            };
            let slug = &after[..end];
            if idx.by_slug(slug).is_none() {
                missing.push(slug.to_string());
            }
        }
        assert!(
            missing.is_empty(),
            "markdown headings with slugs not in manual_index.toml: {:?}",
            missing
        );
    }
}
