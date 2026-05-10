//! Element-Detail card: populated when the user clicks a step or edge.

use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

use site_dto::{EdgeMeta, ManualRefDTO, StepMeta};

use crate::data::DataLayer;
use crate::dom::{
    add_class, doc, element_to_html, make_element, query_all, query_html, query_one_html,
    remove_class, set_class, set_text, show, show_in,
};

pub fn detail_panel() -> Option<HtmlElement> {
    query_one_html("#island-element-detail")
}

pub fn show_step_detail(meta: &StepMeta, data: &DataLayer) {
    let Some(panel) = detail_panel() else { return };
    let _ = panel.set_attribute("data-element-kind", "step");
    let _ = panel.set_attribute("data-element-id", &meta.id);

    set_text(&panel, ".detail-kind", &meta.kind.to_uppercase());
    if let Some(kind_el) = query_html(&panel, ".detail-kind") {
        let cl = kind_el.class_list();
        for c in &[
            "kind-action",
            "kind-decision",
            "kind-terminator",
            "kind-edge",
        ] {
            let _ = cl.remove_1(c);
        }
        let _ = cl.add_1(&format!("kind-{}", meta.kind));
    }
    set_text(&panel, ".detail-lane", &meta.lane_title);
    set_text(&panel, ".detail-diagram", &meta.diagram_title);
    set_text(&panel, ".detail-label", &meta.label);

    set_governing(&panel, &meta.governing_source, &meta.governing_note);
    render_ref_list(
        &panel,
        ".detail-ref-list",
        ".detail-refs-empty",
        &meta.manual_refs,
    );
    render_ref_list_simple(&panel, ".detail-process-ref-list", &data.process_refs);
    render_participants(&panel, &meta.participants);

    show_in(&panel, ".detail-edge-info", false);

    set_source_cell(&panel, &meta.source_cell);
    open_panel(&panel);
}

pub fn show_edge_detail(em: &EdgeMeta, _data: &DataLayer) {
    let Some(panel) = detail_panel() else { return };
    let _ = panel.set_attribute("data-element-kind", "edge");
    let _ = panel.set_attribute("data-element-id", &format!("{}->{}", em.source, em.target));

    set_text(&panel, ".detail-kind", "EDGE");
    if let Some(kind_el) = query_html(&panel, ".detail-kind") {
        let cl = kind_el.class_list();
        for c in &[
            "kind-action",
            "kind-decision",
            "kind-terminator",
            "kind-edge",
        ] {
            let _ = cl.remove_1(c);
        }
        let _ = cl.add_1("kind-edge");
    }
    set_text(&panel, ".detail-lane", "");
    set_text(&panel, ".detail-diagram", &em.diagram);
    let label = format!("{} → {}", em.source_label, em.target_label);
    set_text(&panel, ".detail-label", &label);

    for sel in &[
        ".detail-governing",
        ".detail-refs",
        ".detail-process-refs",
        ".detail-participants",
    ] {
        show_in(&panel, sel, false);
    }
    if let Some(sec) = query_html(&panel, ".detail-edge-info") {
        show(&sec, true);
        render_edge_fields(&sec, em);
    }

    set_source_cell(&panel, &em.source_cell);
    open_panel(&panel);
}

pub fn open_panel(panel: &HtmlElement) {
    for f in query_all(".diagram-frame") {
        add_class(&f, "hidden");
    }
    show(panel, true);
    panel.scroll_to_with_x_and_y(0.0, 0.0);
}

pub fn close_panel() {
    let Some(panel) = detail_panel() else { return };
    show(&panel, false);
    let active_tab = query_one_html(".diagram-tab.is-active")
        .and_then(|t| t.dataset().get("tab"))
        .unwrap_or_else(|| "general".to_string());
    for f in query_all(".diagram-frame") {
        let id = f.dataset().get("tab").unwrap_or_default();
        set_class(&f, "hidden", id != active_tab);
    }
    for sel in &[
        ".detail-governing",
        ".detail-refs",
        ".detail-process-refs",
        ".detail-participants",
        ".detail-edge-info",
    ] {
        show_in(&panel, sel, true);
    }
}

fn set_governing(panel: &HtmlElement, source: &str, note: &str) {
    let Some(g) = query_html(panel, ".detail-governing") else {
        return;
    };
    show(&g, true);
    let kind = source.split(':').next().unwrap_or("").to_string();
    let _ = g.set_attribute("data-source-kind", &kind);
    let label = if source.is_empty() {
        "—".to_string()
    } else {
        source.to_string()
    };
    set_text(panel, ".detail-governing-source", &label);
    set_text(panel, ".detail-governing-note", note);
}

fn render_ref_list(panel: &HtmlElement, list_sel: &str, empty_sel: &str, refs: &[ManualRefDTO]) {
    let Some(ol) = query_html(panel, list_sel) else {
        return;
    };
    ol.set_inner_html("");

    let empty_el = query_html(panel, empty_sel);

    if refs.is_empty() {
        if let Some(e) = &empty_el {
            show(e, true);
        }
        return;
    } else if let Some(e) = &empty_el {
        show(e, false);
    }

    for r in refs {
        if let Some(li) = build_ref_li(r) {
            let _ = ol.append_child(&li);
        }
    }
}

fn render_ref_list_simple(panel: &HtmlElement, list_sel: &str, refs: &[ManualRefDTO]) {
    let Some(ol) = query_html(panel, list_sel) else {
        return;
    };
    ol.set_inner_html("");
    let parent = ol.parent_element().and_then(element_to_html);
    if refs.is_empty() {
        if let Some(p) = parent {
            add_class(&p, "is-empty");
        }
        return;
    }
    if let Some(p) = parent {
        remove_class(&p, "is-empty");
    }
    for r in refs {
        if let Some(li) = build_ref_li(r) {
            let _ = ol.append_child(&li);
        }
    }
}

fn build_ref_li(r: &ManualRefDTO) -> Option<Element> {
    let li = make_element("li")?;
    if r.proposed {
        let _ = li.class_list().add_1("is-proposed");
    }

    let row = make_element("div")?;
    let _ = row.class_list().add_1("detail-ref-row");

    let sec = make_element("span")?;
    let _ = sec.class_list().add_1("detail-ref-section");
    sec.set_text_content(Some(&format!("§{}", r.section)));
    let _ = row.append_child(&sec);

    let title = make_element("span")?;
    let _ = title.class_list().add_1("detail-ref-title");
    title.set_text_content(Some(&r.title));
    let _ = row.append_child(&title);

    if r.pdf_page > 0 {
        let page = make_element("span")?;
        let _ = page.class_list().add_1("detail-ref-page");
        page.set_text_content(Some(&format!("p.{}", r.pdf_page)));
        let _ = row.append_child(&page);
    }
    if r.proposed {
        let prop = make_element("span")?;
        let _ = prop.class_list().add_1("detail-ref-proposed");
        prop.set_text_content(Some("proposed"));
        let _ = row.append_child(&prop);
    }
    let _ = li.append_child(&row);

    if !r.note.is_empty() {
        let note = make_element("p")?;
        let _ = note.class_list().add_1("detail-ref-note");
        note.set_text_content(Some(&r.note));
        let _ = li.append_child(&note);
    }

    let actions = make_element("div")?;
    let _ = actions.class_list().add_1("detail-ref-actions");

    if r.pdf_page > 0 {
        if let Some(a) = make_element("a") {
            let _ = a.class_list().add_1("detail-ref-link");
            let _ = a.set_attribute(
                "href",
                &format!("closeout_manual_2023.pdf#page={}", r.pdf_page),
            );
            let _ = a.set_attribute("target", "_blank");
            let _ = a.set_attribute("rel", "noopener");
            a.set_text_content(Some(&format!("Open PDF p.{} ↗", r.pdf_page)));
            let _ = actions.append_child(&a);
        }
    }

    if !r.anchor.is_empty() {
        if let Some(a) = make_element("a") {
            let _ = a.class_list().add_1("detail-ref-link");
            let _ = a.set_attribute("href", &format!("#{}", r.anchor));
            a.set_text_content(Some(&format!("Jump to §{} in manual", r.section)));
            let _ = actions.append_child(&a);
        }
    }

    let _ = li.append_child(&actions);
    Some(li)
}

fn render_participants(panel: &HtmlElement, participants: &[String]) {
    let Some(section) = query_html(panel, ".detail-participants") else {
        return;
    };
    let Some(ul) = query_html(panel, ".detail-participants-list") else {
        return;
    };
    ul.set_inner_html("");
    if participants.is_empty() {
        show(&section, false);
        return;
    }
    show(&section, true);
    for p in participants {
        if let Some(li) = make_element("li") {
            li.set_text_content(Some(p));
            let _ = ul.append_child(&li);
        }
    }
}

fn render_edge_fields(parent: &HtmlElement, em: &EdgeMeta) {
    if let Some(dl) = query_html(parent, ".detail-edge-fields") {
        dl.set_inner_html("");
        let pairs: Vec<(&str, String)> = vec![
            ("Source", em.source_label.clone()),
            ("Target", em.target_label.clone()),
            (
                "Condition",
                if em.condition.is_empty() {
                    "—".to_string()
                } else {
                    em.condition.to_uppercase()
                },
            ),
            (
                "Kind",
                if em.kind.is_empty() {
                    "flow".to_string()
                } else {
                    em.kind.clone()
                },
            ),
            ("Note", em.note.clone()),
            (
                "Branch label cell",
                if em.branch_label_cell.is_empty() {
                    "—".to_string()
                } else {
                    em.branch_label_cell.clone()
                },
            ),
        ];
        for (k, v) in pairs {
            if v.is_empty() {
                continue;
            }
            if let Some(dt) = make_element("dt") {
                dt.set_text_content(Some(k));
                let _ = dl.append_child(&dt);
            }
            if let Some(dd) = make_element("dd") {
                dd.set_text_content(Some(&v));
                let _ = dl.append_child(&dd);
            }
        }
    }
}

fn set_source_cell(panel: &HtmlElement, cell: &str) {
    if let Some(footer) = query_html(panel, ".detail-source") {
        if cell.is_empty() {
            add_class(&footer, "is-empty");
        } else {
            remove_class(&footer, "is-empty");
        }
    }
    set_text(panel, ".detail-source-cell", cell);
}

// ---- Cross-coordination helpers (used by events::* modules) ----

pub fn set_active_section(sec: &str, data: &DataLayer) {
    for s in query_all(".manual-section") {
        let is_target = s.id() == sec;
        set_class(&s, "is-active", is_target);
    }
    for link in query_all(".toc-link") {
        let anchor = link.dataset().get("anchor").unwrap_or_default();
        set_class(&link, "is-active", anchor == sec);
    }
    let target_steps = data.section_to_steps.get(sec).cloned().unwrap_or_default();
    for g in query_all("g.step") {
        let id = g.dataset().get("step-id").unwrap_or_default();
        set_class(&g, "is-active", target_steps.iter().any(|s| s == &id));
    }
}

pub fn set_active_diagram_tab(target: &str) {
    for t in query_all(".diagram-tab") {
        let id = t.dataset().get("tab").unwrap_or_default();
        set_class(&t, "is-active", id == target);
    }
    for f in query_all(".diagram-frame") {
        let id = f.dataset().get("tab").unwrap_or_default();
        set_class(&f, "hidden", id != target);
    }
}

pub fn flash_step(g: &HtmlElement) {
    add_class(g, "is-active");
    let g_clone = g.clone();
    let cb = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(move || {
        // Brief visible kick; set_active_section handles long-term state.
        let _ = &g_clone;
    });
    if let Some(win) = web_sys::window() {
        let _ = win.set_timeout_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            900,
        );
    }
    cb.forget();
    let _ = doc(); // keep `doc` import used in case we expand
}
