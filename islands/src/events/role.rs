//! Role-pill audience filter that fades out diagram steps not in the role's
//! `keeps` list.

use std::rc::Rc;
use wasm_bindgen::prelude::*;

use crate::data::DataLayer;
use crate::dom::{add_class, doc, query_all, remove_class, set_class};

pub fn wire(data: Rc<DataLayer>) {
    for pill in query_all(".role-pill") {
        let role = pill.dataset().get("role").unwrap_or_default();
        if role.is_empty() {
            continue;
        }
        let role_clone = role.clone();
        let data = data.clone();
        let cb = Closure::<dyn FnMut(_)>::new(move |_ev: web_sys::Event| {
            apply_role_filter(&role_clone, &data);
        });
        let _ = pill.add_event_listener_with_callback("click", cb.as_ref().unchecked_ref());
        cb.forget();
    }
}

fn apply_role_filter(role: &str, data: &DataLayer) {
    for pill in query_all(".role-pill") {
        let pill_role = pill.dataset().get("role").unwrap_or_default();
        set_class(&pill, "is-active", pill_role == role);
    }
    if let Some(body) = doc().body() {
        for r in &["all", "pm", "fac_team", "contractor"] {
            remove_class(&body, &format!("filter-{r}"));
        }
        if role != "all" {
            add_class(&body, &format!("filter-{role}"));
        }
    }
    let keeps = data.audience_keeps.get(role).cloned().unwrap_or_default();
    let want_all = role == "all" || keeps.is_empty();
    for g in query_all("g.step") {
        let id = g.dataset().get("step-id").unwrap_or_default();
        let stays = want_all || keeps.iter().any(|k| k == &id);
        set_class(&g, "is-faded", !stays);
    }
}
