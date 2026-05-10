//! HTML page assembly. Two entry points:
//!  - `render_landing` — card-portal landing. Five large entry-point cards
//!    (Vocabulary / Roles / Process / Standards / Procedures), each linking
//!    to its own dedicated section page. No long scroll on the landing.
//!  - `render_manual_fallback` — single-page full manual (Ctrl-F escape hatch),
//!    written to `/manual.html`.

use maud::{html, Markup, PreEscaped, DOCTYPE};

use crate::manual::Manual;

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
                    (crate::chrome::header_v2("landing"))
                    (portal_body)
                    (crate::chrome::footer_v2())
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

/// Inline IIFE that wires the role pills' click handlers. Used only on the
/// section page that contains the diagram (process.html). Toggles body
/// classes that the SVG's CSS uses to dim non-matching cells.
pub const ROLE_PILL_SCRIPT: &str = r#"
(function(){
  var pills = document.querySelectorAll('.role-pill');
  pills.forEach(function(p){
    p.addEventListener('click', function(){
      var role = p.dataset.role || 'all';
      pills.forEach(function(q){ q.classList.toggle('is-active', q===p); });
      document.body.classList.remove('filter-pm','filter-contractor','filter-fac_team');
      if (role !== 'all') document.body.classList.add('filter-' + role);
    });
  });
})();
"#;

pub fn render_manual_fallback(manual: &Manual) -> Markup {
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
            // Reconciled to use the same `body.section-page` chrome as
            // section pages — single-column scroll, uniform topbar + footer,
            // no legacy TOC drawer.
            body.section-page.fallback-page {
                header.topbar {
                    div.topbar-inner {
                        a.btn-link.back-to-portal href="index.html" { "← All sections" }
                        div.brand.brand-compact {
                            span.brand-mark { "FAC" }
                            div.brand-text {
                                div.brand-title { "Full closeout manual" }
                            }
                        }
                        div.topbar-actions {
                            a.btn-link href="closeout_manual_2023.pdf" target="_blank" rel="noopener" { "PDF ↗" }
                            button.btn-link onclick="window.print()" { "Print" }
                        }
                    }
                }
                main.section-main {
                    div.section-page-intro {
                        h1.section-page-heading { "Full closeout manual" }
                        p.section-page-lead { "Single-page render of the 2023 Transportation Contract Close-Out Manual. Use Ctrl-F to search, the Print button to print, or the PDF button for the authoritative source." }
                    }
                    article.manual {
                        (PreEscaped(&manual.html))
                    }
                }
                footer.site-footer {
                    div.footer-inner {
                        div.footer-row {
                            "Source: "
                            a href="closeout_manual_2023.pdf" target="_blank" rel="noopener" { "2023 Transportation Contract Close-Out Manual (PDF)" }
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
