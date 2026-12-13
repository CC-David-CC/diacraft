//! The kinds of change a comparison lists: a stable id and the words of each, the order the table gives them in, and the
//! group each is shown under in the Compare pane.

/// What a change is. The order of the variants is the order of the table: the items of one shape are in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Kind {
    PageAdded,
    PageRemoved,
    PageRenamed,
    PageOrder,
    PageSetup,
    ShapeAdded,
    ShapeRemoved,
    Moved,
    Resized,
    Rotated,
    Flipped,
    Text,
    TextFormat,
    Format,
    Geometry,
    Data,
    User,
    Connections,
    Hyperlinks,
    Layers,
    Master,
    Order,
    Protection,
    Comments,
    Other,
    Masters,
    Styles,
    LayerList,
    Properties,
    Macros,
    Pictures,
    Formula,
    // The organization chart's kinds; `Data` is the Shape Data row of a position.
    PositionAdded,
    PositionRemoved,
    Name,
    Title,
    ReportsTo,
    PositionType,
}

/// Every kind, in the order of the table: the drawing's, then the organization chart's.
pub const ALL: [Kind; 38] = [
    Kind::PageAdded,
    Kind::PageRemoved,
    Kind::PageRenamed,
    Kind::PageOrder,
    Kind::PageSetup,
    Kind::ShapeAdded,
    Kind::ShapeRemoved,
    Kind::Moved,
    Kind::Resized,
    Kind::Rotated,
    Kind::Flipped,
    Kind::Text,
    Kind::TextFormat,
    Kind::Format,
    Kind::Geometry,
    Kind::Data,
    Kind::User,
    Kind::Connections,
    Kind::Hyperlinks,
    Kind::Layers,
    Kind::Master,
    Kind::Order,
    Kind::Protection,
    Kind::Comments,
    Kind::Other,
    Kind::Masters,
    Kind::Styles,
    Kind::LayerList,
    Kind::Properties,
    Kind::Macros,
    Kind::Pictures,
    Kind::Formula,
    Kind::PositionAdded,
    Kind::PositionRemoved,
    Kind::Name,
    Kind::Title,
    Kind::ReportsTo,
    Kind::PositionType,
];

/// The group of the Compare pane's filters a kind is shown under.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    Added,
    Removed,
    MovedOrResized,
    Text,
    Format,
    Data,
    Connections,
    Other,
}

/// The groups, in the order the pane lists them.
pub const GROUPS: [Group; 8] =
    [Group::Added, Group::Removed, Group::MovedOrResized, Group::Text, Group::Format, Group::Data, Group::Connections, Group::Other];

impl Group {
    /// The stable id of the group.
    pub fn id(self) -> &'static str {
        match self {
            Group::Added => "added",
            Group::Removed => "removed",
            Group::MovedOrResized => "moved_or_resized",
            Group::Text => "text",
            Group::Format => "format",
            Group::Data => "data",
            Group::Connections => "connections",
            Group::Other => "other",
        }
    }

    /// The words of the pane's filter.
    pub fn words(self) -> &'static str {
        match self {
            Group::Added => "Added",
            Group::Removed => "Removed",
            Group::MovedOrResized => "Moved or resized",
            Group::Text => "Text",
            Group::Format => "Format",
            Group::Data => "Data",
            Group::Connections => "Connections",
            Group::Other => "Other",
        }
    }
}

impl Kind {
    /// The stable id of the kind, which a program reads (`drawing.compare`'s `kinds` and `counts`).
    pub fn id(self) -> &'static str {
        match self {
            Kind::PageAdded => "page_added",
            Kind::PageRemoved => "page_removed",
            Kind::PageRenamed => "page_renamed",
            Kind::PageOrder => "page_order",
            Kind::PageSetup => "page_setup",
            Kind::ShapeAdded => "shape_added",
            Kind::ShapeRemoved => "shape_removed",
            Kind::Moved => "moved",
            Kind::Resized => "resized",
            Kind::Rotated => "rotated",
            Kind::Flipped => "flipped",
            Kind::Text => "text",
            Kind::TextFormat => "text_format",
            Kind::Format => "format",
            Kind::Geometry => "geometry",
            Kind::Data => "data",
            Kind::User => "user",
            Kind::Connections => "connections",
            Kind::Hyperlinks => "hyperlinks",
            Kind::Layers => "layers",
            Kind::Master => "master",
            Kind::Order => "order",
            Kind::Protection => "protection",
            Kind::Comments => "comments",
            Kind::Other => "other",
            Kind::Masters => "masters",
            Kind::Styles => "styles",
            Kind::LayerList => "layer_list",
            Kind::Properties => "properties",
            Kind::Macros => "macros",
            Kind::Pictures => "pictures",
            Kind::Formula => "formula",
            Kind::PositionAdded => "position_added",
            Kind::PositionRemoved => "position_removed",
            Kind::Name => "name",
            Kind::Title => "title",
            Kind::ReportsTo => "reports_to",
            Kind::PositionType => "position_type",
        }
    }

    /// The words of the kind: the Kind column of the results file and the pane's tags.
    pub fn words(self) -> &'static str {
        match self {
            Kind::PageAdded => "Page added",
            Kind::PageRemoved => "Page removed",
            Kind::PageRenamed => "Page renamed",
            Kind::PageOrder => "Page order",
            Kind::PageSetup => "Page setup",
            Kind::ShapeAdded => "Shape added",
            Kind::ShapeRemoved => "Shape removed",
            Kind::Moved => "Moved",
            Kind::Resized => "Resized",
            Kind::Rotated => "Rotated",
            Kind::Flipped => "Flipped",
            Kind::Text => "Text",
            Kind::TextFormat => "Text format",
            Kind::Format => "Format",
            Kind::Geometry => "Geometry",
            Kind::Data => "Shape Data",
            Kind::User => "User cells",
            Kind::Connections => "Connections",
            Kind::Hyperlinks => "Hyperlinks",
            Kind::Layers => "Layers",
            Kind::Master => "Master",
            Kind::Order => "Order",
            Kind::Protection => "Protection",
            Kind::Comments => "Comments",
            Kind::Other => "Other",
            Kind::Masters => "Masters",
            Kind::Styles => "Styles",
            Kind::LayerList => "Layer list",
            Kind::Properties => "Document properties",
            Kind::Macros => "Macro project",
            Kind::Pictures => "Pictures",
            Kind::Formula => "Formula",
            Kind::PositionAdded => "Position added",
            Kind::PositionRemoved => "Position removed",
            Kind::Name => "Name",
            Kind::Title => "Title",
            Kind::ReportsTo => "Reports to",
            Kind::PositionType => "Position type",
        }
    }

    /// The kind an id names, or `None`. The organization chart's `data` is the drawing's `data`: one id, one kind.
    pub fn of_id(id: &str) -> Option<Kind> {
        ALL.into_iter().find(|kind| kind.id() == id)
    }

    /// The group the pane's filters list the kind under.
    pub fn group(self) -> Group {
        match self {
            Kind::PageAdded | Kind::ShapeAdded | Kind::PositionAdded => Group::Added,
            Kind::PageRemoved | Kind::ShapeRemoved | Kind::PositionRemoved => Group::Removed,
            Kind::Moved | Kind::Resized | Kind::Rotated | Kind::Flipped | Kind::Order | Kind::PageOrder => Group::MovedOrResized,
            Kind::Text | Kind::TextFormat | Kind::Name | Kind::Title => Group::Text,
            Kind::Format | Kind::Geometry | Kind::PageSetup | Kind::Styles | Kind::Master | Kind::PositionType => Group::Format,
            Kind::Data | Kind::User | Kind::Hyperlinks | Kind::Properties | Kind::Comments => Group::Data,
            Kind::Connections | Kind::ReportsTo => Group::Connections,
            _ => Group::Other,
        }
    }

    /// Whether the kind is one of the organization chart's compare.
    pub fn is_org(self) -> bool {
        matches!(self, Kind::PositionAdded | Kind::PositionRemoved | Kind::Name | Kind::Title | Kind::ReportsTo | Kind::PositionType)
    }
}

/// The group a kind id belongs to, for a program that reads `counts`: `None` for an id that is no kind.
pub fn group_of(id: &str) -> Option<Group> {
    Kind::of_id(id).map(Kind::group)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_one_id_and_the_table_is_in_the_order_of_the_variants() {
        let mut ids = std::collections::HashSet::new();
        for (at, kind) in ALL.iter().enumerate() {
            assert!(ids.insert(kind.id()), "{} twice", kind.id());
            assert_eq!(Kind::of_id(kind.id()), Some(*kind));
            assert!(!kind.words().is_empty());
            if let Some(next) = ALL.get(at + 1) {
                assert!(kind < next, "{kind:?} is before {next:?} in the table");
            }
        }
        assert_eq!(Kind::of_id("no_such_kind"), None);
    }

    #[test]
    fn every_group_is_used_and_named() {
        for group in GROUPS {
            assert!(ALL.iter().any(|k| k.group() == group), "{group:?} holds no kind");
            assert!(!group.words().is_empty() && !group.id().is_empty());
        }
    }
}
