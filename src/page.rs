//! HTML page assembly for the two largest top-level surfaces:
//!
//!  * `render_landing` — `dist/index.html`. The card portal. Five large
//!    entry-point tiles (Vocabulary / Roles / Process / Standards /
//!    Procedures); each links to its dedicated section page. The landing
//!    is intentionally short — no long scroll, no curated content beyond
//!    the tiles themselves.
//!
//!  * `render_manual_fallback` — `dist/manual.html`. The full manual on
//!    one page, with a sticky left-rail sidebar TOC sourced from
//!    `manual_index.toml` (the PDF-authoritative index). Each TOC row is
//!    a `#sec-X-X` anchor that scrolls the body to the matching section.
//!    Despite the historical name (when this surface was just a Ctrl-F
//!    fallback) it is now a primary destination — the SVG diagram, the
//!    Manual Index page, and the curated section pages all deeplink
//!    into it.

use maud::{html, Markup, PreEscaped, DOCTYPE};

use crate::manual::Manual;
use crate::manual_index::{ManualIndex, ManualIndexEntry};

const CSS: &str = crate::assets::STYLESHEET;

const TITLE: &str = "Edmonton Transportation Contract Close-Out — 2023 Manual";

struct PortalCard {
    href: &'static str,
    eyebrow: &'static str,
    title: &'static str,
    counts: &'static str,
    question: &'static str,
    cite: &'static str,
    role_class: &'static str,
}

const PORTAL_CARDS: &[PortalCard] = &[
    PortalCard {
        href: "vocabulary.html",
        eyebrow: "01",
        title: "Vocabulary",
        counts: "9 defined terms",
        question: "What do these words mean?",
        cite: "§1.1",
        role_class: "tile-blue",
    },
    PortalCard {
        href: "roles.html",
        eyebrow: "02",
        title: "Roles",
        counts: "5 stakeholders",
        question: "Who is responsible for what?",
        cite: "§1.2 + §1.3",
        role_class: "tile-green",
    },
    PortalCard {
        href: "process.html",
        eyebrow: "03",
        title: "Process",
        counts: "24 steps · 8 timings · clickable diagram",
        question: "What happens, in what order, by when?",
        cite: "Part 2",
        role_class: "tile-amber",
    },
    PortalCard {
        href: "standards.html",
        eyebrow: "04",
        title: "Standards",
        counts: "10 asset chapters · 12 thresholds",
        question: "What counts as a deficiency?",
        cite: "Part 3",
        role_class: "tile-blue",
    },
    PortalCard {
        href: "procedures.html",
        eyebrow: "05",
        title: "Procedures",
        counts: "6 cross-cutting protocols",
        question: "What if it's unusual or disputed?",
        cite: "§2 + §3.1, §3.2",
        role_class: "tile-green",
    },
];

pub fn render_landing(theme: &str) -> Markup {
    let portal_body = html! {
        main id="main" class="landing-portal" {
            div.portal-intro {
                p.portal-eyebrow { "Pick where to start" }
                h1.portal-heading { "FAC Process Close-Out" }
                p.portal-lead {
                    "An educational resource derived from the "
                    strong { "City of Edmonton 2023 Transportation Contract Close-Out Manual" }
                    ". Five entry points — pick the question you arrived with."
                }
            }
            div.portal-grid {
                @for c in PORTAL_CARDS {
                    a.portal-card.(c.role_class) href=(c.href) {
                        div.portal-card-eyebrow { (c.eyebrow) }
                        div.portal-card-title { (c.title) }
                        div.portal-card-question { (c.question) }
                        div.portal-card-counts { (c.counts) }
                        div.portal-card-foot {
                            span.portal-card-cite { (c.cite) }
                            span.portal-card-arrow { "→" }
                        }
                    }
                }
            }
        }
    };

    if theme == "v2" {
        return html! {
            (DOCTYPE)
            html lang="en" {
                head {
                    meta charset="utf-8";
                    meta name="viewport" content="width=device-width, initial-scale=1";
                    meta name="color-scheme" content="light";
                    title { (TITLE) }
                    style { (PreEscaped(CSS)) }
                }
                body.landing.theme-v2 {
                    (crate::chrome::header_v2("landing", ""))
                    (portal_body)
                    (crate::chrome::footer_v2(""))
                }
            }
        };
    }

    // v1 (legacy): inline topbar + footer, identical to pre-D1 output.
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="color-scheme" content="light";
                title { (TITLE) }
                style { (PreEscaped(CSS)) }
            }
            body.landing {
                header.topbar {
                    div.topbar-inner {
                        div.brand {
                            span.brand-mark { "FAC" }
                            div.brand-text {
                                div.brand-title { "Transportation Contract Close-Out" }
                                div.brand-sub { "City of Edmonton " (PreEscaped("&middot;")) " 2023 Manual" }
                            }
                        }
                        div.topbar-actions {
                            a.btn-link href="manual.html" { "Full manual" }
                            a.btn-link href="closeout_manual_2023.pdf" target="_blank" rel="noopener" { "PDF ↗" }
                        }
                    }
                }

                (portal_body)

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

pub fn render_manual_fallback(manual: &Manual, index: &ManualIndex) -> Markup {
    let roots: Vec<&ManualIndexEntry> = index
        .entries()
        .iter()
        .filter(|e| e.parent.is_empty())
        .collect();
    html! {
        (DOCTYPE)
        html lang="en" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="color-scheme" content="light";
                title { "Closeout Manual — full text" }
                style { (PreEscaped(CSS)) }
            }
            body.theme-v2.section-page.fallback-page {
                (crate::chrome::header_v2("manual-index", ""))
                main id="main" class="section-main" {
                    div.manual-layout {
                        aside.manual-toc-sidebar aria-label="Manual section index" {
                            h2 { "Sections" }
                            ol.manual-toc-list {
                                @for root in &roots {
                                    (render_toc_entry(root, index, 1))
                                }
                            }
                        }
                        div.manual-body {
                            div.section-page-intro {
                                h1.section-page-heading { "2023 Transportation Contract Close-Out Manual" }
                                p.section-page-lead {
                                    "Full text of the manual, in PDF order. Use the side index to jump between sections, or Ctrl-F to search. The "
                                    a href="closeout_manual_2023.pdf" target="_blank" rel="noopener" { "PDF (↗)" }
                                    " is the authoritative source."
                                }
                            }
                            article.manual {
                                (PreEscaped(&manual.html))
                            }
                        }
                    }
                }
                (crate::chrome::footer_v2(""))
            }
        }
    }
}

/// Sidebar TOC row. Mirrors `manual_index_page::render_entry` but with
/// smaller-footprint classes for the sticky rail. Recursive: children
/// nest under their parent so the hierarchy stays visible.
fn render_toc_entry(entry: &ManualIndexEntry, index: &ManualIndex, depth: usize) -> Markup {
    let children: Vec<&ManualIndexEntry> = index
        .entries()
        .iter()
        .filter(|e| e.parent == entry.number)
        .collect();
    html! {
        li.(format!("manual-toc-item manual-toc-depth-{depth}")) {
            a.manual-toc-link href=(format!("#{}", entry.slug)) {
                span.manual-toc-number { (toc_number(&entry.number)) }
                span.manual-toc-title { (entry.title) }
            }
            @if !children.is_empty() {
                ol.manual-toc-children {
                    @for c in &children {
                        (render_toc_entry(c, index, depth + 1))
                    }
                }
            }
        }
    }
}

fn toc_number(number: &str) -> String {
    if let Some(rest) = number.strip_prefix("sec-") {
        if rest == "intro" {
            return String::new();
        }
        if let Some(letter) = rest.strip_prefix("appendix-") {
            return format!("App.{}", letter.to_uppercase());
        }
        return rest.to_uppercase();
    }
    if let Some(rest) = number.strip_prefix("part-") {
        return format!("Part {rest}");
    }
    number.to_string()
}
