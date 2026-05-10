//! Per-section dedicated entry-point pages — `dist/{section_slug}.html`.
//!
//! Each of the five reader-question sections gets its own page so the
//! landing can be a card portal instead of a long scroll. The page chrome
//! is shared (header, topbar, role pills, footer); the body is whatever
//! Markup the section renderer produced (see `landing_sections::render_*`).

use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::fs;

use crate::page::ROLE_PILL_SCRIPT;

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
    let is_process = p.slug == "process";
    let body_inner = html! {
        // Role-pill filter sits below the v2 nav (process page only).
        @if is_process {
            div.role-pills.role-pills-top {
                span.role-pills-label { "View as:" }
                button.role-pill.is-active data-role="all" type="button" { "All" }
                button.role-pill data-role="pm" type="button" { "Project Manager" }
                button.role-pill data-role="contractor" type="button" { "Contractor" }
                button.role-pill data-role="fac_team" type="button" { "FAC Team" }
            }
        }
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
                            @if is_process {
                                div.role-pills.role-pills-top {
                                    span.role-pills-label { "View as:" }
                                    button.role-pill.is-active data-role="all" type="button" { "All" }
                                    button.role-pill data-role="pm" type="button" { "Project Manager" }
                                    button.role-pill data-role="contractor" type="button" { "Contractor" }
                                    button.role-pill data-role="fac_team" type="button" { "FAC Team" }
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
                // Wire the pill click handlers only on /process.html.
                @if is_process {
                    script { (PreEscaped(ROLE_PILL_SCRIPT)) }
                }
            }
        }
    }
}
