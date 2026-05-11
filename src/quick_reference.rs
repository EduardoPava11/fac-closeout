//! Quick-reference rails — timings (8), thresholds (13), permits (5).
//!
//! Loads `content/quick_reference.toml` and emits three HTML fragments
//! that get embedded in the relevant section pages:
//!
//!   * timings  → embedded on `process.html` above the SVG diagram
//!   * thresholds → embedded on `standards.html` below the asset grid
//!   * permits  → embedded on `procedures.html` below the procedure cards
//!
//! Each entry renders as a `<a class="qr-pill">` whose href is the full
//! path `manual.html#sec-X-X-X` — quick-ref rails live on pages other
//! than manual.html, so a bare `#sec-…` fragment would dead-end on the
//! current page. Entries without a `ref_section` render as a `<div>`
//! instead and skip the hover animation (see CSS: only `a.qr-pill`
//! transitions on hover).

use std::path::Path;

use anyhow::{Context, Result};
use maud::{html, Markup};
use site_dto::QuickReference;

#[allow(dead_code)]
pub struct QuickRefHtml {
    /// Combined three-column block (used by /manual.html footer if needed).
    pub html: String,
    /// Just the timings column — for embedding inside the Process section.
    pub timings_html: String,
    /// Just the thresholds column — for embedding inside the Standards section.
    pub thresholds_html: String,
    /// Just the permits column — for embedding inside the Procedures section.
    pub permits_html: String,
    pub timing_count: usize,
    pub threshold_count: usize,
    pub permit_count: usize,
}

pub fn load_and_render(path: &Path) -> Result<QuickRefHtml> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let q: QuickReference =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;

    let timings_col = render_column(
        "timings",
        "Timings",
        q.timings
            .iter()
            .map(|t| (t.label.as_str(), t.event.clone(), t.ref_section.as_str())),
    )
    .into_string();

    let thresholds_col = render_column(
        "thresholds",
        "Thresholds",
        q.thresholds.iter().map(|th| {
            let body = if th.action.is_empty() {
                th.limit.clone()
            } else {
                format!("{} — {}", th.limit, th.action)
            };
            (th.metric.as_str(), body, th.ref_section.as_str())
        }),
    )
    .into_string();

    let permits_col = render_column(
        "permits",
        "Permits & notices",
        q.permits
            .iter()
            .map(|p| (p.name.as_str(), p.when.clone(), p.ref_section.as_str())),
    )
    .into_string();

    // Combined block — useful as a fallback / for /manual.html if needed.
    let combined = html! {
        div class="quick-ref" aria-label="Quick reference" {
            (maud::PreEscaped(&timings_col))
            (maud::PreEscaped(&thresholds_col))
            (maud::PreEscaped(&permits_col))
        }
    }
    .into_string();

    Ok(QuickRefHtml {
        html: combined,
        timings_html: timings_col,
        thresholds_html: thresholds_col,
        permits_html: permits_col,
        timing_count: q.timings.len(),
        threshold_count: q.thresholds.len(),
        permit_count: q.permits.len(),
    })
}

/// Render one column (timings / thresholds / permits). Each pill is a
/// `(label, body, ref_section)` triple. Maud auto-escapes every text node
/// and attribute value, replacing the prior bespoke `esc()` helper.
fn render_column<'a, I>(col_id: &str, head: &str, pills: I) -> Markup
where
    I: Iterator<Item = (&'a str, String, &'a str)>,
{
    html! {
        div class="quick-ref-col" data-col=(col_id) {
            div class="quick-ref-head" { (head) }
            @for (label, body, ref_section) in pills {
                (render_pill(label, &body, ref_section))
            }
        }
    }
}

fn render_pill(label: &str, body: &str, ref_section: &str) -> Markup {
    // Anchors target the full manual page. Quick-ref rails live on
    // process.html / standards.html / procedures.html — never on
    // manual.html itself — so a bare `#sec-X-X` fragment would dead-end
    // on the same page.
    let anchor = if ref_section.is_empty() {
        String::new()
    } else {
        format!("manual.html#sec-{}", ref_section.replace('.', "-"))
    };
    html! {
        @if anchor.is_empty() {
            div class="qr-pill" {
                span class="qr-label" { (label) }
                span class="qr-body" { (body) }
                @if !ref_section.is_empty() {
                    span class="qr-ref" { "§" (ref_section) }
                }
            }
        } @else {
            a class="qr-pill" href=(anchor) {
                span class="qr-label" { (label) }
                span class="qr-body" { (body) }
                @if !ref_section.is_empty() {
                    span class="qr-ref" { "§" (ref_section) }
                }
            }
        }
    }
}
