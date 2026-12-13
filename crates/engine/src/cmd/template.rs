//! File > New and command clients share the same inventory and default units.
use super::{CommandSpec, always, optional_text};
use crate::draw::paper::{Orientation, size_preset};
use crate::error::Result;
use crate::template::{self, PageSpec, Start, TemplateSpec};
use crate::{Session, stencil, theme};
use serde_json::{Value, json};

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(query "template.list", "Templates", ["File", "New"], None,
        "query: text, optional, at most 128 characters. Each word must start a word of the template's name, category, ID, description or keywords, ignoring case and accents. Omit it or use empty text for the full catalogue.",
        always, list)]
}

fn page_json(page: &PageSpec) -> Value {
    let (width, height) = page.paper_inches();
    json!({
        "name": page.name, "size": page.size, "size_name": size_preset(page.size).map(|s| s.name),
        "orientation": Orientation::of(width,height).name(), "width": width, "height": height,
        "drawing_width": page.extent.0.internal(), "drawing_height": page.extent.1.internal(),
    })
}

fn start_json(start: &Start) -> Value {
    let theme = start
        .page
        .theme
        .and_then(|(id, colour, style)| theme::find(id).map(|th| json!({ "id": th.id, "name": th.name, "variant": colour, "style_variant": style })));
    // A bundled stencil is named by its row.
    let stencils: Vec<Value> = start
        .stencils
        .iter()
        .filter_map(|id| match stencil::builtin_stencil(id) {
            Some(s) => Some(json!({"id":s.id,"name":s.name})),
            None => stencil::bundled_rows::find(id).map(|row| json!({"id":row.id,"name":row.title})),
        })
        .collect();
    json!({ "units":start.units.word(), "page":page_json(&start.page), "pages":start.pages().map(page_json).collect::<Vec<_>>(), "theme":theme, "stencils":stencils })
}

fn template_json(t: &TemplateSpec, units: stencil::Units) -> Value {
    let mut entry = start_json(t.start(units));
    entry["id"] = json!(t.id);
    entry["name"] = json!(t.name);
    entry["category"] = json!(t.category);
    entry["description"] = json!(t.description);
    entry["variants"] = json!(t.variants().map(|v| v.units.word()).collect::<Vec<_>>());
    entry["starts"] = json!(t.variants().map(start_json).collect::<Vec<_>>());
    // The kinds of the template that File > New lists, the first its own drawing (`file.new {variant}`): only where there are some.
    let choices = template::variants_of(t.id);
    if !choices.is_empty() {
        entry["variant_choices"] = json!(choices.iter().map(|v| json!({"id": v.id, "name": v.name})).collect::<Vec<_>>());
    }
    entry
}

fn list(_: &mut Session, params: &Value) -> Result<Value> {
    const ID: &str = "template.list";
    let query = optional_text(params, "query", ID)?.unwrap_or_default();
    let templates = template::search(query)
        .ok_or_else(|| crate::error::bad(ID, format!("`query` must hold at most {} characters", template::MAX_SEARCH_CHARS)))?;
    let units = template::system_units();
    let mut categories = Vec::new();
    for t in &templates {
        if !categories.contains(&t.category) {
            categories.push(t.category);
        }
    }
    let featured: Vec<_> = template::FEATURED.iter().filter(|id| templates.iter().any(|t| t.id == **id)).collect();
    Ok(json!({ "templates": templates.iter().map(|t| template_json(t,units)).collect::<Vec<_>>(), "categories":categories, "featured":featured }))
}
