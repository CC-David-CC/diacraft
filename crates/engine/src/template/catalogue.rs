//! Original drawing templates. Each table contains the observed page and stencil settings
//! for each category. Both variants must have their stencils before a template is listed.

use crate::stencil::Units;
use diacraft_units::Unit;
use std::sync::LazyLock;

mod business;
mod engineering;
mod flowchart;
mod general;
mod maps_floor_plans;
mod network;
mod schedule;
mod software_database;

#[derive(Clone, Copy, Debug)]
pub struct TemplateSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub category: &'static str,
    pub description: &'static str,
    pub first: Start,
    pub second: Option<Start>,
    pub seed: Option<Seed>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seed {
    Swimlanes { lanes: usize, phases: usize },
    OrgChart,
}

/// The master an organization chart's template drops on its page: the Executive.
pub const ORG_CHART_SEED: &str = "orgchart.executive";

impl Seed {
    /// The built-in masters the seed drops: their stencils' files are what a template waits for in the browser besides its own stencils. The lanes of a cross-functional
    /// flowchart are made by a rule and drop no master.
    pub fn masters(self) -> &'static [&'static str] {
        match self {
            Seed::Swimlanes { .. } => &[],
            Seed::OrgChart => &[ORG_CHART_SEED],
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Start {
    pub units: Units,
    /// Empty for a template without a reference file. Never used as a path.
    pub import_key: &'static str,
    pub stencils: &'static [&'static str],
    pub page: PageSpec,
    pub following: &'static [PageSpec],
    pub grid: bool,
    pub dynamic_grid: bool,
}

/// The words people search for that a template's name, category and description do not hold, by template ID: File > New and `template.list {query}` match them
/// beside those fields. Each ID names a template of the catalogue.
pub(super) const KEYWORDS: &[(&str, &str)] =
    &[("gantt_chart", "project schedule"), ("basic_network", "lan topology"), ("organization_chart", "hierarchy reporting")];

impl TemplateSpec {
    /// This template's search keywords, or none.
    pub(super) fn keywords(&self) -> &'static str {
        KEYWORDS.iter().find(|(id, _)| *id == self.id).map_or("", |(_, words)| *words)
    }

    pub fn variants(&self) -> impl Iterator<Item = &Start> {
        std::iter::once(&self.first).chain(self.second.as_ref())
    }

    /// A request for the other units on a single-variant template still opens that template.
    pub fn start(&self, units: Units) -> &Start {
        self.second.as_ref().filter(|v| v.units == units).unwrap_or(&self.first)
    }

    pub fn default_start(&self) -> &Start {
        self.start(system_units())
    }
}

impl Start {
    pub fn pages(&self) -> impl Iterator<Item = &PageSpec> {
        std::iter::once(&self.page).chain(self.following)
    }
}

/// A page length in its observed display unit, or a unitless numeric cell.
#[derive(Clone, Copy, Debug)]
pub struct Measure(pub f64, pub Option<Unit>);

impl Measure {
    pub fn internal(self) -> f64 {
        self.1.map_or(self.0, |unit| unit.to_internal(self.0))
    }
}

const fn mm(n: f64) -> Measure {
    Measure(n, Some(Unit::Millimetre))
}
const fn inch(n: f64) -> Measure {
    Measure(n, Some(Unit::Inch))
}
const fn foot(n: f64) -> Measure {
    Measure(n, Some(Unit::Foot))
}
const fn metre(n: f64) -> Measure {
    Measure(n, Some(Unit::Metre))
}
const fn cm(n: f64) -> Measure {
    Measure(n, Some(Unit::Centimetre))
}
const fn pt(n: f64) -> Measure {
    Measure(n, Some(Unit::Point))
}
const fn scalar(n: f64) -> Measure {
    Measure(n, None)
}

#[derive(Clone, Copy, Debug)]
pub struct LayerSpec {
    pub name: &'static str,
    pub visible: bool,
    pub print: bool,
    pub snap: bool,
    pub glue: bool,
    pub colour: Option<(u8, u8, u8)>,
}

const fn layer(name: &'static str) -> LayerSpec {
    LayerSpec { name, visible: true, print: true, snap: true, glue: true, colour: None }
}

#[derive(Clone, Copy, Debug)]
pub struct PageSpec {
    pub name: &'static str,
    pub size: &'static str,
    /// Drawing width and height; scale converts them to paper dimensions.
    pub extent: (Measure, Measure),
    /// Paper length and corresponding drawing length.
    pub scale: (Measure, Measure),
    pub size_type: u8,
    pub scale_type: u8,
    pub resize_type: u8,
    pub print_orientation: u8,
    pub margin: Measure,
    pub route: u8,
    pub avenue: (Measure, Measure),
    pub overrides: &'static [(&'static str, Measure)],
    pub layers: &'static [LayerSpec],
    /// Theme id, colour variation, style variation.
    pub theme: Option<(&'static str, u8, u8)>,
}

impl PageSpec {
    /// A scale cell as a start in `units` writes it (owner ruling 2026-11-30): on a US page a length in inches is in fractional inches
    /// (`IN_F`), as the reference's US templates hold their scale, so the page measures in Inches; a length in feet, and every metric page, are as
    /// the template gives them.
    pub fn scale_cell(&self, cell: Measure, units: Units) -> Measure {
        match cell.1 {
            Some(Unit::Inch) if units == Units::Us => Measure(cell.0, Some(Unit::InchFine)),
            _ => cell,
        }
    }

    pub fn paper_inches(&self) -> (f64, f64) {
        let ratio = self.scale.0.internal() / self.scale.1.internal();
        (self.extent.0.internal() * ratio, self.extent.1.internal() * ratio)
    }
}

const US_PAGE: PageSpec = PageSpec {
    name: "Page-1",
    size: "letter",
    extent: (inch(11.0), inch(8.5)),
    scale: (inch(1.0), inch(1.0)),
    size_type: 0,
    scale_type: 0,
    resize_type: 1,
    print_orientation: 2,
    margin: inch(0.25),
    route: 0,
    avenue: (inch(0.375), inch(0.375)),
    overrides: &[],
    layers: &[],
    theme: None,
};
const METRIC_PAGE: PageSpec =
    PageSpec { size: "a4", extent: (mm(297.0), mm(210.0)), scale: (mm(1.0), mm(1.0)), margin: mm(6.35), avenue: (mm(7.5), mm(7.5)), ..US_PAGE };

const fn us(import_key: &'static str, stencils: &'static [&'static str], page: PageSpec) -> Start {
    Start { units: Units::Us, import_key, stencils, page, following: &[], grid: false, dynamic_grid: true }
}

const fn metric(import_key: &'static str, stencils: &'static [&'static str], page: PageSpec) -> Start {
    Start { units: Units::Metric, ..us(import_key, stencils, page) }
}

/// The built-in stencils a blank drawing opens, in the Shapes window's order: Basic Shapes, by the owner's ruling of 2026-12-03, where the reference application opens none.
/// It is the drawing's own list, as a template's is: it makes `basic` the default of nothing else.
const BLANK_STENCILS: &[&str] = &["basic"];

pub const BLANK: TemplateSpec = TemplateSpec {
    id: "blank_drawing",
    name: "Blank Drawing",
    category: "General",
    description: "Start with an empty portrait page.",
    first: metric(
        "",
        BLANK_STENCILS,
        PageSpec { extent: (mm(210.0), mm(297.0)), print_orientation: 1, overrides: &[("PageShapeSplit", scalar(1.0))], ..METRIC_PAGE },
    ),
    second: Some(us(
        "",
        BLANK_STENCILS,
        PageSpec { extent: (inch(8.5), inch(11.0)), print_orientation: 1, overrides: &[("PageShapeSplit", scalar(1.0))], ..US_PAGE },
    )),
    seed: None,
};

// C4 is DiaCraft's own, retaining its original US Letter setup, grid and stencils.
const C4: TemplateSpec = TemplateSpec {
    id: "c4_diagram",
    name: "C4 Model Diagram",
    category: "Software and Database",
    description: "A blank landscape page for software architecture diagrams, based on the C4 model: people, software systems, containers and components with their technology and description, boundaries, deployment nodes, relationships, a diagram title and a key. One template serves the context, container, component and deployment diagrams, and the C4 model's notation leaves the shapes and colours to the author, so these are DiaCraft's own.",
    first: Start { grid: true, ..us("", &["c4", "basic"], PageSpec { resize_type: 2, size_type: 2, margin: inch(0.0), ..US_PAGE }) },
    second: None,
    seed: None,
};

/// Featured is a sequence of links to catalogue entries, including Blank Drawing exactly once.
pub const FEATURED: &[&str] = &[
    "basic_diagram",
    "blank_drawing",
    "basic_flowchart",
    "organization_chart",
    "detailed_network",
    "timeline",
    "cross_functional_flowchart",
    "work_flow_diagram",
    "office_layout",
    "basic_network",
    "uml_class",
    "crows_foot",
    "workflow_stages",
    "home_plan",
    "brainstorming_diagram",
    "floor_plan",
    "basic_electrical",
    "block_diagram",
    "data_flow_diagram",
    "gantt_chart",
    "bpmn_diagram",
    "audit_diagram",
    "wireframe_diagram",
    "rack_diagram",
    "calendar",
];

pub fn registered() -> &'static [TemplateSpec] {
    static ALL: LazyLock<Vec<TemplateSpec>> = LazyLock::new(|| {
        [
            business::TEMPLATES,
            engineering::TEMPLATES,
            flowchart::TEMPLATES,
            general::TEMPLATES,
            &[BLANK],
            maps_floor_plans::TEMPLATES,
            network::TEMPLATES,
            schedule::TEMPLATES,
            software_database::TEMPLATES,
            &[C4],
        ]
        .concat()
    });
    &ALL
}

pub fn templates() -> &'static [TemplateSpec] {
    static LISTED: LazyLock<Vec<TemplateSpec>> = LazyLock::new(|| {
        registered().iter().filter(|t| t.variants().all(|v| v.stencils.iter().all(|id| crate::stencil::listed_id(id).is_some()))).copied().collect()
    });
    &LISTED
}

pub fn find(key: &str) -> Option<&'static TemplateSpec> {
    if key.len() > 64 {
        return None;
    }
    let simple = |text: &str| text.trim().to_ascii_lowercase().replace([' ', '-'], "_");
    let wanted = simple(key);
    templates().iter().find(|t| t.id == wanted || simple(t.name) == wanted)
}

pub fn is_path(key: &str) -> bool {
    key.contains(['/', '\\', '.'])
}

/// Looks up an extended-properties template filename without accessing a filesystem.
pub fn from_import_name(key: &str) -> Option<(&'static TemplateSpec, Units)> {
    if key.is_empty() || key.len() > 128 {
        return None;
    }
    let stem = match key.rsplit_once('.') {
        None => key,
        Some((stem, suffix)) if ["vst", "vstx", "vstm"].iter().any(|s| suffix.eq_ignore_ascii_case(s)) => stem,
        _ => return None,
    };
    registered().iter().find_map(|t| t.variants().find(|v| !v.import_key.is_empty() && v.import_key.eq_ignore_ascii_case(stem)).map(|v| (t, v.units)))
}

/// The optional extended property held by the format reader. Only direct text in a
/// Template element of the app properties can identify an origin. No path is resolved.
pub fn origin(doc: &diacraft_doc::Document) -> Option<(&'static TemplateSpec, Units)> {
    use diacraft_doc::RawNode;
    let held = doc.vsdx.as_deref()?;
    let (_, properties) = held.props_rest.iter().take(256).find(|(key, _)| key.as_ref() == "Properties")?;
    properties.kept.iter().take(256).find_map(|placed| {
        let RawNode::Element(el) = &placed.node else { return None };
        if el.name.len() > 128 || el.name.rsplit(':').next() != Some("Template") {
            return None;
        }
        // Standard default declarations are regenerated by the writer. A prefixed property
        // or an element with a different default namespace keeps its declaration in the model.
        const APP: &str = "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties";
        let prefix = el.name.split_once(':').map(|(prefix, _)| prefix);
        let declaration = prefix.map_or_else(|| "xmlns".to_owned(), |p| format!("xmlns:{p}"));
        let ns = el.attrs.get(&declaration).or_else(|| properties.raw.get(&declaration));
        if !matches!((prefix, ns), (None, None) | (_, Some(APP))) {
            return None;
        }
        let [RawNode::Text(name)] = el.children.as_slice() else { return None };
        from_import_name(name)
    })
}

/// The measurement locale has priority over the language on Unix. A locale without a
/// US-system region uses metric units, including the C locale and unavailable locales.
pub fn system_units() -> Units {
    let locale = ["LC_ALL", "LC_MEASUREMENT"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()))
        .or_else(|| diacraft_prefs::LocaleSource::System.read());
    measurement_units(locale.as_deref().unwrap_or_default())
}

pub(super) fn measurement_units(locale: &str) -> Units {
    let Some(tag) = diacraft_prefs::tag_of_locale(locale) else { return Units::Metric };
    let region = tag.split('-').skip(1).take_while(|s| s.len() > 1).find(|s| s.len() == 2);
    match region {
        Some("US" | "LR" | "MM") => Units::Us,
        _ => Units::Metric,
    }
}
