//! `reconcile` — diff the extractor's raw output against the canonical
//! files in `content/manual/` and write a human-readable report.
//!
//! Invoked by `make reconcile YEAR=…`. Reads:
//!
//!   * `content/manual/closeout_manual.md`              (canonical)
//!   * `content/manual/manual_index.toml`               (canonical)
//!   * `content/ingest/raw/<YEAR>/closeout_manual.raw.md` (extractor)
//!   * `content/ingest/raw/<YEAR>/manual_index.raw.toml`  (extractor)
//!
//! Writes `content/ingest/reconciliation/<YEAR>.diff.md` and exits with:
//!
//!   0 — no drift; canonical files match the new PDF.
//!   1 — drift found; review the diff file.
//!   2 — extractor output missing (run `make ingest` first).
//!
//! The diff is intentionally simple: per-section side-by-side dumps,
//! preceded by a heading-tree change summary. Reviewers run their
//! editor's diff tool against the report for deeper inspection.
//!
//! No new crate dependencies — relies on `pulldown-cmark` and `serde`
//! already present in the workspace.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use pulldown_cmark::{Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use serde::Deserialize;

const USAGE: &str = "usage: reconcile --year <YEAR>";

#[derive(Debug, Deserialize)]
struct RawEntry {
    // `number` is loaded for schema symmetry with the canonical file and is
    // not yet used for drift detection. Keep it so a future check can
    // compare numbering shifts (e.g. §2.3 → §2.4).
    #[serde(default)]
    #[allow(dead_code)]
    number: String,
    #[serde(default)]
    slug: String,
    #[serde(default)]
    title: String,
}

#[derive(Debug, Deserialize)]
struct RawIndex {
    #[serde(default)]
    entry: Vec<RawEntry>,
}

#[derive(Debug, Deserialize)]
struct CanonicalIndex {
    #[serde(default)]
    entries: Vec<CanonicalEntry>,
}

#[derive(Debug, Deserialize)]
struct CanonicalEntry {
    // Loaded for schema symmetry; numbering-shift detection is a future check.
    #[allow(dead_code)]
    number: String,
    slug: String,
    title: String,
}

/// One markdown section, keyed by its `{#anchor}` ID. The body is the
/// concatenated text between this heading and the next heading at the
/// same-or-shallower level.
struct Section {
    level: u32,
    anchor: String,
    title: String,
    body: String,
}

fn parse_sections(md: &str) -> Vec<Section> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    let parser = Parser::new_ext(md, opts);

    let mut sections: Vec<Section> = Vec::new();
    let mut in_heading: Option<(u32, String, String)> = None;
    let mut title_buf = String::new();
    let mut body_buf = String::new();

    for ev in parser {
        match ev {
            Event::Start(Tag::Heading { level, id, .. }) => {
                if let Some((lv, anchor, title)) = in_heading.take() {
                    sections.push(Section {
                        level: lv,
                        anchor,
                        title,
                        body: std::mem::take(&mut body_buf),
                    });
                }
                let lv = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                let anchor = id.map(|s| s.to_string()).unwrap_or_default();
                in_heading = Some((lv, anchor, String::new()));
                title_buf.clear();
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((lv, anchor, _)) = in_heading.take() {
                    in_heading = Some((lv, anchor, title_buf.trim().to_string()));
                }
            }
            Event::Text(t) | Event::Code(t) => {
                if in_heading.as_ref().is_some_and(|(_, _, t)| t.is_empty()) {
                    title_buf.push_str(&t);
                } else {
                    body_buf.push_str(&t);
                    body_buf.push(' ');
                }
            }
            _ => {}
        }
    }
    if let Some((lv, anchor, title)) = in_heading.take() {
        sections.push(Section {
            level: lv,
            anchor,
            title,
            body: body_buf,
        });
    }
    sections
}

fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("reconcile: {e:#}");
            ExitCode::from(2)
        }
    }
}

fn run() -> Result<ExitCode> {
    let args: Vec<String> = env::args().collect();
    let mut year: Option<String> = None;
    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--year" => {
                year = args.get(i + 1).cloned();
                i += 2;
            }
            "-h" | "--help" => {
                println!("{USAGE}");
                return Ok(ExitCode::SUCCESS);
            }
            other => anyhow::bail!("unknown arg: {other}\n{USAGE}"),
        }
    }
    let year = year.context(USAGE)?;

    let root = env::var("COE_PROJECT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::current_dir().expect("cwd"));

    let canon_md = root.join("content/manual/closeout_manual.md");
    let canon_index = root.join("content/manual/manual_index.toml");
    let raw_md = root.join(format!("content/ingest/raw/{year}/closeout_manual.raw.md"));
    let raw_index = root.join(format!("content/ingest/raw/{year}/manual_index.raw.toml"));
    let out_dir = root.join("content/ingest/reconciliation");
    let out_path = out_dir.join(format!("{year}.diff.md"));

    if !raw_md.exists() || !raw_index.exists() {
        eprintln!("error: extractor output missing for YEAR={year}");
        eprintln!("       expected: {}", raw_md.display());
        eprintln!("       expected: {}", raw_index.display());
        eprintln!("       run: make ingest PDF=… YEAR={year}");
        return Ok(ExitCode::from(2));
    }
    fs::create_dir_all(&out_dir)?;

    // ── Load all four files ─────────────────────────────────────────
    let canon_md_text = fs::read_to_string(&canon_md)?;
    let raw_md_text = fs::read_to_string(&raw_md)?;
    let canon_idx_text = fs::read_to_string(&canon_index)?;
    let raw_idx_text = fs::read_to_string(&raw_index)?;

    let canon_idx: CanonicalIndex = toml::from_str(&canon_idx_text)
        .with_context(|| format!("parse {}", canon_index.display()))?;
    let raw_idx: RawIndex =
        toml::from_str(&raw_idx_text).with_context(|| format!("parse {}", raw_index.display()))?;

    let canon_sections = parse_sections(&canon_md_text);
    let raw_sections = parse_sections(&raw_md_text);

    let canon_by_anchor: BTreeMap<&str, &Section> = canon_sections
        .iter()
        .filter(|s| !s.anchor.is_empty())
        .map(|s| (s.anchor.as_str(), s))
        .collect();
    let raw_by_anchor: BTreeMap<&str, &Section> = raw_sections
        .iter()
        .filter(|s| !s.anchor.is_empty())
        .map(|s| (s.anchor.as_str(), s))
        .collect();

    let canon_idx_by_slug: BTreeMap<&str, &CanonicalEntry> = canon_idx
        .entries
        .iter()
        .map(|e| (e.slug.as_str(), e))
        .collect();
    let raw_idx_by_slug: BTreeMap<&str, &RawEntry> =
        raw_idx.entry.iter().map(|e| (e.slug.as_str(), e)).collect();

    // ── Build the report ────────────────────────────────────────────
    let mut report = String::new();
    let mut drift = 0usize;

    report.push_str(&format!(
        "# Reconciliation report — {year}\n\nGenerated by `cargo run --bin reconcile -- --year {year}`. \
         Compares the extractor output under `content/ingest/raw/{year}/` against the canonical \
         files in `content/manual/`. See `content/ingest/INGESTION_CHECKLIST.md` Step 3 for how \
         to act on each kind of drift.\n\n",
    ));

    // ── Index drift ─────────────────────────────────────────────────
    report.push_str("## Index drift (manual_index.toml)\n\n");

    let added: Vec<&str> = raw_idx_by_slug
        .keys()
        .filter(|k| !canon_idx_by_slug.contains_key(*k))
        .copied()
        .collect();
    let removed: Vec<&str> = canon_idx_by_slug
        .keys()
        .filter(|k| !raw_idx_by_slug.contains_key(*k))
        .copied()
        .collect();

    if added.is_empty() && removed.is_empty() {
        report.push_str("_No section slugs added or removed between editions._\n\n");
    } else {
        if !added.is_empty() {
            drift += added.len();
            report.push_str("### Added (present in new PDF, missing from canonical)\n\n");
            for slug in &added {
                let title = raw_idx_by_slug
                    .get(slug)
                    .map(|e| e.title.as_str())
                    .unwrap_or("");
                report.push_str(&format!("- `{slug}` — {title}\n"));
            }
            report.push('\n');
        }
        if !removed.is_empty() {
            drift += removed.len();
            report.push_str("### Removed (in canonical, absent from new PDF)\n\n");
            for slug in &removed {
                let title = canon_idx_by_slug
                    .get(slug)
                    .map(|e| e.title.as_str())
                    .unwrap_or("");
                report.push_str(&format!("- `{slug}` — {title}\n"));
            }
            report.push('\n');
        }
    }

    // Renamed/renumbered titles (same slug, different title)
    let mut renamed: Vec<(&str, &str, &str)> = Vec::new();
    for (slug, canon_e) in &canon_idx_by_slug {
        if let Some(raw_e) = raw_idx_by_slug.get(slug) {
            if canon_e.title.trim() != raw_e.title.trim() {
                renamed.push((slug, canon_e.title.as_str(), raw_e.title.as_str()));
            }
        }
    }
    if !renamed.is_empty() {
        drift += renamed.len();
        report.push_str("### Renamed (same slug, different title)\n\n");
        for (slug, old, new) in &renamed {
            report.push_str(&format!(
                "- `{slug}`\n  - canonical: {old}\n  - new PDF:   {new}\n"
            ));
        }
        report.push('\n');
    }

    // ── Section body drift ──────────────────────────────────────────
    report.push_str("## Section body drift (closeout_manual.md)\n\n");

    let mut body_drift: Vec<(&str, &Section, &Section)> = Vec::new();
    for (anchor, canon_sec) in &canon_by_anchor {
        if let Some(raw_sec) = raw_by_anchor.get(anchor) {
            let canon_norm = normalize(&canon_sec.body);
            let raw_norm = normalize(&raw_sec.body);
            if canon_norm != raw_norm {
                body_drift.push((anchor, canon_sec, raw_sec));
            }
        }
    }

    if body_drift.is_empty() {
        report.push_str(
            "_Every anchored section in the canonical markdown matches the extractor output \
             word-for-word (after whitespace normalization)._\n\n",
        );
    } else {
        drift += body_drift.len();
        report.push_str(&format!(
            "**{n} sections differ.** Each entry below shows the canonical body followed by the \
             extractor output. Treat the canonical side as the human-reviewed version; treat the \
             extractor side as the new PDF (filtered through Marker's heuristics).\n\n",
            n = body_drift.len(),
        ));
        for (anchor, c, r) in &body_drift {
            let level_h = "#".repeat((c.level as usize).min(6));
            report.push_str(&format!(
                "{level_h} §{anchor} — {title}\n\n",
                title = c.title,
            ));
            report.push_str("**Canonical (current `closeout_manual.md`):**\n\n```\n");
            report.push_str(c.body.trim());
            report.push_str("\n```\n\n");
            report.push_str("**Extractor (new PDF via Marker):**\n\n```\n");
            report.push_str(r.body.trim());
            report.push_str("\n```\n\n");
        }
    }

    // Sections only in one side (raw side may include extractor artifacts).
    let only_in_canon: Vec<&&str> = canon_by_anchor
        .keys()
        .filter(|k| !raw_by_anchor.contains_key(*k))
        .collect();
    let only_in_raw: Vec<&&str> = raw_by_anchor
        .keys()
        .filter(|k| !canon_by_anchor.contains_key(*k))
        .collect();
    if !only_in_canon.is_empty() || !only_in_raw.is_empty() {
        report.push_str("## Anchor coverage\n\n");
        if !only_in_canon.is_empty() {
            report.push_str(&format!(
                "Anchored only in canonical (missing from extractor output — likely an \
                 extractor artifact, see CHECKLIST Step 3): {}\n\n",
                only_in_canon
                    .iter()
                    .map(|s| format!("`{s}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        if !only_in_raw.is_empty() {
            report.push_str(&format!(
                "Anchored only in extractor output (new in the PDF? or a spurious heading?): {}\n\n",
                only_in_raw
                    .iter()
                    .map(|s| format!("`{s}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
    }

    fs::write(&out_path, &report)?;
    eprintln!("wrote {} ({} drift signals)", out_path.display(), drift);

    if drift == 0 {
        Ok(ExitCode::SUCCESS)
    } else {
        Ok(ExitCode::from(1))
    }
}

/// Whitespace-only normalization so we don't false-flag every reflow.
/// We do not lowercase or strip punctuation — those would hide real content
/// drift behind cosmetic-looking changes.
fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_ws = true;
    for c in s.chars() {
        if c.is_whitespace() {
            if !prev_ws {
                out.push(' ');
            }
            prev_ws = true;
        } else {
            out.push(c);
            prev_ws = false;
        }
    }
    out.trim().to_string()
}
