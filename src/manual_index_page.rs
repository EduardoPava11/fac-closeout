//! `dist/manual-index.html` — flat hierarchical listing of every PDF
//! section. Driven by `content/manual/manual_index.toml`, which is the
//! authoritative PDF-derived index (RECONCILIATION.md). Every row
//! deeplinks into `manual.html#<slug>` so a reader with a known section
//! number reaches it in one click.

use anyhow::{Context, Result};
use maud::{html, Markup, PreEscaped, DOCTYPE};
use std::fs;
use std::path::Path;

use crate::assets::STYLESHEET;
use crate::chrome;
use crate::manual_index::{ManualIndex, ManualIndexEntry};

pub fn render(dist_dir: &Path, index: &ManualIndex, theme: &str) -> Result<usize> {
    let body = render_doc(index, theme).into_string();
    let mut out = String::with_capacity(body.len() + 3);
    out.push('\u{FEFF}');
    out.push_str(&body);
    fs::write(dist_dir.join("manual-index.html"), &out)
        .with_context(|| format!("writing {}/manual-index.html", dist_dir.display()))?;
    Ok(index.len())
}

fn render_doc(index: &ManualIndex, theme: &str) -> Markup {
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
                title { "Manual section index — FAC Close-Out" }
                style { (PreEscaped(STYLESHEET)) }
            }
            body.theme-v2.manual-index-page {
                @if theme == "v2" { (chrome::header_v2("manual-index", "")) }
                main id="main" class="mi-main" {
                    div.mi-intro {
                        p.mi-eyebrow { "Section index" }
                        h1.mi-heading { "Manual section index" }
                        p.mi-lead {
                            (index.len())
                            " sections of the 2023 Transportation Contract Close-Out Manual, in PDF order. Type to filter by number or title, or click any row to open it in the full manual."
                        }
                    }
                    div.mi-filter role="search" {
                        input id="mi-filter-input" class="mi-filter-input"
                            type="search"
                            aria-label="Filter manual sections by number or title"
                            placeholder="Filter by section number or title (e.g. 3.3, deficiency, warranty)…"
                            autocomplete="off";
                        span id="mi-filter-count" class="mi-filter-count" { (index.len()) " sections" }
                    }
                    ol.mi-list {
                        @for root in &roots {
                            (render_entry(root, index, 1))
                        }
                    }
                }
                @if theme == "v2" { (chrome::footer_v2("")) }
                script { (PreEscaped(FILTER_SCRIPT)) }
            }
        }
    }
}

fn render_entry(entry: &ManualIndexEntry, index: &ManualIndex, depth: usize) -> Markup {
    let children: Vec<&ManualIndexEntry> = index
        .entries()
        .iter()
        .filter(|e| e.parent == entry.number)
        .collect();
    let haystack = format!("{} {}", entry.number, entry.title).to_lowercase();
    let pages = if entry.pdf_page_start == entry.pdf_page_end {
        format!("p.{}", entry.pdf_page_start)
    } else {
        format!("p.{}–{}", entry.pdf_page_start, entry.pdf_page_end)
    };
    html! {
        li.(format!("mi-item mi-depth-{depth}")) data-search=(haystack) {
            a.mi-link href=(format!("manual.html#{}", entry.slug)) {
                span.mi-number { (display_number(&entry.number)) }
                span.mi-title { (entry.title) }
                span.mi-pages { (pages) }
            }
            @if !children.is_empty() {
                ol.mi-children {
                    @for c in &children {
                        (render_entry(c, index, depth + 1))
                    }
                }
            }
        }
    }
}

/// Render a section number in a reader-friendly form. The TOML stores
/// "part-1", "sec-intro", "sec-appendix-a" etc. for entries the PDF TOC
/// references by name rather than by number; surface those as a tag,
/// not a literal "sec-..." prefix.
fn display_number(number: &str) -> String {
    if let Some(rest) = number.strip_prefix("sec-") {
        // "sec-intro" → "Intro", "sec-appendix-a" → "App. A"
        if rest == "intro" {
            return "Intro".to_string();
        }
        if let Some(letter) = rest.strip_prefix("appendix-") {
            return format!("App. {}", letter.to_uppercase());
        }
        return rest.to_uppercase();
    }
    if let Some(rest) = number.strip_prefix("part-") {
        return format!("Part {rest}");
    }
    number.to_string()
}

/// Filters list rows by substring against the `data-search` attribute.
/// Keeps parents visible when a child matches, so the hierarchy remains
/// navigable.
const FILTER_SCRIPT: &str = r#"
(function(){
  var input = document.getElementById('mi-filter-input');
  var counter = document.getElementById('mi-filter-count');
  if (!input) return;
  var items = Array.from(document.querySelectorAll('.mi-item'));
  var total = items.length;

  function setVisible(item, visible) {
    item.classList.toggle('is-hidden', !visible);
  }

  function filter() {
    var q = input.value.trim().toLowerCase();
    if (!q) {
      items.forEach(function(it){ setVisible(it, true); });
      counter.textContent = total + ' sections';
      return;
    }
    var shown = 0;
    // First pass: hide every item whose own haystack doesn't match.
    items.forEach(function(it){
      var hay = it.getAttribute('data-search') || '';
      setVisible(it, hay.indexOf(q) !== -1);
    });
    // Second pass: re-show ancestors of any match (so context survives).
    items.forEach(function(it){
      if (!it.classList.contains('is-hidden')) {
        shown++;
        var p = it.parentElement;
        while (p && p.classList) {
          if (p.classList.contains('mi-item')) {
            setVisible(p, true);
          }
          p = p.parentElement;
        }
      }
    });
    counter.textContent = shown + ' / ' + total + ' sections';
  }

  input.addEventListener('input', filter);
})();
"#;
