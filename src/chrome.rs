//! Page chrome (header + footer) for the Section D redesign.
//!
//! Exposes `v2` header/footer renderers. The legacy `v1` chrome stays
//! inline in each page renderer until that page migrates — D1 only wires
//! v2 into `page::render_landing()`; D3/D4/D5 will wire v2 into their
//! respective renderers as they ship.
//!
//! Visual contract: navy band header (`--color-navy`), white logo lockup,
//! flat horizontal nav (5 categories), search input, and a footer that
//! ends with the Treaty 6 land acknowledgment. Inspired by edmonton.ca
//! per the cleanup plan §A.

use maud::{html, Markup};

/// Top of every v2 page. `current_slug` (one of "landing" | "vocabulary"
/// | "roles" | "process" | "standards" | "procedures") gets the
/// `.is-current` class so the active nav item is visually distinguished.
///
/// `assets_prefix` is the relative path back to dist root — empty `""` for
/// pages at the dist root, `"../"` for pages under `dist/step/` or
/// `dist/role/`. Used to prepend nav hrefs.
pub fn header_v2(current_slug: &str, assets_prefix: &str) -> Markup {
    let nav_items = [
        ("index.html", "landing", "Home"),
        ("vocabulary.html", "vocabulary", "Vocabulary"),
        ("roles.html", "roles", "Roles"),
        ("process.html", "process", "Process"),
        ("standards.html", "standards", "Standards"),
        ("procedures.html", "procedures", "Procedures"),
    ];
    html! {
        // Skip-to-content link (WCAG 2.1 AA target). Visible only on focus.
        a.skip-link href="#main" { "Skip to main content" }
        header.coe-header {
            div.coe-header-band {
                div.coe-header-inner {
                    a.coe-logo href=(format!("{assets_prefix}index.html")) {
                        // Logo lockup: monogram square + two-line wordmark.
                        // Mirrors the City's official lockup family without
                        // claiming the real glyphs (we're "inspired by", not
                        // strict-compliance — see the cleanup plan §A).
                        span.coe-logo-mark { "CoE" }
                        span.coe-logo-wordmark {
                            span.coe-logo-line1 { "City of Edmonton" }
                            span.coe-logo-line2 { "Transportation Close-Out" }
                        }
                    }
                    div.coe-header-actions {
                        a.coe-header-action href=(format!("{assets_prefix}closeout_manual_2023.pdf"))
                          target="_blank" rel="noopener" { "Full manual (PDF)" }
                    }
                }
            }
            nav.coe-nav aria-label="Primary" {
                div.coe-nav-inner {
                    ul.coe-nav-list {
                        @for (href, slug, label) in nav_items {
                            li.coe-nav-item {
                                a.coe-nav-link.is-current[slug == current_slug]
                                  href=(format!("{assets_prefix}{href}")) {
                                    (label)
                                }
                            }
                        }
                    }
                    form.coe-search role="search" action="#" {
                        label.coe-search-label for="coe-search-input" { "Search" }
                        input id="coe-search-input" class="coe-search-input"
                            type="search"
                            name="q"
                            placeholder="Search the manual…"
                            autocomplete="off";
                    }
                }
            }
        }
    }
}

/// Bottom of every v2 page. Ends with the Treaty 6 land acknowledgment.
/// `assets_prefix` semantics match [`header_v2`].
pub fn footer_v2(assets_prefix: &str) -> Markup {
    html! {
        footer.coe-footer {
            div.coe-footer-inner {
                div.coe-footer-cols {
                    div.coe-footer-col {
                        h2.coe-footer-heading { "About" }
                        p {
                            "Companion to the "
                            a href=(format!("{assets_prefix}closeout_manual_2023.pdf")) target="_blank" rel="noopener" {
                                "2023 Transportation Contract Close-Out Manual"
                            }
                            ". This site is a navigational resource; the executed
                             Contract Documents govern."
                        }
                    }
                    div.coe-footer-col {
                        h2.coe-footer-heading { "Contact" }
                        ul.coe-footer-list {
                            li { "Contract Close-Out Team" }
                            li { "Infrastructure Delivery" }
                            li { "City of Edmonton" }
                        }
                    }
                    div.coe-footer-col {
                        h2.coe-footer-heading { "Quick links" }
                        ul.coe-footer-list {
                            li { a href=(format!("{assets_prefix}manual.html")) { "Full manual (HTML)" } }
                            li { a href=(format!("{assets_prefix}closeout_manual_2023.pdf")) target="_blank" rel="noopener" { "Manual (PDF)" } }
                            li { a href=(format!("{assets_prefix}process.html")) { "FAC process" } }
                        }
                    }
                }
                p.coe-footer-acknowledgment {
                    "The City of Edmonton acknowledges that we are located on
                     Treaty 6 territory, a traditional gathering place for
                     diverse Indigenous peoples including the Cree, Blackfoot,
                     Métis, Nakota Sioux, Iroquois, Dene, Ojibway/Saulteaux/
                     Anishinaabe, Inuit, and many others whose histories,
                     languages, and cultures continue to influence our
                     vibrant community."
                }
            }
        }
    }
}
