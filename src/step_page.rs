//! Per-step deep pages. One HTML file per modeled step at
//! `dist/step/{step_id}.html`. The landing diagram links into these.

use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::collections::BTreeMap;
use std::fs;

use crate::manual::Manual;
use crate::model::{Edge, Model};
use site_dto::StepMeta;

const CSS: &str = crate::assets::STYLESHEET;

/// Render and write every step page for `diagram_id`. Returns the count
/// written.
pub fn render_all(
    out_dir: &str,
    diagram_id: &str,
    model: &Model,
    step_meta: &BTreeMap<String, StepMeta>,
    manual: &Manual,
    theme: &str,
) -> anyhow::Result<usize> {
    let dir = format!("{out_dir}/step");
    fs::create_dir_all(&dir)?;

    let label_by_id: BTreeMap<&str, &str> = model
        .step
        .iter()
        .filter(|s| s.diagram == diagram_id)
        .map(|s| (s.id.as_str(), s.label.as_str()))
        .collect();
    let role_by_id: BTreeMap<&str, &str> = model
        .step
        .iter()
        .filter(|s| s.diagram == diagram_id)
        .map(|s| (s.id.as_str(), s.lane.as_str()))
        .collect();

    let edges_for_diagram: Vec<&Edge> = model
        .edge
        .iter()
        .filter(|e| e.diagram == diagram_id)
        .collect();

    let mut count = 0usize;
    for step in model.step.iter().filter(|s| s.diagram == diagram_id) {
        let meta = match step_meta.get(&step.id) {
            Some(m) => m,
            None => continue,
        };

        let prev_ids: Vec<&str> = edges_for_diagram
            .iter()
            .filter(|e| e.target == step.id)
            .map(|e| e.source.as_str())
            .collect();
        let next_ids: Vec<&str> = edges_for_diagram
            .iter()
            .filter(|e| e.source == step.id)
            .map(|e| e.target.as_str())
            .collect();

        let html_doc = render_one(
            meta,
            manual,
            &prev_ids,
            &next_ids,
            &label_by_id,
            &role_by_id,
            theme,
        );
        let path = format!("{dir}/{}.html", step.id);
        let mut output = String::with_capacity(html_doc.0.len() + 3);
        output.push('\u{FEFF}');
        output.push_str(&html_doc.0);
        fs::write(&path, &output)?;
        count += 1;
    }
    Ok(count)
}

fn render_one(
    meta: &StepMeta,
    manual: &Manual,
    prev_ids: &[&str],
    next_ids: &[&str],
    label_by_id: &BTreeMap<&str, &str>,
    role_by_id: &BTreeMap<&str, &str>,
    theme: &str,
) -> Markup {
    let title = format!(
        "{} — {}",
        meta.label,
        role_label(&meta.lane, &meta.lane_title)
    );

    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="color-scheme" content="light";
                title { (title) }
                style { (PreEscaped(CSS)) }
            }
            body.step-page.(format!("role-{}", meta.lane)).(if theme == "v2" { "theme-v2" } else { "" }) {
                @if theme == "v2" {
                    (crate::chrome::header_v2("process", "../"))
                } @else {
                    header.step-topbar {
                        div.topbar-inner {
                            a.btn-link.back-to-diagram href="../process.html" { "← Back to diagram" }
                            div.brand.brand-compact {
                                span.brand-mark { "FAC" }
                                div.brand-text {
                                    div.brand-title { "Transportation Contract Close-Out" }
                                }
                            }
                            div.topbar-actions {
                                a.btn-link href="../manual.html" { "Full manual" }
                                a.btn-link href="../closeout_manual_2023.pdf" target="_blank" rel="noopener" { "PDF ↗" }
                            }
                        }
                    }
                }

                main id="main" class="step-main" {
                    article.step-card {
                        div.step-card-header {
                            span.role-badge.(format!("role-{}", meta.lane)) {
                                (role_label(&meta.lane, &meta.lane_title))
                            }
                            h1.step-label { (meta.label) }
                            div.step-citations {
                                @for r in &meta.manual_refs {
                                    a.step-section-ref href=(format!("../manual.html#{}", r.anchor)) {
                                        "§" (r.section)
                                        @if !r.title.is_empty() { " " (r.title) }
                                    }
                                    @if r.pdf_page > 0 {
                                        a.step-pdf-ref href=(format!("../closeout_manual_2023.pdf#page={}", r.pdf_page)) target="_blank" rel="noopener" {
                                            "p." (r.pdf_page)
                                        }
                                    }
                                }
                            }
                        }

                        section.step-body {
                            @if meta.manual_refs.is_empty() {
                                p.no-manual { "This step is part of the process flow but has no dedicated manual section. See the " a href="../manual.html" { "full manual" } " for surrounding context." }
                            } @else {
                                @for r in &meta.manual_refs {
                                    @let section_html = extract_section_html(&manual.html, &r.anchor);
                                    @if let Some(content) = section_html {
                                        div.cited-section {
                                            (PreEscaped(content))
                                        }
                                    } @else {
                                        div.cited-section.cited-section-missing {
                                            "Section " (r.section) " (" (r.title) ") referenced but content not found in the manual transcription."
                                        }
                                    }
                                }
                            }
                        }
                    }

                    nav.step-nav aria-label="Process navigation" {
                        div.step-nav-row {
                            div.step-nav-prev {
                                @if prev_ids.is_empty() {
                                    span.step-nav-empty { "Start of process" }
                                } @else {
                                    span.step-nav-label { "Previous" }
                                    @for pid in prev_ids {
                                        @let role = role_by_id.get(pid).copied().unwrap_or("");
                                        @let label = label_by_id.get(pid).copied().unwrap_or(pid);
                                        a.step-nav-pill.(format!("role-{}", role)) href=(format!("{}.html", pid)) {
                                            span.step-nav-arrow { "←" }
                                            span.step-nav-text { (label) }
                                        }
                                    }
                                }
                            }
                            div.step-nav-next {
                                @if next_ids.is_empty() {
                                    span.step-nav-empty { "End of process" }
                                } @else {
                                    span.step-nav-label { "Next" }
                                    @for nid in next_ids {
                                        @let role = role_by_id.get(nid).copied().unwrap_or("");
                                        @let label = label_by_id.get(nid).copied().unwrap_or(nid);
                                        a.step-nav-pill.(format!("role-{}", role)) href=(format!("{}.html", nid)) {
                                            span.step-nav-text { (label) }
                                            span.step-nav-arrow { "→" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                @if theme == "v2" {
                    (crate::chrome::footer_v2("../"))
                } @else {
                    footer.site-footer {
                        div.footer-inner {
                            div.footer-row {
                                "Source: "
                                a href="../closeout_manual_2023.pdf" target="_blank" rel="noopener" { "2023 Transportation Contract Close-Out Manual (PDF)" }
                                " " (PreEscaped("&middot;")) " "
                                a href="../manual.html" { "Full manual (single page)" }
                            }
                            div.footer-row.muted {
                                "General explanatory resource. The Manual and the executed Contract Documents govern."
                            }
                        }
                    }
                }
            }
        }
    }
}

fn role_label(lane_id: &str, lane_title: &str) -> String {
    if !lane_title.is_empty() {
        return lane_title.to_string();
    }
    match lane_id {
        "pm" => "Project Manager".to_string(),
        "fac_team" => "FAC Team".to_string(),
        "contractor" => "Contractor".to_string(),
        other => other.to_string(),
    }
}

/// Slice out one `<section class="manual-section" id="ANCHOR">…</section>`
/// block from the rendered manual HTML. Sections are emitted flat by
/// `manual::wrap_sections`, so a single forward search to `</section>` is
/// sufficient.
fn extract_section_html(manual_html: &str, anchor: &str) -> Option<String> {
    let opener = format!(r#"<section class="manual-section" id="{}">"#, anchor);
    let start = manual_html.find(&opener)?;
    let body_start = start + opener.len();
    let close = "</section>";
    let end_rel = manual_html[body_start..].find(close)?;
    Some(manual_html[body_start..body_start + end_rel].to_string())
}
