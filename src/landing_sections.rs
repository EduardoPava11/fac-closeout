//! Body markup for the three reader-question pages. Each `render_*`
//! function returns the section body that `section_page.rs` wraps in
//! shared chrome to produce one of:
//!
//!  1. **Process**     — "What happens, in what order, by when?" (Part 2)
//!  2. **Standards**   — "What counts as a deficiency?"          (Part 3)
//!  3. **Procedures**  — "What if it's unusual or disputed?"     (§2 + §3.1, §3.2)
//!
//! Vocabulary (§1.1) and Roles (§1.2) used to live here as the first two
//! pages. They were removed in favour of folding their content into
//! `manual.html` — the markdown transcription already carries the
//! §1.1 glossary verbatim and the §1.2 roles table verbatim. The
//! header search makes them reachable in one keystroke.
//!
//! Every clickable element resolves to `manual.html#sec-X-X` — there are
//! no per-step scaffold pages. Asset cards open the matching Part 3
//! anchor; the Process page additionally renders the FAC General Process
//! diagram as an auxiliary visual whose cells are themselves manual-anchor
//! deeplinks.
//!
//! The data lives in `const` arrays at the top of this file (ASSETS,
//! PROCEDURES, PROCESS_SPINE). Every claim in those arrays was audited
//! against the PDF in May 2026; see the commit history for the audit
//! findings.

use maud::{html, Markup, PreEscaped};

use crate::diagram_render::RenderedDiagram;

// ─── Section: Standards (Part 3 asset chapters) ──────────────────────────
struct AssetCategory {
    name: &'static str,
    section: &'static str,
    icon: &'static str,
    summary: &'static str,
}

const ASSETS: &[AssetCategory] = &[
    AssetCategory { name: "Concrete",         section: "3-3",  icon: "▣", summary: "Cracking · spalling · gouging · vertical displacement · joint separation · ponding · disfigurement · undermining · grade · crossfall · sidewalks · curb & gutter · backfill" },
    AssetCategory { name: "Asphalt",          section: "3-4",  icon: "▦", summary: "Cracking · rutting · potholes · ponding · raveling · contamination · poor tie-ins · construction methods · linear grade · crack sealing" },
    AssetCategory { name: "Asphalt Repair",   section: "3-5",  icon: "▤", summary: "General repair requirements · road repair · trail/alley repair (rectangular cuts ≥ 1.2 m wide)" },
    AssetCategory { name: "Street Light",     section: "3-6",  icon: "💡", summary: "Pole base · luminaire poles · luminaries · powdercoat damage thresholds (> 700 mm² toonie)" },
    AssetCategory { name: "EPCOR Drainage",   section: "3-7",  icon: "💧", summary: "Manhole frame elevation (≤ 6 mm from road) · unacceptable practices for drainage infrastructure" },
    AssetCategory { name: "Landscaping",      section: "3-8",  icon: "🌿", summary: "Formal FAC inspection procedure per City Design & Construction Standards Volume 5 — Consultant marks up plans, 14-day re-inspection window" },
    AssetCategory { name: "Forestry",         section: "3-9",  icon: "🌳", summary: "Public Tree Permit required for any work within 5 m of a boulevard tree (or 10 m of natural stand)" },
    AssetCategory { name: "Bridges",          section: "3-10", icon: "🌉", summary: "Bridge structure inspection requirements (CCC/FAC)" },
    AssetCategory { name: "EPCOR Water",      section: "3-11", icon: "🚰", summary: "Water infrastructure inspection requirements (CCC/FAC)" },
    AssetCategory { name: "Power",            section: "3-12", icon: "⚡", summary: "Other utilities — power infrastructure inspection requirements (CCC/FAC)" },
];

// ─── Section: Procedures — exceptions, prerequisites, repair rules ───────
struct ProcedureCard {
    title: &'static str,
    section: &'static str,
    body: &'static str,
}

const PROCEDURES: &[ProcedureCard] = &[
    ProcedureCard {
        title: "Inspection prerequisites",
        section: "3-1",
        body: "Before any CCC or FAC inspection: site clean and unencumbered, water-flushed where drainage is in scope, deficient areas spray-painted with a cross-referenced index map. The City PM has sole discretion over weather and seasonal conditions. Non-compliance with these preconditions cancels the inspection.",
    },
    ProcedureCard {
        title: "General repair requirements",
        section: "3-2",
        body: "An umbrella rule that applies to every deficiency repair — CCC, warranty, and FAC. Required: OSCAM Permit one week prior, written notice 48 hours before work by means of an email, notice to occupants 48 hours before parking/driveway impact, debris cleanup within 24 hours of completion, and full compliance with COE Complete Streets Construction Specifications including material testing.",
    },
    ProcedureCard {
        title: "CCC Appeal Process",
        section: "2-1-4",
        body: "If the Contractor disagrees with the inspector's deficiency list, they have 14 days from receipt to present documentation to the City PM. The PM, inspector, and Contractor re-inspect the entire site within 14 days. The PM has authority to add or subtract deficiencies. Within 14 days of the appeal inspection, the PM provides a final list. Further appeal follows the dispute process in the Contract General Conditions.",
    },
    ProcedureCard {
        title: "FAC Appeal Process",
        section: "2-3-3",
        body: "Identical mechanism to the CCC appeal: 14-day window to challenge the inspector's findings, joint re-inspection within 14 days, PM authority to revise the list, and a final list within 14 days. Further appeal follows the Contract General Conditions dispute process.",
    },
    ProcedureCard {
        title: "Third Party Damage",
        section: "2-3-2-1",
        body: "During FAC inspection, the Contractor may request that a deficiency be classified as third-party damage. Description and repair-cost estimate go to the FAC Team; the City PM must approve before any repair work. ARHCA publishes annual rates for common cases; other items require the Contractor's submitted estimate for PM approval.",
    },
    ProcedureCard {
        title: "Warranty deficiencies",
        section: "2-2-1",
        body: "During the maintenance period the Contractor repairs damage or deficiencies within 30 days of written notice. Items the Contract identifies as exceptions are exempt. Major damage may extend the warranty. Emergencies (loss of service, safety hazards) must be repaired within 24 hours notice; the City may perform emergency repairs and recover costs from the Contractor.",
    },
];

// (Section 6 — Authorities — removed under the single-source policy. The site
// now references only the closeout manual PDF and the FAC drawio SVG.)

// ──────────────────────────────────────────────────────────────────────────
// RENDERERS — three independent section bodies. Each returns just the
// `<section class="lp-section">…</section>` block for its question, so it
// can be embedded in a dedicated entry-point page (process.html,
// standards.html, procedures.html). No section is rendered on the landing
// — the landing is a card portal that links *to* these.
// ──────────────────────────────────────────────────────────────────────────

/// D4 spine: 5 milestones from CCC issuance to FAC issuance. The numbered
/// vertical list IS the page hero in v2 — the diagram drops below it as
/// an auxiliary visual. In v1 the spine doesn't render at all (the
/// diagram stays the hero).
struct SpineMilestone {
    label: &'static str,
    cite_text: &'static str,
    cite_href: &'static str,
    body: &'static str,
}

const PROCESS_SPINE: &[SpineMilestone] = &[
    SpineMilestone {
        label: "Construction Completion Certificate (CCC) issued",
        cite_text: "§2.1",
        cite_href: "manual.html#sec-2-1",
        body: "City formally recognizes the improvement is operational, functional, and safe. Issuance starts the warranty clock.",
    },
    SpineMilestone {
        label: "Deficiency list repairs",
        cite_text: "§2.1.3",
        cite_href: "manual.html#sec-2-1-3",
        body: "Contractor remediates the deficiency list identified at CCC. Typical deadline: June 30 following the construction season.",
    },
    SpineMilestone {
        label: "Warranty (Maintenance) Period",
        cite_text: "§2.2",
        cite_href: "manual.html#sec-2-2",
        body: "Contractor maintains the asset and repairs damage reported by the City within 30 days (24 hours for emergencies).",
    },
    SpineMilestone {
        label: "FAC application",
        cite_text: "§2.3.1",
        cite_href: "manual.html#sec-2-3-1",
        body: "Contractor submits the FAC application within 90 days of the warranty period ending.",
    },
    SpineMilestone {
        label: "Final Acceptance Certificate (FAC) issued",
        cite_text: "§2.3.2",
        cite_href: "manual.html#sec-2-3-2",
        body: "After FAC inspection confirms zero deficiencies, the City assumes long-term maintenance responsibility.",
    },
];

pub fn render_process(fac_diagram: &RenderedDiagram, timings_html: &str) -> Markup {
    html! {
        section.lp-section id="process" {
            div.lp-section-head {
                h2 { "The process" }
                a.lp-section-link href="manual.html#part-2" { "Part 2 — Certification →" }
            }
            p.lp-section-lead {
                "Construction Completion Certificate → Warranty Period → Final Acceptance Certificate. "
                "The story is told in plain language across §2.1, §2.2, and §2.3 of the manual; below is "
                "every clock that runs during it, plus a visual aid and an entry point into each step."
            }

            // 5-milestone happy-path spine — the primary "what happens" reading.
            ol.process-spine aria-label="FAC close-out happy path" {
                @for (i, m) in PROCESS_SPINE.iter().enumerate() {
                    li.process-spine-step {
                        div.process-spine-number aria-hidden="true" {
                            (i + 1)
                        }
                        div.process-spine-body {
                            h3.process-spine-label {
                                (m.label)
                                " "
                                a.process-spine-cite href=(m.cite_href) { (m.cite_text) }
                            }
                            p.process-spine-text { (m.body) }
                        }
                    }
                }
            }

            // Timings — the dynamic "by when" content.
            div.process-timings {
                (PreEscaped(timings_html))
            }

            // Diagram embed — auxiliary, not the page hero.
            div.process-aux aria-label="FAC General Process visual aid" {
                div.process-aux-head {
                    span.process-aux-label { "Visual aid" }
                    span.process-aux-title { "FAC General Process" }
                    span.process-aux-counts {
                        (fac_diagram.steps) " steps · "
                        (fac_diagram.lanes) " roles · "
                        (fac_diagram.edges) " transitions · "
                        (fac_diagram.branch_labels) " decision labels"
                    }
                }
                div.process-aux-frame {
                    (PreEscaped(fac_diagram.svg.0.clone()))
                }
                p.process-aux-caption {
                    "Every element of this diagram is clickable: steps open the step's guide, "
                    "edges follow to the destination step, the swimlane bars open the role overview, "
                    "and Yes / No branch labels lead to the corresponding outcome. "
                    em { "The Manual governs in any conflict." }
                }
            }
        }
    }
}

pub fn render_standards(thresholds_html: &str) -> Markup {
    html! {
        section.lp-section id="standards" {
            div.lp-section-head {
                h2 { "Inspection standards by asset" }
                a.lp-section-link href="manual.html#part-3" { "Part 3 →" }
            }
            p.lp-section-lead {
                "Part 3 is an asset-by-asset deficiency catalogue. Pick the asset relevant to your project, "
                "or scan the threshold rail below for the numeric limits that trigger Repair vs Replace decisions."
            }
            div.assets-grid {
                @for a in ASSETS {
                    a.asset-card href=(format!("manual.html#sec-{}", a.section)) {
                        div.asset-card-head {
                            span.asset-icon { (a.icon) }
                            span.asset-name { (a.name) }
                            span.asset-section { "§" (a.section.replace('-', ".")) }
                        }
                        div.asset-card-summary { (a.summary) }
                    }
                }
            }
            p.lp-section-aside {
                "See also: "
                a.lp-section-link href="deficiencies.html" { "Deficiency photo library →" }
                " — 47 field examples filterable by material and severity."
            }
            div.standards-thresholds {
                (PreEscaped(thresholds_html))
            }
        }
    }
}

pub fn render_procedures(permits_html: &str) -> Markup {
    html! {
        section.lp-section id="procedures" {
            div.lp-section-head {
                h2 { "Procedures the diagram does not show" }
                a.lp-section-link href="manual.html#part-2" { "Part 2 + §3.1, §3.2 →" }
            }
            p.lp-section-lead {
                "Cross-cutting protocols that apply across multiple stages of the close-out flow: "
                "what must be true before any inspection, the umbrella rule for every repair, "
                "the two appeal processes, third-party damage, and warranty maintenance. "
                "None of these appear as discrete steps in the swimlane diagram."
            }
            div.procedures-grid {
                @for p in PROCEDURES {
                    div.procedure-card {
                        div.procedure-card-head {
                            h3 { (p.title) }
                            a.procedure-section href=(format!("manual.html#sec-{}", p.section)) {
                                "§" (p.section.replace('-', ".")) " →"
                            }
                        }
                        p.procedure-body { (p.body) }
                    }
                }
            }
            div.procedures-permits {
                (PreEscaped(permits_html))
            }
        }
    }
}
