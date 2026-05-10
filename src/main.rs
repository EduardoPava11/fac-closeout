mod assets;
mod chrome;
mod config;
mod deficiencies;
mod deficiency_page;
mod diagram_layout;
mod diagram_render;
mod landing_sections;
mod manual;
mod manual_index;
mod model;
mod page;
mod quick_reference;
mod role_page;
mod section_page;
mod step_page;

use anyhow::{Context, Result};
use std::fs;

use crate::config::{path_str, BuildConfig};

const FAC_GENERAL_DIAGRAM_ID: &str = "fac_general";

fn main() -> Result<()> {
    let cfg = BuildConfig::from_env_or_default();

    // ── Load the structural index of the PDF manual ─────────────────────
    // Validates internal consistency (parent refs, page ranges, unique slugs)
    // and is consumed during Section D (redesign) for per-section deeplinks.
    let manual_index = manual_index::ManualIndex::load(&cfg.manual_index)
        .with_context(|| format!("loading {}", cfg.manual_index.display()))?;

    // ── Load + validate the deficiency photo catalogue ──────────────────
    // Every manual_section_ref must resolve into manual_index; missing
    // refs are a build-fail (the field is editorial but the cross-link
    // must be sound).
    let deficiencies = deficiencies::Deficiencies::load(&cfg.deficiencies_toml)
        .with_context(|| format!("loading {}", cfg.deficiencies_toml.display()))?;
    deficiencies
        .validate(&manual_index)
        .with_context(|| "validating deficiencies.toml against manual_index")?;

    // ── Load the single model TOML and the manual markdown ──────────────
    let model_paths: Vec<&str> = cfg.model_files.iter().map(|p| path_str(p)).collect();
    let model = model::Model::load_many(&model_paths)
        .with_context(|| format!("loading {:?}", cfg.model_files))?;

    let section_to_steps = model.section_to_steps();
    let step_meta = model.build_step_meta();
    let step_labels: manual::StepLabelMap = step_meta
        .iter()
        .map(|(id, m)| (id.clone(), (m.label.clone(), m.diagram.clone())))
        .collect();

    let manual = manual::render(path_str(&cfg.manual_md), &section_to_steps, &step_labels)
        .with_context(|| format!("rendering {}", cfg.manual_md.display()))?;

    let quick_ref = quick_reference::load_and_render(&cfg.quick_ref_toml)
        .with_context(|| format!("loading {}", cfg.quick_ref_toml.display()))?;

    // ── Parse drawio's embedded mxfile XML for layout positions ─────────
    let diagram_data =
        diagram_layout::parse(path_str(&cfg.drawio_svg), &model, FAC_GENERAL_DIAGRAM_ID)
            .with_context(|| format!("parsing mxfile from {}", cfg.drawio_svg.display()))?;

    // ── Re-render the diagram from scratch in our own visual brand ──────
    let diagram = diagram_render::render(&diagram_data, &model);

    fs::create_dir_all(&cfg.dist_dir)?;
    assets::mirror_all(&[(path_str(&cfg.pdf_src), path_str(&cfg.pdf_dst))])?;
    let image_count = assets::mirror_dir(path_str(&cfg.images_src), path_str(&cfg.images_dst))?;
    let dist = path_str(&cfg.dist_dir);

    // ── 1) Landing page — card portal of five entry points ─────────────
    let landing = page::render_landing(&cfg.theme);
    let mut landing_out = String::with_capacity(landing.0.len() + 3);
    landing_out.push('\u{FEFF}');
    landing_out.push_str(&landing.0);
    fs::write(format!("{dist}/index.html"), &landing_out)?;

    // ── 1b) Per-section dedicated entry-point pages ────────────────────
    let section_pages = [
        section_page::SectionPage {
            slug: "vocabulary",
            page_title: "Vocabulary — FAC Close-Out",
            heading: "Vocabulary",
            lead: "What the words in this manual mean. Every section that follows uses these terms with confidence — start here if any of them are unfamiliar.",
            body: landing_sections::render_vocabulary(),
        },
        section_page::SectionPage {
            slug: "roles",
            page_title: "Roles & Responsibilities — FAC Close-Out",
            heading: "Roles & responsibilities",
            lead: "Five stakeholders in every infrastructure improvement, plus the Contract's safety hierarchy. Each role card cites §1.2 Table 1 of the manual.",
            body: landing_sections::render_roles(),
        },
        section_page::SectionPage {
            slug: "process",
            page_title: "Process — FAC Close-Out",
            heading: "The process",
            lead: "Construction Completion Certificate → Warranty Period → Final Acceptance Certificate. Every clock that runs during it, plus a clickable swimlane diagram with deep links into each step.",
            body: landing_sections::render_process(&diagram, &quick_ref.timings_html, &cfg.theme),
        },
        section_page::SectionPage {
            slug: "standards",
            page_title: "Inspection Standards — FAC Close-Out",
            heading: "Inspection standards by asset",
            lead: "Part 3 of the manual is an asset-by-asset deficiency catalogue. Pick the asset relevant to your project, or scan the threshold rail for the numeric limits that trigger Repair vs Replace decisions.",
            body: landing_sections::render_standards(&quick_ref.thresholds_html),
        },
        section_page::SectionPage {
            slug: "procedures",
            page_title: "Procedures & Exceptions — FAC Close-Out",
            heading: "Procedures the diagram does not show",
            lead: "Cross-cutting protocols: inspection prerequisites, the umbrella repair rule, the two appeal processes, third-party damage, and warranty maintenance.",
            body: landing_sections::render_procedures(&quick_ref.permits_html),
        },
    ];
    let section_count = section_page::write_all(dist, &section_pages, &cfg.theme)
        .with_context(|| "rendering per-section entry-point pages")?;

    // ── 2) Per-step deep pages ──────────────────────────────────────────
    let step_count = step_page::render_all(
        dist,
        FAC_GENERAL_DIAGRAM_ID,
        &model,
        &step_meta,
        &manual,
        &cfg.theme,
    )
    .with_context(|| "rendering per-step pages")?;

    // ── 3) Per-role overview pages ──────────────────────────────────────
    let role_count =
        role_page::render_all(dist, FAC_GENERAL_DIAGRAM_ID, &model, &manual, &cfg.theme)
            .with_context(|| "rendering per-role pages")?;

    // ── 3b) /deficiencies.html — D5 filterable photo library (v2 only).
    let def_count = if cfg.theme == "v2" {
        deficiency_page::render(&cfg.dist_dir, &deficiencies, &manual_index)
            .with_context(|| "rendering deficiencies.html")?
    } else {
        0
    };

    // ── 4) /manual.html single-page full manual fallback ────────────────
    let manual_page = page::render_manual_fallback(&manual);
    let mut manual_out = String::with_capacity(manual_page.0.len() + 3);
    manual_out.push('\u{FEFF}');
    manual_out.push_str(&manual_page.0);
    fs::write(format!("{dist}/manual.html"), &manual_out)?;

    println!(
        "Wrote dist/index.html ({} bytes — card portal)",
        landing_out.len()
    );
    println!("Wrote dist/manual.html ({} bytes)", manual_out.len());
    println!("Wrote dist/{{vocabulary,roles,process,standards,procedures}}.html ({section_count} entry-point pages)");
    println!("Wrote dist/step/*.html ({step_count} step pages)");
    println!("Wrote dist/role/*.html ({role_count} role pages)");
    if def_count > 0 {
        println!("Wrote dist/deficiencies.html ({def_count} cards — v2 theme only)");
    }
    println!("  toc roots:   {}", manual.toc.len());
    println!("  manual_idx:  {} entries", manual_index.len());
    println!("  deficiencies:{} entries", deficiencies.len());
    println!("  step_meta:   {} entries", step_meta.len());
    println!("  images:      {} mirrored to dist/images/", image_count);
    println!(
        "  quick_ref:   {} timings · {} thresholds · {} permits",
        quick_ref.timing_count, quick_ref.threshold_count, quick_ref.permit_count
    );
    println!(
        "  fac_diagram: {} steps · {} lanes · {} edges · {} branch labels · {} unmapped",
        diagram_data.steps.len(),
        diagram_data.lanes.len(),
        diagram_data.edges.len(),
        diagram_data.branch_labels.len(),
        diagram_data.unmapped.len(),
    );
    if !diagram_data.unmapped.is_empty() {
        println!("    unmapped: {}", diagram_data.unmapped.join(" "));
    }
    println!();
    println!(
        "  open file://{}/dist/index.html",
        std::env::current_dir()?.display()
    );
    Ok(())
}
