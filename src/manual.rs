//! Markdown → HTML for the manual body. Loads
//! `content/manual/closeout_manual.md`, runs four pre-processors, then
//! invokes pulldown-cmark and wraps the resulting headings in
//! `<section class="manual-section">` blocks so manual.html's sticky
//! sidebar can deep-link into each one.
//!
//! Pre-processing pipeline (top to bottom in `render`):
//!
//! 1. `strip_front_matter` — drop YAML/TOML header if present.
//! 2. `sanitize_chars`    — replace decorative Unicode with safe HTML entities.
//! 3. `strip_cited_from_diagram` — remove `**Cited from diagram:** …` lines
//!    inherited from the pre-restructure era when each manual section
//!    advertised which step-scaffold pages cited it. Step pages were
//!    deleted in the PDF-first restructure, so the lines are noise.
//! 4. `expand_callouts`   — convert `> [!verify] …` / `> [!note] …`
//!    blockquotes into `<div class="callout">` blocks pulldown-cmark
//!    cannot natively produce.
//!
//! After pulldown-cmark renders, `wrap_sections` brackets every heading
//! whose id begins with `sec-` or `part-` in a `<section>` element so the
//! sidebar TOC's `#sec-X-X` anchors land on a structural unit, not a
//! bare heading.

use pulldown_cmark::{html, Event, HeadingLevel, Options, Parser, Tag, TagEnd};

#[derive(Debug, Clone)]
pub struct TocEntry {
    pub level: u32,
    // `title` and `anchor` are reserved for the planned TOC drawer
    // (CSS already exists: `.toc-drawer`, `.toc-link`). Today the drawer is
    // built client-side from heading IDs in the rendered HTML, not from this
    // struct — but `build_toc()` already populates them so a future server
    // renderer can adopt the struct without a schema change.
    #[allow(dead_code)]
    pub title: String,
    #[allow(dead_code)]
    pub anchor: String,
    pub children: Vec<TocEntry>,
}

pub struct Manual {
    pub html: String,
    pub toc: Vec<TocEntry>,
}

pub fn render(md_path: &str) -> anyhow::Result<Manual> {
    let raw = std::fs::read_to_string(md_path)?;
    let body = strip_front_matter(&raw);
    let body = sanitize_chars(body);
    let body = strip_cited_from_diagram(&body);
    let body = expand_callouts(&body);

    let toc = build_toc(&body);

    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);

    let parser = Parser::new_ext(&body, opts);
    let mut html_out = String::new();
    html::push_html(&mut html_out, parser);

    let wrapped = wrap_sections(&html_out);

    Ok(Manual { html: wrapped, toc })
}

/// Strip every `**Cited from diagram:** …` line from the markdown body.
/// These were authored as a cross-link aid while step pages existed; with
/// the SVG now deeplinking straight into manual.html they are noise.
fn strip_cited_from_diagram(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for line in src.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if trimmed.starts_with("**Cited from diagram:**") {
            continue;
        }
        out.push_str(line);
    }
    out
}

fn strip_front_matter(src: &str) -> &str {
    if !src.starts_with("---") {
        return src;
    }
    let after_first = &src[3..];
    if let Some(end) = after_first.find("\n---") {
        let rest_start = 3 + end + 4;
        let rest = &src[rest_start..];
        rest.trim_start_matches(['\n', '\r'])
    } else {
        src
    }
}

/// Replace any decorative unicode that may have leaked into the source with
/// safe HTML entities or ASCII. This is defensive: even though the file is
/// UTF-8, some viewers misinterpret it.
fn sanitize_chars(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '\u{2013}' => out.push_str("&ndash;"),     // -
            '\u{2014}' => out.push_str("&mdash;"),     // --
            '\u{2018}' | '\u{2019}' => out.push('\''), // smart single quotes
            '\u{201C}' | '\u{201D}' => out.push('"'),  // smart double quotes
            '\u{2026}' => out.push_str("&hellip;"),    // ellipsis
            '\u{2192}' => out.push_str("&rarr;"),      // right arrow
            '\u{00A7}' => out.push_str("&sect;"),      // section sign
            '\u{2022}' => out.push('*'),               // bullet
            '\u{26A0}' => {}                           // warning sign: drop, callout handles it
            _ => out.push(c),
        }
    }
    out
}

/// Convert `> [!verify] Title.\n> Body...` blockquote callouts into raw HTML.
/// Supports a `[!note]` variant as well.
fn expand_callouts(src: &str) -> String {
    let mut out = String::with_capacity(src.len());
    let lines: Vec<&str> = src.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if let Some((kind, title)) = parse_callout_header(line) {
            let mut body_lines: Vec<String> = Vec::new();
            let mut j = i + 1;
            while j < lines.len() && lines[j].starts_with('>') {
                body_lines.push(lines[j].trim_start_matches('>').trim_start().to_string());
                j += 1;
            }
            let body_md = body_lines.join("\n");
            // Render body through pulldown-cmark to get nested formatting.
            let mut opts = Options::empty();
            opts.insert(Options::ENABLE_TABLES);
            let parser = Parser::new_ext(&body_md, opts);
            let mut body_html = String::new();
            html::push_html(&mut body_html, parser);
            let label = match kind {
                "verify" => "Verify",
                "note" => "Note",
                _ => "Note",
            };
            out.push_str(&format!(
                r#"<div class="callout callout-{cls}"><div class="callout-label">{label}</div><div class="callout-title">{title}</div><div class="callout-body">{body}</div></div>"#,
                cls = kind,
                label = label,
                title = html_escape(&title),
                body = body_html
            ));
            out.push('\n');
            i = j;
        } else {
            out.push_str(line);
            out.push('\n');
            i += 1;
        }
    }
    out
}

fn parse_callout_header(line: &str) -> Option<(&'static str, String)> {
    let trimmed = line.trim_start();
    let after = trimmed.strip_prefix(">")?.trim_start();
    if let Some(rest) = after.strip_prefix("[!verify]") {
        return Some(("verify", rest.trim().trim_end_matches('.').to_string()));
    }
    if let Some(rest) = after.strip_prefix("[!note]") {
        return Some(("note", rest.trim().trim_end_matches('.').to_string()));
    }
    None
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Wrap headings with id="sec-..." or "part-..." in <section> elements.
/// Operates on the &str directly (not bytes) to preserve multi-byte UTF-8.
fn wrap_sections(html_in: &str) -> String {
    let mut out = String::with_capacity(html_in.len() + 1024);
    let mut open = false;
    let mut rest = html_in;
    while !rest.is_empty() {
        // Look for the next <hN tag.
        if let Some(idx) = rest.find("<h") {
            // Copy chars before the tag.
            out.push_str(&rest[..idx]);
            let after_lt = &rest[idx..];
            // Verify this is actually <hN (digit follows 'h').
            let bytes = after_lt.as_bytes();
            if bytes.len() >= 4 && bytes[2].is_ascii_digit() {
                if let Some(end) = after_lt.find('>') {
                    let tag = &after_lt[..=end];
                    if let Some(id) = extract_id_attr(tag) {
                        if id.starts_with("sec-") || id.starts_with("part-") {
                            if open {
                                out.push_str("</section>\n");
                            }
                            out.push_str(&format!(
                                r#"<section class="manual-section" id="{}">"#,
                                id
                            ));
                            open = true;
                        }
                    }
                    out.push_str(tag);
                    rest = &after_lt[end + 1..];
                    continue;
                }
            }
            // Not a real <hN tag; emit the < and continue past it.
            out.push('<');
            rest = &after_lt[1..];
        } else {
            out.push_str(rest);
            break;
        }
    }
    if open {
        out.push_str("</section>\n");
    }
    out
}

fn extract_id_attr(tag: &str) -> Option<String> {
    let key = "id=\"";
    let start = tag.find(key)?;
    let after = &tag[start + key.len()..];
    let end = after.find('"')?;
    Some(after[..end].to_string())
}

/// Build a hierarchical TOC by walking heading events.
fn build_toc(md: &str) -> Vec<TocEntry> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_HEADING_ATTRIBUTES);
    let parser = Parser::new_ext(md, opts);

    let mut flat: Vec<TocEntry> = Vec::new();
    let mut current: Option<(u32, String, String)> = None;
    let mut buf_text = String::new();

    for event in parser {
        match event {
            Event::Start(Tag::Heading {
                level,
                id,
                classes: _,
                attrs: _,
            }) => {
                let lv = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                let anchor = id.map(|s| s.to_string()).unwrap_or_default();
                current = Some((lv, anchor, String::new()));
                buf_text.clear();
            }
            Event::Text(t) | Event::Code(t) if current.is_some() => {
                buf_text.push_str(&t);
            }
            Event::End(TagEnd::Heading(_)) => {
                if let Some((lv, anchor, _)) = current.take() {
                    if !anchor.is_empty()
                        && (anchor.starts_with("sec-") || anchor.starts_with("part-"))
                    {
                        flat.push(TocEntry {
                            level: lv,
                            title: buf_text.trim().to_string(),
                            anchor,
                            children: Vec::new(),
                        });
                    }
                    buf_text.clear();
                }
            }
            _ => {}
        }
    }

    nest_toc(flat)
}

/// Convert flat list of headings into a tree by level.
fn nest_toc(flat: Vec<TocEntry>) -> Vec<TocEntry> {
    let mut roots: Vec<TocEntry> = Vec::new();
    for entry in flat {
        insert_at_level(&mut roots, entry);
    }
    roots
}

fn insert_at_level(siblings: &mut Vec<TocEntry>, entry: TocEntry) {
    if let Some(last) = siblings.last_mut() {
        if entry.level > last.level {
            insert_at_level(&mut last.children, entry);
            return;
        }
    }
    siblings.push(entry);
}
