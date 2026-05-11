//! Per-role overview pages — `dist/role/{role_id}.html`.
//!
//! Three pages, one per swimlane (PM / Contractor / FAC Team). Each one:
//!
//!   * a coloured banner with the role name and one-line summary,
//!   * the role's §1.2 Table 1 cell verbatim (the `long` field),
//!   * a "Also assigned to this role elsewhere in the manual" list of
//!     `RoleNote` entries — every extra responsibility cited to its
//!     governing section (§2.1.1, §2.1.4, §1.3, etc.),
//!   * the list of every step in the role's swimlane, each linking into
//!     the manual at `../manual.html#sec-X-X`,
//!   * a "Timings this role owns" rail of `RoleTiming` entries — each
//!     row carries an optional `note` to flag manual-internal conflicts
//!     (used today on the Contractor 120-day row to surface the
//!     §2.3.1 / §2.3.2 disagreement).
//!
//! Entry points into these pages:
//!   * the Roles card on `roles.html` (one tile per role),
//!   * the SVG swimlane bars on `process.html` (one click per lane),
//!   * the global nav "Roles" item.

use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::collections::BTreeMap;
use std::fs;

use crate::manual::Manual;
use crate::model::{section_anchor, Model};

const CSS: &str = crate::assets::STYLESHEET;

/// Role overview record. `long` is the §1.2 Table 1 cell verbatim (the only
/// section that defines the role). `notes` carry related responsibilities
/// the manual assigns elsewhere — each with its own citation so readers can
/// trust where each clause comes from.
struct RoleEntry {
    id: &'static str,
    title: &'static str,
    short: &'static str,
    /// Verbatim §1.2 Table 1 cell.
    long: &'static str,
    /// Additional responsibilities sourced from sections other than §1.2.
    /// Rendered as bullets under the prose, each with its citation.
    notes: &'static [RoleNote],
}

struct RoleNote {
    body: &'static str,
    /// Section anchor (e.g. "2-1-1" → manual.html#sec-2-1-1).
    section: &'static str,
}

const ROLES: &[RoleEntry] = &[
    RoleEntry {
        id: "pm",
        title: "City Project Manager (PM)",
        short: "Manages delivery of the Work as the City's representative.",
        long: "The project manager responsible to manage the delivery of the Work as a representative of the City.",
        notes: &[
            RoleNote {
                body: "Has sole discretion over Conditions Preventing Inspection (weather, seasonal considerations) and coordination of a new inspection date.",
                section: "2-1-1",
            },
            RoleNote {
                body: "During a deficiency-list appeal, has the authority to add or subtract items from the inspector's list and to issue the final list.",
                section: "2-1-4",
            },
            RoleNote {
                body: "Must approve any classification of a deficiency as Third Party Damage before repair work proceeds.",
                section: "2-3-2-1",
            },
        ],
    },
    RoleEntry {
        id: "fac_team",
        title: "FAC Team — Contract Close Out (Inspector)",
        short: "Observe, check, record, report.",
        long: "Ensures work is performed and improvements are constructed in accordance with the Standards and Engineering Drawings by conducting site visits, monitoring work, and providing guidance. The primary responsibility of the Contract Close Out Team is to observe, check, record and report. The inspector does not have the authority to direct or manage the contractors or the work they perform beyond the methods defined in this guideline and the Construction Contract. Consequently, they cannot be held responsible for any non-compliance or corrections that may be required.",
        notes: &[],
    },
    RoleEntry {
        id: "contractor",
        title: "Contractor",
        short: "Constructs the improvements per design and Standards.",
        long: "The company under contract to construct the improvements as per the design and the Design & Construction Standards.",
        notes: &[
            RoleNote {
                body: "The Prime Contractor party is responsible for all Safety requirements for the Work as defined in the Contract — personnel, traffic, and pedestrian safety during close-out inspections.",
                section: "1-3",
            },
            RoleNote {
                body: "Must repair deficiencies within the timelines set by the Contract and this manual (see Timings, below).",
                section: "2-2-1",
            },
        ],
    },
];

/// Hand-curated mapping of timings each role *owns*. Pulled from the manual's
/// timing references: which role is the actor that the deadline binds.
struct RoleTiming {
    label: &'static str,
    event: &'static str,
    section: &'static str,
    /// Optional clarification rendered as a small sub-line under the
    /// event. Used to flag manual-internal conflicts so readers see the
    /// discrepancy on the page instead of discovering it themselves.
    note: Option<&'static str>,
}
const PM_TIMINGS: &[RoleTiming] = &[
    RoleTiming {
        label: "30 days",
        event: "Schedule CCC inspection after approved request",
        section: "2-1-2",
        note: None,
    },
    RoleTiming {
        label: "30 days",
        event: "Schedule FAC inspection after approved request",
        section: "2-3-2",
        note: None,
    },
    RoleTiming {
        label: "14 days",
        event: "Re-inspect site after appeal",
        section: "2-1-4",
        note: None,
    },
    RoleTiming {
        label: "14 days",
        event: "Provide final deficiency list after appeal",
        section: "2-1-4",
        note: None,
    },
];
const CONTRACTOR_TIMINGS: &[RoleTiming] = &[
    RoleTiming {
        label: "48 hours",
        event: "Written notice before any repair (by email)",
        section: "2-1-3",
        note: None,
    },
    RoleTiming {
        label: "30 days",
        event: "Repair warranty deficiencies",
        section: "2-2-1",
        note: None,
    },
    RoleTiming {
        label: "24 hours",
        event: "Repair emergency deficiencies during warranty",
        section: "2-2-1",
        note: None,
    },
    RoleTiming {
        label: "90 days",
        event: "Apply for FAC after maintenance expiry",
        section: "2-3-1",
        note: None,
    },
    RoleTiming {
        label: "120 days",
        event: "Notice prior to warranty expiration",
        section: "2-3-2",
        note: Some(
            "Conflict in the manual: §2.3.1 also specifies a 90-day notice for the \
             same event. Follow the section the Contract Documents cite; if both \
             apply, the longer 120-day window is the safer default.",
        ),
    },
    RoleTiming {
        label: "30 days",
        event: "Start FAC repairs after report",
        section: "2-3-2",
        note: None,
    },
    RoleTiming {
        label: "14 days",
        event: "Appeal CCC deficiency list",
        section: "2-1-4",
        note: None,
    },
    RoleTiming {
        label: "14 days",
        event: "Appeal FAC deficiency list",
        section: "2-3-3",
        note: None,
    },
];
const FAC_TEAM_TIMINGS: &[RoleTiming] = &[
    RoleTiming {
        label: "30 days",
        event: "Conduct CCC inspection after approved request",
        section: "2-1-2",
        note: None,
    },
    RoleTiming {
        label: "30 days",
        event: "Conduct FAC inspection after approved request",
        section: "2-3-2",
        note: None,
    },
    RoleTiming {
        label: "14 days",
        event: "Issue FAC inspection report",
        section: "2-3-1",
        note: None,
    },
];

fn timings_for(role_id: &str) -> &'static [RoleTiming] {
    match role_id {
        "pm" => PM_TIMINGS,
        "contractor" => CONTRACTOR_TIMINGS,
        "fac_team" => FAC_TEAM_TIMINGS,
        _ => &[],
    }
}

pub fn render_all(
    out_dir: &str,
    diagram_id: &str,
    model: &Model,
    manual: &Manual,
    theme: &str,
) -> anyhow::Result<usize> {
    let dir = format!("{out_dir}/role");
    fs::create_dir_all(&dir)?;

    // Build a step-id → label map so we can list steps in each lane.
    let label_by_id: BTreeMap<&str, &str> = model
        .step
        .iter()
        .filter(|s| s.diagram == diagram_id)
        .map(|s| (s.id.as_str(), s.label.as_str()))
        .collect();

    // Each step's primary destination — the same manual-anchor lookup the
    // SVG diagram already uses (see diagram_render::render). Steps with no
    // manual_ref fall back to the top of the manual page.
    let step_sections = model.step_to_sections();
    let href_for = |sid: &str| -> String {
        step_sections
            .get(sid)
            .and_then(|sections| sections.first())
            .map(|sec| format!("../manual.html#{}", section_anchor(sec)))
            .unwrap_or_else(|| "../manual.html".to_string())
    };

    let mut count = 0usize;
    for role in ROLES {
        let steps_in_lane: Vec<(&str, &str, String)> = model
            .step
            .iter()
            .filter(|s| s.diagram == diagram_id && s.lane == role.id)
            .filter_map(|s| {
                let id = s.id.as_str();
                let label = *label_by_id.get(id)?;
                Some((id, label, href_for(id)))
            })
            .collect();

        let html_doc = render_one(role, &steps_in_lane, manual, theme);
        let path = format!("{dir}/{}.html", role.id);
        let mut output = String::with_capacity(html_doc.0.len() + 3);
        output.push('\u{FEFF}');
        output.push_str(&html_doc.0);
        fs::write(&path, &output)?;
        count += 1;
    }
    Ok(count)
}

fn render_one(
    role: &RoleEntry,
    steps_in_lane: &[(&str, &str, String)],
    _manual: &Manual,
    theme: &str,
) -> Markup {
    let title = format!("{} — Role overview", role.title);
    let role_class = format!("role-{}", role.id);
    let timings = timings_for(role.id);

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
            body.role-page.(role_class.clone()).(if theme == "v2" { "theme-v2" } else { "" }) {
                @if theme == "v2" {
                    (crate::chrome::header_v2("roles", "../"))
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

                main id="main" class="role-main" {
                    article.role-doc {
                        div.role-banner.(role_class.clone()) {
                            div.role-banner-tag { "Role" }
                            h1.role-banner-title { (role.title) }
                            p.role-banner-short { (role.short) }
                        }

                        section.role-section id="responsibilities" {
                            h2 { "Responsibilities" }
                            p.role-prose { (role.long) }
                            p.role-cite {
                                "Source: "
                                a href="../manual.html#sec-1-2" { "§1.2 Roles & Responsibilities (Table 1)" }
                            }
                            @if !role.notes.is_empty() {
                                h3.role-notes-heading { "Also assigned to this role elsewhere in the manual" }
                                ul.role-notes {
                                    @for n in role.notes {
                                        li.role-note {
                                            span.role-note-body { (n.body) }
                                            a.role-note-section href=(format!("../manual.html#sec-{}", n.section)) {
                                                "§" (n.section.replace('-', "."))
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        section.role-section id="steps" {
                            h2 { "Steps in this swimlane" }
                            p.role-section-lead {
                                "Every step in the FAC General Process diagram that belongs to this role. "
                                "Click any step to open its plain-language guide and the cited manual section."
                            }
                            @if steps_in_lane.is_empty() {
                                p.no-steps { "No steps modeled for this role yet." }
                            } @else {
                                ul.role-step-list {
                                    @for (_sid, label, href) in steps_in_lane {
                                        li.role-step-item.(role_class.clone()) {
                                            a.role-step-link href=(href) {
                                                span.role-step-label { (label) }
                                                span.role-step-arrow { "→" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        section.role-section id="timings" {
                            h2 { "Timings this role owns" }
                            p.role-section-lead {
                                "Every clock that runs against this role during the close-out process. "
                                "Each row links to its governing manual section."
                            }
                            @if timings.is_empty() {
                                p.no-steps { "No role-specific timings recorded." }
                            } @else {
                                ul.role-timings {
                                    @for t in timings {
                                        li.role-timing-row {
                                            span.role-timing-label { (t.label) }
                                            span.role-timing-event {
                                                (t.event)
                                                @if let Some(note) = t.note {
                                                    span.role-timing-note { (note) }
                                                }
                                            }
                                            a.role-timing-section href=(format!("../manual.html#sec-{}", t.section)) {
                                                "§" (t.section.replace('-', "."))
                                            }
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
