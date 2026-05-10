//! D5: filterable deficiency photo library at `dist/deficiencies.html`.
//!
//! Renders one card per entry in `content/deficiencies.toml`. Filtering
//! is done by toggling `body.filter-material-X` / `body.filter-severity-Y`
//! classes from an inline `<script>`; the CSS in `chrome-v2.css` hides
//! non-matching cards. No WASM dependency.
//!
//! Only emitted when `COE_THEME=v2`. v1 builds skip this page entirely.

use anyhow::{Context, Result};
use maud::{html, PreEscaped, DOCTYPE};
use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use crate::assets;
use crate::chrome;
use crate::deficiencies::Deficiencies;
use crate::manual_index::ManualIndex;

/// Render and write the deficiencies page. Returns the number of cards
/// embedded for the build log.
pub fn render(
    dist_dir: &Path,
    deficiencies: &Deficiencies,
    manual_index: &ManualIndex,
) -> Result<usize> {
    // Distinct material + severity values, sorted so chip ordering is stable
    // across builds.
    let mut materials: BTreeSet<&str> = BTreeSet::new();
    let mut severities: BTreeSet<&str> = BTreeSet::new();
    for e in deficiencies.entries() {
        materials.insert(e.material.as_str());
        severities.insert(e.severity_hint.as_str());
    }

    let materials: Vec<&str> = materials.into_iter().collect();
    let severities: Vec<&str> = severities.into_iter().collect();

    let body = html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="color-scheme" content="light";
                title { "Deficiency photo library — FAC Close-Out" }
                style { (PreEscaped(assets::STYLESHEET)) }
            }
            body.theme-v2.deficiency-library.filter-material-all.filter-severity-all {
                (chrome::header_v2("standards", ""))
                main id="main" class="def-main" {
                    div.def-intro {
                        p.def-eyebrow { "Inspection reference" }
                        h1.def-heading { "Deficiency photo library" }
                        p.def-lead {
                            (deficiencies.entries().len()) " field examples from the 2023 Transportation Contract Close-Out Manual. Filter by infrastructure type and severity; click a card to jump to the governing manual clause."
                        }
                    }

                    section.def-filters aria-label="Filter the gallery" {
                        fieldset.def-filter-group {
                            legend.def-filter-legend { "Material" }
                            div.def-filter-pills {
                                label.def-filter-pill {
                                    input.def-filter-radio type="radio" name="material" value="all" checked;
                                    span { "All" }
                                }
                                @for m in &materials {
                                    label.def-filter-pill {
                                        input.def-filter-radio type="radio" name="material" value=(m);
                                        span { (capitalize(m)) }
                                    }
                                }
                            }
                        }
                        fieldset.def-filter-group {
                            legend.def-filter-legend { "Severity" }
                            div.def-filter-pills {
                                label.def-filter-pill {
                                    input.def-filter-radio type="radio" name="severity" value="all" checked;
                                    span { "All" }
                                }
                                @for s in &severities {
                                    label.def-filter-pill {
                                        input.def-filter-radio type="radio" name="severity" value=(s);
                                        span { (capitalize(s)) }
                                    }
                                }
                            }
                        }
                    }

                    ul.def-grid {
                        @for e in deficiencies.entries() {
                            li.def-card data-material=(e.material) data-severity=(e.severity_hint) {
                                a.def-card-link href=(format!("manual.html#{}",
                                    manual_index
                                        .by_number(&e.manual_section_ref)
                                        .map(|s| s.slug.as_str())
                                        .unwrap_or("part-3"))) {
                                    img.def-card-img
                                        src=(format!("images/{}", e.file))
                                        alt=(e.alt_text)
                                        loading="lazy";
                                    div.def-card-meta {
                                        span.def-card-pill.(format!("def-mat-{}", e.material)) {
                                            (capitalize(&e.material))
                                        }
                                        span.def-card-section {
                                            "§" (e.manual_section_ref)
                                        }
                                    }
                                    h2.def-card-title { (e.caption) }
                                }
                            }
                        }
                    }

                    p.def-empty-state { "No deficiencies match the current filter." }
                }
                (chrome::footer_v2(""))
                script { (PreEscaped(FILTER_SCRIPT)) }
            }
        }
    }
    .into_string();

    let mut out = String::with_capacity(body.len() + 3);
    out.push('\u{FEFF}');
    out.push_str(&body);
    fs::write(dist_dir.join("deficiencies.html"), &out)
        .with_context(|| format!("writing {}/deficiencies.html", dist_dir.display()))?;
    Ok(deficiencies.entries().len())
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().chain(chars).collect(),
        None => String::new(),
    }
}

/// Inline filter handler. Toggles `body.filter-{group}-{value}` classes
/// so `chrome-v2.css` can hide non-matching cards via attribute selectors.
/// Also parses `?material=…&severity=…` query params on page load so
/// D2's landing chips can deeplink into a pre-filtered gallery.
const FILTER_SCRIPT: &str = r#"
(function() {
  var body = document.body;

  function applyFilter(name, value) {
    var prefix = 'filter-' + name + '-';
    Array.from(body.classList).forEach(function(c) {
      if (c.indexOf(prefix) === 0) body.classList.remove(c);
    });
    body.classList.add(prefix + value);
    var radio = document.querySelector('.def-filter-radio[name="' + name + '"][value="' + value + '"]');
    if (radio) radio.checked = true;
  }

  // Wire change handlers on every radio.
  document.querySelectorAll('.def-filter-radio').forEach(function(r) {
    r.addEventListener('change', function(e) {
      applyFilter(e.target.name, e.target.value);
    });
  });

  // Initial state from URL — supports D2 chip deeplinks.
  var params = new URLSearchParams(location.search);
  ['material', 'severity'].forEach(function(name) {
    var v = params.get(name);
    if (v) applyFilter(name, v);
  });
})();
"#;
