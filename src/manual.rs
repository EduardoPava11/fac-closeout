use pulldown_cmark::{html, Event, HeadingLevel, Options, Parser, Tag, TagEnd};
use std::collections::BTreeMap;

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

/// Step lookup used by the cited-by chip injection.
/// Map: step_id -> (short_label, diagram_id)
pub type StepLabelMap = BTreeMap<String, (String, String)>;

pub fn render(
    md_path: &str,
    section_to_steps: &BTreeMap<String, Vec<String>>,
    step_labels: &StepLabelMap,
) -> anyhow::Result<Manual> {
    let raw = std::fs::read_to_string(md_path)?;
    let body = strip_front_matter(&raw);
    let body = sanitize_chars(body);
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
    let with_chips = inject_cited_by(&wrapped, section_to_steps, step_labels);

    Ok(Manual {
        html: with_chips,
        toc,
    })
}

/// After each `<hN id="sec-...">...</hN>` heading, insert a `<div class="cited-by-row">`
/// listing clickable chips for the diagram steps that cite this section.
fn inject_cited_by(
    html_in: &str,
    section_to_steps: &BTreeMap<String, Vec<String>>,
    step_labels: &StepLabelMap,
) -> String {
    let mut out = String::with_capacity(html_in.len() + 2048);
    let mut rest = html_in;
    while !rest.is_empty() {
        // Find the next opening <hN tag.
        let Some(idx) = rest.find("<h") else {
            out.push_str(rest);
            break;
        };
        out.push_str(&rest[..idx]);
        let after_lt = &rest[idx..];
        let bytes = after_lt.as_bytes();
        if bytes.len() < 4 || !bytes[2].is_ascii_digit() {
            // Not <hN; emit '<' and continue.
            out.push('<');
            rest = &after_lt[1..];
            continue;
        }
        let level_digit = bytes[2];
        let Some(open_end) = after_lt.find('>') else {
            out.push_str(after_lt);
            break;
        };
        let open_tag = &after_lt[..=open_end];
        // Find the matching close tag.
        let close_pat = format!("</h{}>", (level_digit as char));
        let Some(close_off) = after_lt[open_end + 1..].find(&close_pat) else {
            // Malformed; emit as-is and advance past open tag.
            out.push_str(open_tag);
            rest = &after_lt[open_end + 1..];
            continue;
        };
        let inner_end = open_end + 1 + close_off;
        let close_end = inner_end + close_pat.len();
        let block = &after_lt[..close_end];
        out.push_str(block);
        rest = &after_lt[close_end..];

        // If the heading id is sec-... and is in the reverse index, emit a chip row.
        if let Some(id) = extract_id_attr(open_tag) {
            if id.starts_with("sec-") {
                if let Some(step_ids) = section_to_steps.get(&id) {
                    if !step_ids.is_empty() {
                        out.push_str(&render_cited_by_row(&id, step_ids, step_labels));
                    }
                }
            }
        }
    }
    out
}

fn render_cited_by_row(
    section_anchor: &str,
    step_ids: &[String],
    step_labels: &StepLabelMap,
) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        r#"<div class="cited-by-row" data-section="{}"><span class="cited-by-label">Cited by:</span>"#,
        section_anchor
    ));
    for id in step_ids {
        let (label, diagram) = match step_labels.get(id) {
            Some((l, d)) => (l.as_str(), d.as_str()),
            None => (id.as_str(), ""),
        };
        s.push_str(&format!(
            r#"<button class="cited-by-chip" type="button" data-step-id="{id}" data-diagram="{d}" title="{full}">{short}</button>"#,
            id = html_escape(id),
            d = html_escape(diagram),
            full = html_escape(label),
            short = html_escape(&shorten_label(label, 32)),
        ));
    }
    s.push_str("</div>");
    s
}

fn shorten_label(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max - 1).collect();
    out.push('\u{2026}'); // ellipsis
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
