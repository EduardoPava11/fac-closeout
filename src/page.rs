//! HTML page assembly for the two largest top-level surfaces:
//!
//!  * `render_landing` — `dist/index.html`. The card portal. Three large
//!    entry-point tiles (Process / Standards / Procedures); each links to
//!    its dedicated section page. Vocabulary (§1.1) and Roles (§1.2) live
//!    inside `manual.html` and the header search rather than as separate
//!    tiles. The landing is intentionally short — no long scroll, no
//!    curated content beyond the tiles themselves.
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

// The portal answers "who are you?" — a different question than the chrome
// nav (which answers "what section?"). Role tiles route readers to their
// swimlane-scoped overview page; the chrome's Process / Standards /
// Procedures / Manual-index tabs remain available for section navigation.
const PORTAL_CARDS: &[PortalCard] = &[
    PortalCard {
        href: "role/pm.html",
        eyebrow: "01",
        title: "City Project Managers",
        counts: "Approvals, applications, appeals",
        question: "I manage delivery of the Work.",
        cite: "§1.2 · §2.1.1 · §2.3.1",
        role_class: "tile-blue",
    },
    PortalCard {
        href: "role/fac_team.html",
        eyebrow: "02",
        title: "Inspectors / FAC Team",
        counts: "Observe, check, record, report",
        question: "I conduct formal CCC and FAC inspections.",
        cite: "§1.2 · §2.1.2 · §2.3.2",
        role_class: "tile-green",
    },
    PortalCard {
        href: "role/contractor.html",
        eyebrow: "03",
        title: "Contractors",
        counts: "Repairs, warranty, third-party damage",
        question: "I built the work and maintain it through warranty.",
        cite: "§1.2 · §2.1.3 · §2.2 · §2.3",
        role_class: "tile-amber",
    },
];

/// Quick-links rail — secondary entry points that aren't in the chrome nav.
/// These complement the role tiles above and the section tabs in the nav,
/// covering the "I want to look something up" task rather than the
/// "I want to learn the process" task.
struct QuickLink {
    href: &'static str,
    title: &'static str,
    desc: &'static str,
}

const QUICK_LINKS: &[QuickLink] = &[
    QuickLink {
        href: "deficiencies.html",
        title: "Browse deficiency photos",
        desc: "47 field examples, filterable by material and severity",
    },
    QuickLink {
        href: "manual.html",
        title: "Read the full manual",
        desc: "Tagged HTML, sticky sidebar TOC, Ctrl-F friendly",
    },
    QuickLink {
        href: "closeout_manual_2023.pdf",
        title: "Download the PDF",
        desc: "Authoritative 2023 edition (31 MB)",
    },
];

pub fn render_landing() -> Markup {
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
            body.landing.theme-v2 {
                (crate::chrome::header_v2("landing", ""))
                main id="main" class="landing-portal" {
                    div.portal-intro {
                        p.portal-eyebrow { "Transportation Contract Close-Out" }
                        h1.portal-heading { "Start with your role" }
                        p.portal-lead {
                            "Companion site to the "
                            strong { "City of Edmonton 2023 Transportation Contract Close-Out Manual" }
                            ". Process, Standards, Procedures, and the full Manual Index live in the top navigation — start below if you're new and want a role-scoped overview."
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

                    // Secondary entry points that aren't in the chrome nav.
                    section.portal-quick-links aria-labelledby="quick-links-heading" {
                        h2 #quick-links-heading class="portal-ql-heading" {
                            "Or jump straight to…"
                        }
                        ul.portal-ql-list {
                            @for q in QUICK_LINKS {
                                li.portal-ql-item {
                                    a.portal-ql-link href=(q.href) {
                                        span.portal-ql-title { (q.title) }
                                        span.portal-ql-desc { (q.desc) }
                                    }
                                }
                            }
                        }
                    }
                }
                (crate::chrome::footer_v2(""))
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
