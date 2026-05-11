//! Per-section dedicated entry-point pages — `dist/{section_slug}.html`.
//!
//! Five pages, one per reader question (Vocabulary, Roles, Process,
//! Standards, Procedures). The landing portal links into these so the
//! landing itself can be a short card grid instead of a long scroll.
//!
//! Page chrome (header nav, footer, Treaty 6 acknowledgment) is shared
//! across all five via `crate::chrome::header_v2` / `footer_v2`. The body
//! markup is produced by the `landing_sections::render_*` family — one
//! renderer per slug. This module is the shell; `landing_sections` is
//! the content.

use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::fs;

const CSS: &str = crate::assets::STYLESHEET;

pub struct SectionPage {
    pub slug: &'static str,       // url filename without .html
    pub page_title: &'static str, // <title>
    pub heading: &'static str,    // h1 over the body
    pub lead: &'static str,       // tagline shown beneath h1
    pub body: Markup,             // the section body markup
}

pub fn write_all(out_dir: &str, pages: &[SectionPage], theme: &str) -> anyhow::Result<usize> {
    fs::create_dir_all(out_dir)?;
    let mut count = 0usize;
    for p in pages {
        let html_doc = render(p, theme);
        let path = format!("{out_dir}/{}.html", p.slug);
        let mut output = String::with_capacity(html_doc.0.len() + 3);
        output.push('\u{FEFF}');
        output.push_str(&html_doc.0);
        fs::write(&path, &output)?;
        count += 1;
    }
    Ok(count)
}

fn render(p: &SectionPage, theme: &str) -> Markup {
    let body_inner = html! {
        main id="main" class="section-main" {
            div.section-page-intro {
                h1.section-page-heading { (p.heading) }
                p.section-page-lead { (p.lead) }
            }
            (PreEscaped(p.body.0.clone()))
        }
    };

    let body_classes = if theme == "v2" {
        format!("section-page theme-v2 slug-{}", p.slug)
    } else {
        "section-page".to_string()
    };

    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="color-scheme" content="light";
                title { (p.page_title) }
                style { (PreEscaped(CSS)) }
            }
            body class=(body_classes) {
                @if theme == "v2" {
                    (crate::chrome::header_v2(p.slug, ""))
                    (body_inner)
                    (crate::chrome::footer_v2(""))
                } @else {
                    header.topbar {
                        div.topbar-inner {
                            a.btn-link.back-to-portal href="index.html" { "← All sections" }
                            div.brand.brand-compact {
                                span.brand-mark { "FAC" }
                                div.brand-text {
                                    div.brand-title { (p.heading) }
                                }
                            }
                            div.topbar-actions {
                                a.btn-link href="manual.html" { "Full manual" }
                                a.btn-link href="closeout_manual_2023.pdf" target="_blank" rel="noopener" { "PDF ↗" }
                            }
                        }
                    }
                    main class="section-main" {
                        div.section-page-intro {
                            h1.section-page-heading { (p.heading) }
                            p.section-page-lead { (p.lead) }
                        }
                        (PreEscaped(p.body.0.clone()))
                    }
                    footer.site-footer {
                        div.footer-inner {
                            div.footer-row {
                                "Source: "
                                a href="closeout_manual_2023.pdf" target="_blank" rel="noopener" { "2023 Transportation Contract Close-Out Manual (PDF)" }
                                " " (PreEscaped("&middot;")) " "
                                a href="manual.html" { "Full manual (single page)" }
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
