//! The tree of More Shapes: the folders the built-in stencils stand in, kept here and by stable ids (ours: `docs/editing-commands.md`). A stencil's
//! registration names its folder ([`StencilSpec::folder`](super::StencilSpec)), so each folder's id and name are written once. `stencil.list` answers both the category (the folder at the
//! top, as it always did) and `category_path`, the folders from the category down to the stencil's own. **A stencil may stand in more folders** (ours:
//! [`StencilSpec::also_in`](super::StencilSpec)): it is one stencil by any path, listed once in `stencil.list` (`also_paths`), searched once and opened once.
//!
//! **Only documented places.** The categories are the ones a public page and a published screenshot give, and the drawing aids' category has DiaCraft's
//! own name and stands last in the menu ("the app's extras category last"). The folders the 0.2.6 stencil batches share are written
//! here before their stencils ship. **A folder is named by a listing only when a stencil under it is**: a folder with none shows nowhere, whatever is written here. A deeper folder is a [`Folder`] with
//! a parent.
//!
//! A stencil file is filed nowhere: it has no folder.

use serde_json::{Value, json};

use super::family::FAMILIES;
use super::names;

/// The most folders a path holds: a category and three folders in it. The deepest path a public page gives is two.
pub const MAX_FOLDER_DEPTH: usize = 4;

/// A folder of the More Shapes menu: a category, or a folder inside one.
#[derive(Debug, PartialEq, Eq)]
pub struct Folder {
    /// A stable lowercase id, unique among the folders: a change of the name, or of its translation, changes nothing that keeps the id.
    pub id: &'static str,
    /// What a person reads ([`names::FOLDER_NAMES`]).
    pub name: &'static str,
    /// The folder it stands in; `None` for a category.
    pub parent: Option<&'static Folder>,
    /// Stands after the folders beside it, which are in alphabetical order.
    pub last: bool,
}

impl Folder {
    /// A category, in its alphabetical place.
    const fn top(id: &'static str) -> Folder {
        Folder { id, name: names::folder(id), parent: None, last: false }
    }

    /// The folders from the category down to this one. At most [`MAX_FOLDER_DEPTH`] of them, the nearest to the category: a test holds every folder written here to that depth.
    pub fn path(&'static self) -> Vec<&'static Folder> {
        let mut path: Vec<&'static Folder> = Vec::with_capacity(MAX_FOLDER_DEPTH);
        let mut next = Some(self);
        // A chain of parents that loops, which only a mistake in a table here makes, ends at twice the depth.
        while let Some(folder) = next.filter(|_| path.len() < MAX_FOLDER_DEPTH * 2) {
            path.push(folder);
            next = folder.parent;
        }
        path.reverse();
        path.truncate(MAX_FOLDER_DEPTH);
        path
    }

    /// The category the folder stands in: itself for a category.
    pub fn category(&'static self) -> &'static Folder {
        self.path().first().copied().unwrap_or(self)
    }
}

/// Business.
pub static BUSINESS: Folder = Folder::top("business");
/// Business > Business Process, where the reference lists Arrow Shapes besides Flowchart.
pub static BUSINESS_PROCESS: Folder =
    Folder { id: "business-process", name: names::folder("business-process"), parent: Some(&BUSINESS), last: false };
/// Flowchart.
pub static FLOWCHART: Folder = Folder::top("flowchart");
/// General.
pub static GENERAL: Folder = Folder::top("general");
/// Network.
pub static NETWORK: Folder = Folder::top("network");
/// Software and Database.
pub static SOFTWARE: Folder = Folder::top("software-database");
/// Drawing Aids, the category of the drawing aids, last in the menu. No stencil stands in it yet, so no listing names it.
pub static DRAWING_AIDS: Folder = Folder { id: "drawing-aids", name: names::folder("drawing-aids"), parent: None, last: true };
/// Engineering.
pub static ENGINEERING: Folder = Folder::top("engineering");
/// Icons.
pub static ICONS: Folder = Folder::top("icons");
/// Infographics.
pub static INFOGRAPHICS: Folder = Folder::top("infographics");
/// Maps and Floor Plans.
pub static MAPS: Folder = Folder::top("maps-floor-plans");
/// Schedule.
pub static SCHEDULE: Folder = Folder::top("schedule");
/// Business > Organization Chart.
pub static ORG_CHART: Folder = Folder { id: "org-chart", name: names::folder("org-chart"), parent: Some(&BUSINESS), last: false };
/// Business > Brainstorming.
pub static BRAINSTORMING: Folder = Folder { id: "brainstorming", name: names::folder("brainstorming"), parent: Some(&BUSINESS), last: false };
/// Business > Charts and Graphs.
pub static CHARTS_GRAPHS: Folder = Folder { id: "charts-graphs", name: names::folder("charts-graphs"), parent: Some(&BUSINESS), last: false };
/// Business > Drill-down Diagram.
pub static DRILL_DOWN: Folder = Folder { id: "drill-down-diagram", name: names::folder("drill-down-diagram"), parent: Some(&BUSINESS), last: false };
/// Software and Database > Database.
pub static DATABASE: Folder = Folder { id: "database", name: names::folder("database"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Software.
pub static SOFTWARE_SOFTWARE: Folder = Folder { id: "software", name: names::folder("software"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Web Diagram.
pub static WEB_DIAGRAM: Folder = Folder { id: "web-diagram", name: names::folder("web-diagram"), parent: Some(&SOFTWARE), last: false };
/// Software and Database > Wireframe.
pub static WIREFRAME: Folder = Folder { id: "wireframe", name: names::folder("wireframe"), parent: Some(&SOFTWARE), last: false };
/// Maps and Floor Plans > Building Plan.
pub static BUILDING_PLAN: Folder = Folder { id: "building-plan", name: names::folder("building-plan"), parent: Some(&MAPS), last: false };
/// Maps and Floor Plans > Map.
pub static MAP: Folder = Folder { id: "map", name: names::folder("map"), parent: Some(&MAPS), last: false };
/// Engineering > Electrical Engineering.
pub static ELECTRICAL: Folder =
    Folder { id: "electrical-engineering", name: names::folder("electrical-engineering"), parent: Some(&ENGINEERING), last: false };
/// Engineering > Mechanical Engineering.
pub static MECHANICAL: Folder =
    Folder { id: "mechanical-engineering", name: names::folder("mechanical-engineering"), parent: Some(&ENGINEERING), last: false };
/// Engineering > Process Engineering.
pub static PROCESS: Folder =
    Folder { id: "process-engineering", name: names::folder("process-engineering"), parent: Some(&ENGINEERING), last: false };

/// Every folder written here: those of the first batches and the ones the 0.2.6 stencil batches share, by id. A family's own are in its table ([`all`]).
pub static FOLDERS: [&Folder; 25] = [
    &BRAINSTORMING,
    &BUILDING_PLAN,
    &BUSINESS,
    &BUSINESS_PROCESS,
    &CHARTS_GRAPHS,
    &DATABASE,
    &DRAWING_AIDS,
    &DRILL_DOWN,
    &ELECTRICAL,
    &ENGINEERING,
    &FLOWCHART,
    &GENERAL,
    &ICONS,
    &INFOGRAPHICS,
    &MAP,
    &MAPS,
    &MECHANICAL,
    &NETWORK,
    &ORG_CHART,
    &PROCESS,
    &SCHEDULE,
    &SOFTWARE_SOFTWARE,
    &SOFTWARE,
    &WEB_DIAGRAM,
    &WIREFRAME,
];

/// Every folder of More Shapes: [`FOLDERS`] and then each family's.
pub fn all() -> impl Iterator<Item = &'static Folder> {
    FOLDERS.iter().copied().chain(FAMILIES.iter().flat_map(|family| family.folders.iter().copied()))
}

/// The folder with the id `id`, as the stencil index names it.
pub(super) fn by_id(id: &str) -> Option<&'static Folder> {
    all().find(|folder| folder.id == id)
}

/// The path of `folder` as a listing says it: `[{id, name}]` from the category down, with `last: true` on a folder that stands after its neighbours.
pub(super) fn path_json(folder: &'static Folder) -> Value {
    Value::Array(
        folder
            .path()
            .into_iter()
            .map(|f| if f.last { json!({ "id": f.id, "name": f.name, "last": true }) } else { json!({ "id": f.id, "name": f.name }) })
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use std::collections::BTreeSet;

    use super::*;
    use crate::stencil::registered;

    #[test]
    fn every_folder_has_its_own_id_a_name_from_the_table_and_a_short_path() {
        let ids: BTreeSet<&str> = FOLDERS.iter().map(|f| f.id).collect();
        assert_eq!(ids.len(), FOLDERS.len(), "a folder id is used twice");
        for folder in FOLDERS {
            assert!(!folder.id.is_empty() && folder.id.chars().all(|c| c.is_ascii_lowercase() || c == '-'), "{}", folder.id);
            assert!(!folder.name.trim().is_empty() && folder.name == folder.name.trim(), "{}", folder.id);
            assert_eq!(folder.name, names::folder(folder.id), "{}", folder.id);
            let path = folder.path();
            assert!((1..=MAX_FOLDER_DEPTH).contains(&path.len()), "{}", folder.id);
            assert_eq!(path.last().map(|f| f.id), Some(folder.id));
            assert!(folder.category().parent.is_none(), "{}", folder.id);
            // A parent is written here too.
            assert!(folder.parent.is_none_or(|p| FOLDERS.contains(&p)), "{}", folder.id);
        }
    }

    #[test]
    fn every_registered_stencil_stands_in_a_folder_written_here() {
        for stencil in registered() {
            for folder in std::iter::once(stencil.folder).chain(stencil.also_in().iter().copied()) {
                assert!(all().any(|known| known == folder), "{}: {}", stencil.id, folder.id);
            }
            assert_eq!(stencil.category(), stencil.folder.category().name);
        }
    }

    /// A family's folders keep the rules of the folders here, and no id is used twice among them all.
    #[test]
    fn every_folder_of_a_family_has_an_id_of_its_own_a_name_and_a_short_path() {
        let ids: BTreeSet<&str> = all().map(|f| f.id).collect();
        assert_eq!(ids.len(), all().count(), "a folder id is used twice");
        for folder in all() {
            assert!(!folder.name.trim().is_empty() && folder.name == folder.name.trim(), "{}", folder.id);
            assert!((1..=MAX_FOLDER_DEPTH).contains(&folder.path().len()), "{}", folder.id);
            assert!(folder.parent.is_none_or(|p| all().any(|known| known == p)), "{}", folder.id);
        }
    }

    #[test]
    fn a_path_runs_from_the_category_down_and_stops_at_the_depth_limit() {
        static TOP: Folder = Folder { id: "a", name: "A", parent: None, last: false };
        static MID: Folder = Folder { id: "b", name: "B", parent: Some(&TOP), last: false };
        static LOW: Folder = Folder { id: "c", name: "C", parent: Some(&MID), last: false };
        static DEEPER: Folder = Folder { id: "d", name: "D", parent: Some(&LOW), last: false };
        static DEEPEST: Folder = Folder { id: "e", name: "E", parent: Some(&DEEPER), last: false };
        let ids = |f: &'static Folder| f.path().iter().map(|f| f.id).collect::<Vec<_>>();
        assert_eq!(ids(&LOW), ["a", "b", "c"]);
        assert_eq!(ids(&DEEPEST), ["a", "b", "c", "d"], "the nearest to the category are kept");
        assert_eq!((LOW.category().id, DEEPEST.category().id), ("a", "a"));
        assert_eq!(path_json(&LOW), json!([{"id": "a", "name": "A"}, {"id": "b", "name": "B"}, {"id": "c", "name": "C"}]));
        assert_eq!(path_json(&DRAWING_AIDS), json!([{"id": "drawing-aids", "name": "Drawing Aids", "last": true}]));
    }

    /// A loop of parents, which only a mistake writes, ends and does not hang.
    #[test]
    fn a_loop_of_parents_ends() {
        static ONE: Folder = Folder { id: "one", name: "One", parent: Some(&TWO), last: false };
        static TWO: Folder = Folder { id: "two", name: "Two", parent: Some(&ONE), last: false };
        assert_eq!(ONE.path().len(), MAX_FOLDER_DEPTH);
    }

    /// The folders the 0.2.6 stencil batches share are written once, each with the name and the parent it has.
    #[test]
    fn the_folders_the_stencil_batches_share_are_written_once_with_their_parents() {
        let shared: [(&str, &str, Option<&str>); 18] = [
            ("brainstorming", "Brainstorming", Some("business")),
            ("building-plan", "Building Plan", Some("maps-floor-plans")),
            ("charts-graphs", "Charts and Graphs", Some("business")),
            ("database", "Database", Some("software-database")),
            ("drill-down-diagram", "Drill-down Diagram", Some("business")),
            ("electrical-engineering", "Electrical Engineering", Some("engineering")),
            ("engineering", "Engineering", None),
            ("icons", "Icons", None),
            ("infographics", "Infographics", None),
            ("map", "Map", Some("maps-floor-plans")),
            ("maps-floor-plans", "Maps and Floor Plans", None),
            ("mechanical-engineering", "Mechanical Engineering", Some("engineering")),
            ("org-chart", "Organization Chart", Some("business")),
            ("process-engineering", "Process Engineering", Some("engineering")),
            ("schedule", "Schedule", None),
            ("software", "Software", Some("software-database")),
            ("web-diagram", "Web Diagram", Some("software-database")),
            ("wireframe", "Wireframe", Some("software-database")),
        ];
        for (id, name, parent) in shared {
            let folder = all().find(|f| f.id == id);
            assert!(folder.is_some(), "{id} is not written");
            let folder = folder.unwrap();
            assert_eq!(folder.name, name, "{id}");
            assert_eq!(folder.parent.map(|p| p.id), parent, "{id}");
        }
    }
}
