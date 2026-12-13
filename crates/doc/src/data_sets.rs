//! Data sets: the tables a drawing imports from local files and links to its shapes (part A).
//!
//! **A data set is a snapshot stored in the drawing**: its columns, its rows, the key that tells the rows apart across refreshes, the links that join a row to shapes, the settings and the
//! shapes in conflict. The link runs one way, from the file to the drawing. A drawing shows its data sets with the source file absent.
//!
//! **Ids are never given again**. A drawing keeps the id its next data set takes ([`DataSets::next_id`], the file's `NextID`) and a data set keeps the id its next row takes
//! ([`DataSet::next_row_id`], `NextRowID`); removing a data set or a row moves neither back.
//!
//! **The model.** [`DataSets`] holds each [`DataSet`] behind an `Arc`, and a data set's rows are a persistent list ([`SharedVec`]) behind their own `Arc`s, so that a clone of a document (an undo
//! step) takes a count and an edit of one setting copies no row. The links are a map from the shape to its row, so that a shape links to at most one row of a data set by the shape of the type.
//!
//! **Window state** ([`WindowState`]) is the tab order, the tab in front and each data set's sort. It is view state: the commands change it as no undo step.
//!
//! **What a file keeps** (FEAT.LINKDATA.VSDX): a data set read from a `.vsdx` file also holds what the file says that no field of the model does ([`FileRecord`], and [`SetsRecord`] for the list), so that a
//! save writes it back as it was. A data set that DiaCraft cannot read in full is read only ([`ReadOnly`]).
//!
//! **Caps**: [`MAX_DATA_SETS`] data sets in a drawing, [`MAX_DATA_COLUMNS`] columns and [`MAX_DATA_ROWS`] rows in a data set, [`MAX_ROW_LINKS`] shapes linked to a row, and
//! [`MAX_SHAPES_PER_DATA_COMMAND`] shapes in one command. They hold at each door: [`DataSets::add`] is the import's, [`DataSet::new`] and [`DataSets::from_parts`] are a file reader's.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use crate::raw::{Passthrough, RawAttrs};
use crate::shared::SharedVec;
use crate::{TextProblem, check_text, page_name_key};

/// Most data sets a drawing holds.
pub const MAX_DATA_SETS: usize = 64;

/// Most columns a data set holds.
pub const MAX_DATA_COLUMNS: usize = 256;

/// Most rows a data set holds.
pub const MAX_DATA_ROWS: usize = 16_384;

/// Most shapes one row links to.
pub const MAX_ROW_LINKS: usize = 4_096;

/// Most shapes one command links, unlinks or creates.
pub const MAX_SHAPES_PER_DATA_COMMAND: usize = 4_096;

/// Most pairs one run of Link Data matches by, and a data set keeps (project rule).
pub const MAX_LINK_RULES: usize = 8;

/// The width a new column has in the window, in pixels.
pub const DEFAULT_COLUMN_WIDTH: u32 = 100;

/// Least and most pixels the commands make a column wide; a width a file holds is kept as it is.
pub const MIN_COLUMN_WIDTH: u32 = 16;
pub const MAX_COLUMN_WIDTH: u32 = 2_000;

/// `Options` bit: the data set is not shown in the External Data window and takes no part in a refresh.
pub const OPTION_NOT_IN_WINDOW: u32 = 1;
/// `Options` bit: the data set is not listed in Refresh Data.
pub const OPTION_NOT_IN_REFRESH_LIST: u32 = 2;
/// `Options` bit: Configure Refresh cannot change the key or the overwrite box.
pub const OPTION_KEY_FIXED: u32 = 4;
/// `Options` bit: the query waits for the next refresh.
pub const OPTION_QUERY_DEFERRED: u32 = 8;
/// `Options` bit: links are not copied with a copied shape.
pub const OPTION_NO_COPIED_LINKS: u32 = 16;

/// What can be wrong with a data set, a column, a row or a link. Each says the cap or the thing it means, and a call that gets one has changed nothing.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DataSetError {
    #[error("a drawing holds at most {max} data sets", max = MAX_DATA_SETS)]
    TooManySets,
    #[error("a data set holds at most {max} columns", max = MAX_DATA_COLUMNS)]
    TooManyColumns,
    #[error("a data set holds at most {max} rows", max = MAX_DATA_ROWS)]
    TooManyRows,
    #[error("a row links to at most {max} shapes", max = MAX_ROW_LINKS)]
    TooManyLinks,
    #[error("a data set needs at least one column")]
    NoColumns,
    #[error("no data set has id {0}")]
    NoSuchSet(u32),
    #[error("data set {0} is used by more than one data set")]
    DuplicateSet(u32),
    #[error("data set {set} has no row {row}")]
    NoSuchRow { set: u32, row: u32 },
    #[error("row {row} is in the data set more than once")]
    DuplicateRow { row: u32 },
    #[error("data set {set} has no column called \"{column}\"")]
    NoSuchColumn { set: u32, column: String },
    #[error("two columns of the data set are called \"{0}\"")]
    DuplicateColumn(String),
    #[error("a row needs one value for each column")]
    WrongValueCount,
    #[error("the data set's name {0}")]
    BadName(TextProblem),
    #[error("another data set is called \"{0}\" (names are compared without regard to case)")]
    NameTaken(String),
    #[error("the column's name {0}")]
    BadColumnName(TextProblem),
    #[error("another column of this data set is called \"{0}\" (names are compared without regard to case)")]
    ColumnNameTaken(String),
    #[error("a column is from {min} to {max} pixels wide", min = MIN_COLUMN_WIDTH, max = MAX_COLUMN_WIDTH)]
    BadWidth,
    #[error("a column's place is from 0 to {0}")]
    BadPlace(usize),
    #[error("a shape links to one row of a data set once")]
    DuplicateLink,
    #[error("a data set keeps at most {max} pairs of Link Data", max = MAX_LINK_RULES)]
    TooManyRules,
    #[error("no ids are left")]
    IdsExhausted,
    #[error("data set {0} cannot be linked: DiaCraft could not read all of it from its file, so its links can be removed but not made")]
    ReadOnly(u32),
}

/// The type of a column: one of the eight Shape Data types, by the numbers of the `Type` cell. A linked field takes its column's type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ColumnType {
    #[default]
    String,
    FixedList,
    Number,
    Boolean,
    VariableList,
    Date,
    Duration,
    Currency,
}

impl ColumnType {
    pub const ALL: [ColumnType; 8] = [
        ColumnType::String,
        ColumnType::FixedList,
        ColumnType::Number,
        ColumnType::Boolean,
        ColumnType::VariableList,
        ColumnType::Date,
        ColumnType::Duration,
        ColumnType::Currency,
    ];

    /// The number of the `Type` cell, and of a file's `DataType`.
    pub const fn code(self) -> u8 {
        match self {
            ColumnType::String => 0,
            ColumnType::FixedList => 1,
            ColumnType::Number => 2,
            ColumnType::Boolean => 3,
            ColumnType::VariableList => 4,
            ColumnType::Date => 5,
            ColumnType::Duration => 6,
            ColumnType::Currency => 7,
        }
    }

    /// The type a number names; `None` outside the eight.
    pub fn from_code(code: u32) -> Option<ColumnType> {
        ColumnType::ALL.into_iter().find(|t| u32::from(t.code()) == code)
    }

    /// The word the commands use, the same as the Shape Data commands'.
    pub const fn word(self) -> &'static str {
        match self {
            ColumnType::String => "string",
            ColumnType::FixedList => "fixed_list",
            ColumnType::Number => "number",
            ColumnType::Boolean => "boolean",
            ColumnType::VariableList => "variable_list",
            ColumnType::Date => "date",
            ColumnType::Duration => "duration",
            ColumnType::Currency => "currency",
        }
    }

    /// The type a word names, in any case, with a space, a hyphen or an underscore between words.
    pub fn from_word(text: &str) -> Option<ColumnType> {
        let word = text.trim().to_ascii_lowercase().replace([' ', '-'], "_");
        ColumnType::ALL.into_iter().find(|t| t.word() == word)
    }

    /// Whether the values of such a column are numbers, which a key compares as numbers.
    pub const fn is_numeric(self) -> bool {
        matches!(self, ColumnType::Number | ColumnType::Duration | ColumnType::Currency)
    }
}

/// One column of a data set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    /// The column's heading in the source as read at import (`ColumnNameID`), unique in the set. It is what names the column to the commands.
    pub identity: Arc<str>,
    /// The name of the Shape Data row (`Prop.<name>`) that holds the column's value on a linked shape (`Name`), unique in the set.
    pub field_name: Arc<str>,
    /// The heading the window shows and the `Label` of the linked fields. It starts as the identity.
    pub display_name: Arc<str>,
    /// The column's place in the window, 0 for the left-most (`DisplayOrder`).
    pub order: u32,
    /// The column's width in the window, in pixels (`DisplayWidth`).
    pub width: u32,
    /// Whether the column shows in the window and on linked shapes (`Mapped`, absent meaning shown).
    pub visible: bool,
    pub kind: ColumnType,
    /// The unit of a number column, the currency of a currency column and the calendar of a date column, where the file or the import gives them.
    pub unit: Option<Arc<str>>,
    pub currency: Option<Arc<str>>,
    pub calendar: Option<u32>,
    /// The `Hyperlink` mark. What it does is not known: it is kept and nothing reads it.
    pub hyperlink: bool,
    /// The attributes a file gave that the model has no field for (`LangID`, `Degree`, `OrigLabel`), as read.
    pub raw: RawAttrs,
}

impl Column {
    /// A column of strings named `identity`, linked to shapes by the field `field_name`, shown under its identity.
    pub fn new(identity: impl Into<Arc<str>>, field_name: impl Into<Arc<str>>) -> Column {
        let identity = identity.into();
        Column {
            display_name: Arc::clone(&identity),
            identity,
            field_name: field_name.into(),
            order: 0,
            width: DEFAULT_COLUMN_WIDTH,
            visible: true,
            kind: ColumnType::String,
            unit: None,
            currency: None,
            calendar: None,
            hyperlink: false,
            raw: RawAttrs::default(),
        }
    }

    /// [`Column::new`] with a type.
    pub fn of_type(mut self, kind: ColumnType) -> Column {
        self.kind = kind;
        self
    }

    /// The language tag the file gave or a command set (`LangID`); `None` for none.
    pub fn language(&self) -> Option<&str> {
        self.raw.get(LANG_ID).filter(|tag| !tag.is_empty())
    }

    /// Puts `tag` in place of the column's `LangID`, or takes it away. The other attributes keep their order.
    fn set_language(&mut self, tag: Option<&str>) {
        if self.language() == tag {
            return;
        }
        let mut raw = RawAttrs::new();
        let mut placed = false;
        for (name, value) in self.raw.iter() {
            if name != LANG_ID {
                raw.push(name, value);
            } else if let Some(tag) = tag.filter(|_| !placed) {
                raw.push(LANG_ID, tag);
                placed = true;
            }
        }
        if let Some(tag) = tag.filter(|_| !placed) {
            raw.push(LANG_ID, tag);
        }
        self.raw = raw;
    }
}

/// The attribute of a file's `DataColumn` that holds the language tag.
const LANG_ID: &str = "LangID";

/// The value of a row in one column: the text of the value in the column's type, or `None` for a blank cell. A value that does not read as the column's type stays as its text.
pub type Cell = Option<Box<str>>;

/// One row of a data set: an id that no other row of the set ever has, and one value for each column, in the order of [`DataSet::columns`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub id: u32,
    pub values: Box<[Cell]>,
}

/// How a data set tells its rows apart across refreshes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Key {
    /// By their order in the file: the n-th row is row id n after every refresh.
    #[default]
    RowOrder,
    /// By the values of these columns together, named by identity.
    Columns(Vec<Arc<str>>),
}

/// A key column's value as keys compare it (project rule until census ask 3 reads the reference): text with case, numbers as numbers.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum KeyValue {
    Blank,
    /// The bits of the 64-bit float a number column's text reads as, `-0` the same as `0`.
    Number(u64),
    Text(Box<str>),
}

impl KeyValue {
    /// The value `cell` of a column of type `kind` as a key compares it: what an import asks to find a column whose values are all different.
    pub fn of(kind: ColumnType, cell: &Cell) -> KeyValue {
        let Some(text) = cell else { return KeyValue::Blank };
        if kind.is_numeric()
            && let Ok(number) = text.trim().parse::<f64>()
            && number.is_finite()
        {
            // `-0.0 == 0.0`, and only their bits differ.
            return KeyValue::Number(if number == 0.0 { 0 } else { number.to_bits() });
        }
        KeyValue::Text(text.clone())
    }
}

/// One link: the row `row` of a data set is joined to the shape `shape` of the page `page`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Link {
    pub row: u32,
    pub page: u32,
    pub shape: u32,
}

/// What a pair of Link Data compares a column with on a shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkTarget {
    /// The shape's text.
    Text,
    /// The shape's name.
    Name,
    /// The Shape Data field of this label.
    Field(Arc<str>),
}

/// One pair of Link Data (the file's `AutoLinkComparison`): the value of the column of this identity equals the target of the shape. A data set keeps the pairs of its last run, which
/// Autolink After Refresh uses again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkRule {
    pub column: Arc<str>,
    pub target: LinkTarget,
}

/// Why a refresh left a shape in conflict.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConflictKind {
    /// The shape's row is gone.
    RowDeleted,
    /// The shape's row can no longer be told apart from another: two rows hold the same key.
    RowRepeated,
}

/// A shape in conflict after a refresh (the file's `RefreshConflict`), kept until it is resolved.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conflict {
    pub row: u32,
    pub page: u32,
    pub shape: u32,
    pub kind: ConflictKind,
}

/// What linking a row to a shape that is linked to another row of the set already does. The numbers are Never 0, Always 1, Prompt 2.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkReplace {
    Never,
    Always,
    #[default]
    Prompt,
}

impl LinkReplace {
    pub const ALL: [LinkReplace; 3] = [LinkReplace::Never, LinkReplace::Always, LinkReplace::Prompt];

    pub const fn code(self) -> u8 {
        match self {
            LinkReplace::Never => 0,
            LinkReplace::Always => 1,
            LinkReplace::Prompt => 2,
        }
    }

    pub fn from_code(code: u32) -> Option<LinkReplace> {
        LinkReplace::ALL.into_iter().find(|r| u32::from(r.code()) == code)
    }

    /// The word the commands use.
    pub const fn word(self) -> &'static str {
        match self {
            LinkReplace::Never => "never",
            LinkReplace::Always => "always",
            LinkReplace::Prompt => "prompt",
        }
    }

    pub fn from_word(text: &str) -> Option<LinkReplace> {
        let word = text.trim().to_ascii_lowercase();
        LinkReplace::ALL.into_iter().find(|r| r.word() == word)
    }
}

/// A data set's settings. The defaults are what an import writes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Settings {
    /// Refresh every this many minutes; 0 for never.
    pub interval: u32,
    /// A refresh overwrites values a person typed ("Overwrite user changes to shape data").
    pub overwrite: bool,
    /// The Refresh Conflicts pane is not shown. Nothing in the window sets it; it is kept from a file.
    pub no_conflict_window: bool,
    pub replace_links: LinkReplace,
    /// The `Options` bits ([`OPTION_NOT_IN_WINDOW`] and those after it), kept from a file; 0 for an import.
    pub options: u32,
    /// When the data set was last imported or refreshed, as `YYYY-MM-DDThh:mm:ss`.
    pub time_refreshed: Option<Arc<str>>,
}

impl Settings {
    /// Whether the window shows the data set (`Options` bit 1).
    pub fn shown_in_window(&self) -> bool {
        self.options & OPTION_NOT_IN_WINDOW == 0
    }

    /// Whether a refresh reads the data set: bit 1 takes it out of a refresh too.
    pub fn refreshes(&self) -> bool {
        self.options & OPTION_NOT_IN_WINDOW == 0
    }

    /// Whether Refresh Data lists the data set (bits 1 and 2).
    pub fn listed_in_refresh(&self) -> bool {
        self.options & (OPTION_NOT_IN_WINDOW | OPTION_NOT_IN_REFRESH_LIST) == 0
    }

    /// Whether Configure Refresh can change the key and the overwrite box (bit 4).
    pub fn key_can_change(&self) -> bool {
        self.options & OPTION_KEY_FIXED == 0
    }

    /// Whether a copy of a linked shape is linked to the same row (bit 16).
    pub fn copies_links(&self) -> bool {
        self.options & OPTION_NO_COPIED_LINKS == 0
    }
}

/// The kind of file a data set's rows came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SourceKind {
    Csv,
    Xlsx,
}

impl SourceKind {
    pub const fn word(self) -> &'static str {
        match self {
            SourceKind::Csv => "csv",
            SourceKind::Xlsx => "xlsx",
        }
    }
}

/// Where a data set's rows came from, so that a refresh can read them again. A file is read only by an import and a refresh, never by opening the drawing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    pub kind: SourceKind,
    /// The file's path as the person picked it (its name only in the web app).
    pub path: Arc<str>,
    /// For a workbook the worksheet, named range or range (`Sheet1`, a name, `Sheet1!A1:D20`). An import of a workbook always sets it.
    pub selection: Option<Arc<str>>,
    /// Whether `selection` is a defined name of the workbook. When it is not, `selection` is a worksheet's name or a range (`Sheet1!A1:D20`, `'My Sheet'!A1:D20`).
    pub named_range: bool,
    /// Whether the first row holds the headings.
    pub headers: bool,
    /// For a text file, the delimiter and the encoding it was read with.
    pub delimiter: Option<char>,
    pub encoding: Option<Arc<str>>,
    /// The headings, by identity, of the columns Custom Import kept, in the order of the file; `None` when it kept all of them. A refresh keeps the same columns.
    pub columns_kept: Option<Vec<Arc<str>>>,
    /// The rows Custom Import left unticked, one entry for each, empty when it kept every row. An entry holds the texts of the row's key columns in the key's order (a blank cell is
    /// the empty text), or, for a data set keyed by row order, one text with the row's place in the file counted from 1. A refresh leaves the same rows out, and keeps a new row of the file.
    pub rows_left_out: Vec<Vec<Arc<str>>>,
}

/// The sort the window shows a data set in (`SortColumn`, `SortAsc`); a data set with none is in its original order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sort {
    pub set: u32,
    /// The column sorted by, by identity.
    pub column: Arc<str>,
    pub ascending: bool,
}

/// What the External Data window keeps with the drawing: the order of its tabs (`DataWindowOrder`), the tab in front (`ActiveRecordsetID`) and each data set's sort. An id here may name a data
/// set that is gone (undo can bring it back): [`DataSets::tab_order`], [`DataSets::active`] and [`DataSets::sort_of`] read only what is there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WindowState {
    pub order: Vec<u32>,
    pub active: Option<u32>,
    pub sorts: Vec<Sort>,
    /// "Show this dialog box on file open" of Refresh Data: the window shows that dialog after it opens the drawing. Nothing is read until the person asks.
    pub refresh_on_open: bool,
}

/// Why a data set read from a file is read only: it is shown, its links can be removed and none can be made, and it cannot be refreshed. A save writes its connection, the attributes
/// of its `DataRecordSet` and its rows as they were read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadOnly {
    /// Its connection is not one of a workbook or a text file, or it names none.
    Connection,
    /// Its command is not one DiaCraft runs.
    Query,
    /// A column has a type that is not one of the eight.
    ColumnType,
    /// Its rows could not be read from the file.
    Rows,
    /// The file has no part with its rows.
    NoRows,
}

impl ReadOnly {
    pub const ALL: [ReadOnly; 5] = [ReadOnly::Connection, ReadOnly::Query, ReadOnly::ColumnType, ReadOnly::Rows, ReadOnly::NoRows];

    /// The word DiaCraft's own files and the commands use.
    pub const fn word(self) -> &'static str {
        match self {
            ReadOnly::Connection => "connection",
            ReadOnly::Query => "query",
            ReadOnly::ColumnType => "column_type",
            ReadOnly::Rows => "rows",
            ReadOnly::NoRows => "no_rows",
        }
    }

    pub fn from_word(text: &str) -> Option<ReadOnly> {
        ReadOnly::ALL.into_iter().find(|r| r.word() == text)
    }

    /// What a person is told of why the data set cannot be refreshed.
    pub const fn tip(self) -> &'static str {
        match self {
            ReadOnly::Connection => "this data set's connection is not one DiaCraft reads",
            ReadOnly::Query => "this data set's query is not one DiaCraft runs",
            ReadOnly::ColumnType => "this data set has a column of a type DiaCraft does not read",
            ReadOnly::Rows | ReadOnly::NoRows => "DiaCraft could not read this data set's rows from the file",
        }
    }

    /// Whether the rows the data set shows are the file's: a data set whose rows could not be read shows none, and its links name rows it does not hold.
    pub const fn rows_read(self) -> bool {
        matches!(self, ReadOnly::Connection | ReadOnly::Query | ReadOnly::ColumnType)
    }
}

/// A connection of a file (`DataConnection`): its `ID`, and every other attribute it had, in order.
///
/// **It is never logged** (it may hold a password), so [`Debug`](std::fmt::Debug) names none of its attributes' values.
#[derive(Clone, PartialEq, Eq)]
pub struct Connection {
    pub id: u32,
    pub attrs: RawAttrs,
}

impl std::fmt::Debug for Connection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Connection {{ id: {}, {} attributes }}", self.id, self.attrs.len())
    }
}

/// What the file a data set was read from holds of it beside the fields of the model, so that a save writes it as it was. A data set made by an import has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileRecord {
    /// The attributes of its `DataRecordSet` that no field holds (`ReplaceLinks`, `Checksum` and any other), in order.
    pub attrs: RawAttrs,
    /// The elements of its `DataRecordSet` that no field holds.
    pub kept: Passthrough,
    /// The attributes of its `DataColumns` that no field holds.
    pub columns_attrs: RawAttrs,
    /// The connection it names.
    pub connection: Option<Arc<Connection>>,
    /// Its `Command`, as read.
    pub command: Option<Arc<str>>,
    /// The name of the part its rows were read from, and the `Id` of the relationship to it.
    pub part: Option<Arc<str>>,
    pub rel_id: Option<Arc<str>>,
    /// The bytes of that part, kept for a read-only data set, whose rows a save writes as they were.
    pub rowset: Option<Arc<[u8]>>,
}

/// What the file holds of the list of data sets beside the fields of the model.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetsRecord {
    /// The names of the parts the data sets and the connections were read from.
    pub recordsets_part: Option<Arc<str>>,
    pub connections_part: Option<Arc<str>>,
    /// The attributes and elements of `DataRecordSets` that no field holds.
    pub attrs: RawAttrs,
    pub kept: Passthrough,
    /// The same of `DataConnections`.
    pub connections_attrs: RawAttrs,
    pub connections_kept: Passthrough,
    /// The `NextID` of `DataConnections`.
    pub next_connection_id: u32,
    /// The connections no data set names, kept.
    pub unused_connections: Vec<Arc<Connection>>,
}

/// Everything a new data set is made of (an import's). The rows are numbered 1, 2, 3 and so on in the order given.
#[derive(Clone, Debug, Default)]
pub struct NewDataSet {
    /// The name wanted; a name taken already gets ` (2)`, ` (3)` and so on.
    pub name: String,
    pub source: Option<Source>,
    /// Shown left to right in this order.
    pub columns: Vec<Column>,
    /// Each row's values, one for each column.
    pub rows: Vec<Vec<Cell>>,
    pub key: Key,
    pub time_refreshed: Option<Arc<str>>,
}

/// Everything a data set read from a file holds: the ids are the file's.
#[derive(Clone, Debug, Default)]
pub struct DataSetParts {
    pub id: u32,
    pub name: Arc<str>,
    pub source: Option<Source>,
    pub columns: Vec<Column>,
    pub rows: Vec<Row>,
    /// The next row id the file keeps; raised past every row's id.
    pub next_row_id: u32,
    pub key: Key,
    pub links: Vec<Link>,
    pub conflicts: Vec<Conflict>,
    pub settings: Settings,
    /// Why DiaCraft cannot change it, for a data set a file's reader could not read in full.
    pub read_only: Option<ReadOnly>,
    /// What the file held of it beside the rest.
    pub file: Option<FileRecord>,
}

/// A row taken out of a data set, and the shapes `(page, shape)` that were linked to it.
pub type RemovedRow = (Arc<Row>, Vec<(u32, u32)>);

/// A data set: a table of a file, kept in the drawing, with its links.
#[derive(Clone, Debug, PartialEq)]
pub struct DataSet {
    id: u32,
    name: Arc<str>,
    source: Option<Arc<Source>>,
    columns: Arc<Vec<Column>>,
    rows: SharedVec<Arc<Row>>,
    next_row_id: u32,
    key: Key,
    /// The row each linked shape is linked to, by `(page, shape)`.
    links: Arc<BTreeMap<(u32, u32), u32>>,
    conflicts: Arc<Vec<Conflict>>,
    settings: Settings,
    /// The pairs of the last Link Data run, none for a set that had none.
    link_rules: Arc<Vec<LinkRule>>,
    read_only: Option<ReadOnly>,
    file: Option<Arc<FileRecord>>,
}

impl DataSet {
    /// The data set a file's reader makes of `parts`, held to the caps and to the model's rules: at least one column, no two columns of one identity or one field name, rows of one value for
    /// each column with ids that do not repeat, key columns that are columns, links to rows that are there (but for a data set whose rows could not be read), a shape linked once.
    pub fn new(parts: DataSetParts) -> Result<DataSet, DataSetError> {
        let DataSetParts { id, name, source, columns, rows, next_row_id, key, links, conflicts, settings, read_only, file } = parts;
        let rows_read = read_only.is_none_or(ReadOnly::rows_read);
        check_columns(&columns)?;
        if rows.len() > MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        let mut ids = HashSet::with_capacity(rows.len());
        let mut highest = 0_u32;
        for row in &rows {
            if row.values.len() != columns.len() {
                return Err(DataSetError::WrongValueCount);
            }
            if !ids.insert(row.id) {
                return Err(DataSetError::DuplicateRow { row: row.id });
            }
            highest = highest.max(row.id);
        }
        let above = highest.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        let mut map = BTreeMap::new();
        let mut per_row: HashMap<u32, usize> = HashMap::new();
        for link in links {
            if rows_read && !ids.contains(&link.row) {
                return Err(DataSetError::NoSuchRow { set: id, row: link.row });
            }
            let count = per_row.entry(link.row).or_insert(0);
            *count = count.saturating_add(1);
            if *count > MAX_ROW_LINKS {
                return Err(DataSetError::TooManyLinks);
            }
            if map.insert((link.page, link.shape), link.row).is_some() {
                return Err(DataSetError::DuplicateLink);
            }
        }
        let mut set = DataSet {
            id,
            name,
            source: source.map(Arc::new),
            columns: Arc::new(columns),
            rows: rows.into_iter().map(Arc::new).collect(),
            next_row_id: next_row_id.max(above),
            key: Key::RowOrder,
            links: Arc::new(map),
            conflicts: Arc::new(conflicts),
            settings,
            link_rules: Arc::default(),
            read_only,
            file: file.map(Arc::new),
        };
        set.set_key(key)?;
        Ok(set)
    }

    pub fn id(&self) -> u32 {
        self.id
    }

    /// The name on the data set's tab.
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn source(&self) -> Option<&Source> {
        self.source.as_deref()
    }

    pub fn set_source(&mut self, source: Option<Source>) {
        self.source = source.map(Arc::new);
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn settings_mut(&mut self) -> &mut Settings {
        &mut self.settings
    }

    pub fn key(&self) -> &Key {
        &self.key
    }

    /// Why the data set is read only, if it is.
    pub fn read_only(&self) -> Option<ReadOnly> {
        self.read_only
    }

    /// What the file the data set was read from holds of it beside the rest.
    pub fn file_record(&self) -> Option<&FileRecord> {
        self.file.as_deref()
    }

    pub fn set_file_record(&mut self, record: Option<FileRecord>) {
        self.file = record.map(Arc::new);
    }

    /// Sets the key. Its columns must be columns of the set, each once; a key of no column is row order.
    pub fn set_key(&mut self, key: Key) -> Result<(), DataSetError> {
        let key = match key {
            Key::Columns(named) if named.is_empty() => Key::RowOrder,
            Key::Columns(named) => {
                let mut seen = HashSet::with_capacity(named.len().min(MAX_DATA_COLUMNS));
                for identity in &named {
                    self.column_at(identity)?;
                    if !seen.insert(Arc::clone(identity)) {
                        return Err(DataSetError::DuplicateColumn(identity.to_string()));
                    }
                }
                Key::Columns(named)
            }
            Key::RowOrder => Key::RowOrder,
        };
        self.key = key;
        Ok(())
    }

    /// The values of `values` (one for each column) in the key's columns, as keys compare them; `None` for a data set keyed by row order, whose rows are told apart by their place.
    pub fn key_values(&self, values: &[Cell]) -> Option<Vec<KeyValue>> {
        let Key::Columns(named) = &self.key else { return None };
        Some(
            named
                .iter()
                .map(|identity| {
                    let found = self.columns.iter().enumerate().find(|(_, c)| c.identity == *identity);
                    match found {
                        Some((at, column)) => values.get(at).map_or(KeyValue::Blank, |cell| KeyValue::of(column.kind, cell)),
                        None => KeyValue::Blank,
                    }
                })
                .collect(),
        )
    }

    // ------------------------------------------------------------------------------------------------------------ columns

    /// The columns, in the order of each row's values. Their order in the window is [`Column::order`] ([`DataSet::columns_in_window`]).
    pub fn columns(&self) -> &[Column] {
        &self.columns
    }

    /// The columns as the window shows them, left to right.
    pub fn columns_in_window(&self) -> Vec<&Column> {
        let mut shown: Vec<&Column> = self.columns.iter().collect();
        // A stable sort: two columns of one place keep the order of the rows' values.
        shown.sort_by_key(|c| c.order);
        shown
    }

    pub fn column(&self, identity: &str) -> Option<&Column> {
        self.columns.iter().find(|c| &*c.identity == identity)
    }

    fn column_at(&self, identity: &str) -> Result<usize, DataSetError> {
        self.columns
            .iter()
            .position(|c| &*c.identity == identity)
            .ok_or_else(|| DataSetError::NoSuchColumn { set: self.id, column: identity.chars().take(64).collect() })
    }

    /// Changes the column `identity` with `change`, and says whether it is another than it was.
    fn change_column(&mut self, identity: &str, change: impl FnOnce(&mut Column)) -> Result<bool, DataSetError> {
        let at = self.column_at(identity)?;
        let Some(before) = self.columns.get(at) else { return Ok(false) };
        let mut after = before.clone();
        change(&mut after);
        if after == *before {
            return Ok(false);
        }
        if let Some(slot) = Arc::make_mut(&mut self.columns).get_mut(at) {
            *slot = after;
        }
        Ok(true)
    }

    /// Gives the column `identity` another display name, which no other column of the set shows, ignoring case.
    pub fn rename_column(&mut self, identity: &str, display_name: &str) -> Result<bool, DataSetError> {
        let at = self.column_at(identity)?;
        check_text(display_name).map_err(DataSetError::BadColumnName)?;
        let wanted = page_name_key(display_name);
        if self.columns.iter().enumerate().any(|(i, c)| i != at && page_name_key(&c.display_name) == wanted) {
            return Err(DataSetError::ColumnNameTaken(display_name.to_owned()));
        }
        self.change_column(identity, |c| c.display_name = Arc::from(display_name))
    }

    /// Gives the column its identity back as its display name (Reset Name).
    pub fn reset_column_name(&mut self, identity: &str) -> Result<bool, DataSetError> {
        self.rename_column(identity, identity)
    }

    pub fn set_column_visible(&mut self, identity: &str, visible: bool) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.visible = visible)
    }

    pub fn set_column_width(&mut self, identity: &str, width: u32) -> Result<bool, DataSetError> {
        if !(MIN_COLUMN_WIDTH..=MAX_COLUMN_WIDTH).contains(&width) {
            return Err(DataSetError::BadWidth);
        }
        self.change_column(identity, |c| c.width = width)
    }

    pub fn set_column_type(&mut self, identity: &str, kind: ColumnType) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.kind = kind)
    }

    /// The unit of a number or a duration column; `None` for a plain number.
    pub fn set_column_unit(&mut self, identity: &str, unit: Option<&str>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.unit = unit.map(Arc::from))
    }

    /// The currency code of a currency column.
    pub fn set_column_currency(&mut self, identity: &str, currency: Option<&str>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.currency = currency.map(Arc::from))
    }

    /// The calendar of a date column. Calendar 0 is what a column that holds none has, so giving it that one is no change.
    pub fn set_column_calendar(&mut self, identity: &str, calendar: Option<u32>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.calendar = calendar.filter(|code| *code != 0 || c.calendar.is_some()))
    }

    /// The `Hyperlink` mark.
    pub fn set_column_hyperlink(&mut self, identity: &str, hyperlink: bool) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.hyperlink = hyperlink)
    }

    /// The language tag of the column, which is the file's `LangID` and is kept with the attributes of the file ([`Column::raw`]); `None` takes it away.
    pub fn set_column_language(&mut self, identity: &str, tag: Option<&str>) -> Result<bool, DataSetError> {
        self.change_column(identity, |c| c.set_language(tag))
    }

    /// Gives the column another field name, the row a shape linked from now on holds it in, which no other column of the set has, ignoring case (two data sets whose
    /// headings repeat give a shape two fields). The shapes linked already keep their rows: a field is found by its label too.
    pub fn set_column_field_name(&mut self, identity: &str, field_name: &str) -> Result<bool, DataSetError> {
        let at = self.column_at(identity)?;
        let wanted = field_name.to_lowercase();
        if field_name.is_empty() || self.columns.iter().enumerate().any(|(i, c)| i != at && c.field_name.to_lowercase() == wanted) {
            return Err(DataSetError::DuplicateColumn(field_name.chars().take(64).collect()));
        }
        self.change_column(identity, |c| c.field_name = Arc::from(field_name))
    }

    /// The pairs of the last Link Data run of the set.
    pub fn link_rules(&self) -> &[LinkRule] {
        &self.link_rules
    }

    /// Keeps the pairs of a Link Data run: each names a column of the set, at most [`MAX_LINK_RULES`]. → whether they are other pairs than before.
    pub fn set_link_rules(&mut self, rules: Vec<LinkRule>) -> Result<bool, DataSetError> {
        if rules.len() > MAX_LINK_RULES {
            return Err(DataSetError::TooManyRules);
        }
        for rule in &rules {
            self.column_at(&rule.column)?;
        }
        if *self.link_rules == rules {
            return Ok(false);
        }
        self.link_rules = Arc::new(rules);
        Ok(true)
    }

    /// Moves the column to the place `to` in the window, counted from 0, and numbers the places again.
    pub fn move_column(&mut self, identity: &str, to: usize) -> Result<bool, DataSetError> {
        let moved = self.column_at(identity)?;
        let mut order: Vec<usize> = (0..self.columns.len()).collect();
        order.sort_by_key(|&i| self.columns.get(i).map_or(u32::MAX, |c| c.order));
        if to >= order.len() {
            return Err(DataSetError::BadPlace(order.len().saturating_sub(1)));
        }
        let Some(from) = order.iter().position(|&i| i == moved) else { return Ok(false) };
        if from == to {
            return Ok(false);
        }
        order.remove(from);
        order.insert(to, moved);
        let columns = Arc::make_mut(&mut self.columns);
        for (place, &i) in order.iter().enumerate() {
            if let Some(column) = columns.get_mut(i) {
                column.order = u32::try_from(place).unwrap_or(u32::MAX);
            }
        }
        Ok(true)
    }

    // ------------------------------------------------------------------------------------------------------------ rows

    pub fn rows(&self) -> &SharedVec<Arc<Row>> {
        &self.rows
    }

    pub fn row(&self, id: u32) -> Option<&Arc<Row>> {
        self.rows.iter().find(|r| r.id == id)
    }

    /// The id the next row added takes: higher than that of every row the set has ever held.
    pub fn next_row_id(&self) -> u32 {
        self.next_row_id
    }

    /// Adds a row after the others, with the next row id, and gives that id.
    pub fn add_row(&mut self, values: Vec<Cell>) -> Result<u32, DataSetError> {
        if values.len() != self.columns.len() {
            return Err(DataSetError::WrongValueCount);
        }
        if self.rows.len() >= MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        let id = self.next_row_id;
        self.next_row_id = id.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        self.rows.push(Arc::new(Row { id, values: values.into_boxed_slice() }));
        Ok(id)
    }

    /// Takes the row out, with its links, which are gone with it: gives the row and the shapes `(page, shape)` that were linked to it. Its id is not given again.
    pub fn remove_row(&mut self, id: u32) -> Option<RemovedRow> {
        let at = self.rows.iter().position(|r| r.id == id)?;
        let row = self.rows.remove(at)?;
        let linked = self.shapes_of_row(id);
        if !linked.is_empty() {
            let links = Arc::make_mut(&mut self.links);
            for shape in &linked {
                links.remove(shape);
            }
        }
        Some((row, linked))
    }

    /// Puts `rows` in place of every row of the set: what a refresh does with the rows a file holds now. A row keeps the id given, which no other row of `rows` has, and the
    /// next row id stays above every id the set has held. The links to rows that are not among them are taken away, and given back. Nothing changes when this fails.
    pub fn replace_rows(&mut self, rows: Vec<Row>) -> Result<Vec<Link>, DataSetError> {
        if rows.len() > MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        let mut ids = HashSet::with_capacity(rows.len());
        let mut highest = 0_u32;
        for row in &rows {
            if row.values.len() != self.columns.len() {
                return Err(DataSetError::WrongValueCount);
            }
            if !ids.insert(row.id) {
                return Err(DataSetError::DuplicateRow { row: row.id });
            }
            highest = highest.max(row.id);
        }
        let above = highest.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        let gone: Vec<Link> = self.links().filter(|link| !ids.contains(&link.row)).collect();
        if !gone.is_empty() {
            Arc::make_mut(&mut self.links).retain(|_, row| ids.contains(row));
        }
        self.rows = rows.into_iter().map(Arc::new).collect();
        self.next_row_id = self.next_row_id.max(above);
        Ok(gone)
    }

    // ------------------------------------------------------------------------------------------------------------ links

    /// Every link, in the order of the shapes (page, then shape).
    pub fn links(&self) -> impl Iterator<Item = Link> + '_ {
        self.links.iter().map(|(&(page, shape), &row)| Link { row, page, shape })
    }

    pub fn link_count(&self) -> usize {
        self.links.len()
    }

    /// The row the shape is linked to, if it is linked to one.
    pub fn row_of_shape(&self, page: u32, shape: u32) -> Option<u32> {
        self.links.get(&(page, shape)).copied()
    }

    /// The shapes linked to the row, as `(page, shape)`.
    pub fn shapes_of_row(&self, row: u32) -> Vec<(u32, u32)> {
        self.links.iter().filter(|&(_, &r)| r == row).map(|(&at, _)| at).collect()
    }

    /// The shapes of the page `page` that are linked, with their rows, as `(shape, row)` in the order of the shapes.
    pub fn links_on_page(&self, page: u32) -> impl Iterator<Item = (u32, u32)> + '_ {
        self.links.range((page, 0)..=(page, u32::MAX)).map(|(&(_, shape), &row)| (shape, row))
    }

    /// The shapes linked to each row that has one, made in one pass.
    pub fn shapes_by_row(&self) -> HashMap<u32, Vec<(u32, u32)>> {
        let mut by_row: HashMap<u32, Vec<(u32, u32)>> = HashMap::new();
        for (&at, &row) in self.links.iter() {
            by_row.entry(row).or_default().push(at);
        }
        by_row
    }

    /// How many rows have a shape linked to them.
    pub fn linked_row_count(&self) -> usize {
        self.links.values().collect::<HashSet<_>>().len()
    }

    /// Links the shape to the row, in place of the row of this set it was linked to, which it gives. Whether it may take that row's place is the caller's question (the set's
    /// [`Settings::replace_links`]). A read-only data set takes no new link.
    pub fn link(&mut self, row: u32, page: u32, shape: u32) -> Result<Option<u32>, DataSetError> {
        if self.read_only.is_some() {
            return Err(DataSetError::ReadOnly(self.id));
        }
        if self.row(row).is_none() {
            return Err(DataSetError::NoSuchRow { set: self.id, row });
        }
        let before = self.row_of_shape(page, shape);
        if before == Some(row) {
            return Ok(before);
        }
        if self.links.values().filter(|&&r| r == row).count() >= MAX_ROW_LINKS {
            return Err(DataSetError::TooManyLinks);
        }
        Arc::make_mut(&mut self.links).insert((page, shape), row);
        Ok(before)
    }

    /// Takes the shape's link of this set away, and gives the row it was linked to.
    pub fn unlink(&mut self, page: u32, shape: u32) -> Option<u32> {
        if !self.links.contains_key(&(page, shape)) {
            return None;
        }
        Arc::make_mut(&mut self.links).remove(&(page, shape))
    }

    /// Whether a link or a conflict is of a shape `(page, shape)` that `named` picks.
    fn names(&self, named: impl Fn(u32, u32) -> bool) -> bool {
        self.links.keys().any(|&(page, shape)| named(page, shape)) || self.conflicts.iter().any(|c| named(c.page, c.shape))
    }

    // ------------------------------------------------------------------------------------------------------------ conflicts

    pub fn conflicts(&self) -> &[Conflict] {
        &self.conflicts
    }

    pub fn set_conflicts(&mut self, conflicts: Vec<Conflict>) {
        self.conflicts = Arc::new(conflicts);
    }

    /// Takes the conflict of the shape away, if it has one: it has been resolved. → whether it had one.
    pub fn end_conflict(&mut self, page: u32, shape: u32) -> bool {
        let of_shape = |c: &Conflict| c.page == page && c.shape == shape;
        if !self.conflicts.iter().any(of_shape) {
            return false;
        }
        Arc::make_mut(&mut self.conflicts).retain(|c| !of_shape(c));
        true
    }

    // ------------------------------------------------------------------------------------------------------------ memory

    /// What `self` holds that `other`, a later version of the same data set, does not share: what a step of the history that keeps `self` costs. A rough count of bytes.
    pub fn unshared_bytes(&self, other: Option<&DataSet>) -> u64 {
        let shares = |same: bool, bytes: u64| if same { 0 } else { bytes };
        let columns = (self.columns.len() as u64).saturating_mul(size_of::<Column>() as u64 + 64);
        let rows = || {
            self.rows.iter().fold(0_u64, |sum, row| {
                let cells =
                    row.values.iter().fold(0_u64, |s, c| s.saturating_add(size_of::<Cell>() as u64 + c.as_ref().map_or(0, |t| t.len() as u64)));
                sum.saturating_add(size_of::<Row>() as u64 + cells)
            })
        };
        let links = (self.links.len() as u64).saturating_mul(24);
        let conflicts = (self.conflicts.len() as u64).saturating_mul(size_of::<Conflict>() as u64);
        let record =
            self.file.as_ref().map_or(0, |f| (size_of::<FileRecord>() as u64).saturating_add(f.rowset.as_ref().map_or(0, |b| b.len() as u64)));
        let record_shared = other.is_some_and(|o| match (&self.file, &o.file) {
            (Some(a), Some(b)) => Arc::ptr_eq(a, b),
            _ => false,
        });
        let rows_shared = other.is_some_and(|o| self.rows.is_same_list_as(&o.rows));
        shares(other.is_some_and(|o| Arc::ptr_eq(&self.columns, &o.columns)), columns)
            .saturating_add(if rows_shared { 0 } else { rows() })
            .saturating_add(shares(other.is_some_and(|o| Arc::ptr_eq(&self.links, &o.links)), links))
            .saturating_add(shares(other.is_some_and(|o| Arc::ptr_eq(&self.conflicts, &o.conflicts)), conflicts))
            .saturating_add(shares(record_shared, record))
            .saturating_add(size_of::<DataSet>() as u64)
    }
}

/// At least one column, at most the cap, identities and field names there and each once.
fn check_columns(columns: &[Column]) -> Result<(), DataSetError> {
    if columns.is_empty() {
        return Err(DataSetError::NoColumns);
    }
    if columns.len() > MAX_DATA_COLUMNS {
        return Err(DataSetError::TooManyColumns);
    }
    let mut identities = HashSet::with_capacity(columns.len());
    let mut fields = HashSet::with_capacity(columns.len());
    for column in columns {
        if column.identity.is_empty() || !identities.insert(&*column.identity) {
            return Err(DataSetError::DuplicateColumn(column.identity.chars().take(64).collect()));
        }
        if column.field_name.is_empty() || !fields.insert(&*column.field_name) {
            return Err(DataSetError::DuplicateColumn(column.field_name.chars().take(64).collect()));
        }
    }
    Ok(())
}

/// The data sets of a drawing, in the order they were made, with the next id and the window state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataSets {
    sets: Vec<Arc<DataSet>>,
    /// The next id a data set takes, 0 for a drawing that has made none (the first is 1).
    next_id: u32,
    window: WindowState,
    file: Option<Arc<SetsRecord>>,
}

impl DataSets {
    /// The data sets a file's reader makes: no id twice, at most the cap, `next_id` raised past every set's id.
    pub fn from_parts(sets: Vec<DataSet>, next_id: u32, window: WindowState) -> Result<DataSets, DataSetError> {
        if sets.len() > MAX_DATA_SETS {
            return Err(DataSetError::TooManySets);
        }
        let mut ids = HashSet::with_capacity(sets.len());
        let mut highest = 0_u32;
        for set in &sets {
            if !ids.insert(set.id) {
                return Err(DataSetError::DuplicateSet(set.id));
            }
            highest = highest.max(set.id);
        }
        let above = highest.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        Ok(DataSets { next_id: next_id.max(above), sets: sets.into_iter().map(Arc::new).collect(), window, file: None })
    }

    /// What the file holds of the list beside the data sets.
    pub fn file_record(&self) -> Option<&SetsRecord> {
        self.file.as_deref()
    }

    pub fn set_file_record(&mut self, record: Option<SetsRecord>) {
        self.file = record.map(Arc::new);
    }

    pub fn is_empty(&self) -> bool {
        self.sets.is_empty()
    }

    pub fn len(&self) -> usize {
        self.sets.len()
    }

    /// Whether the drawing has never had a data set and holds nothing a file said of a list of them: nothing to save.
    pub fn is_unused(&self) -> bool {
        self.sets.is_empty() && self.next_id <= 1 && self.window == WindowState::default() && self.file.is_none()
    }

    /// The data sets, in the order they were made.
    pub fn iter(&self) -> std::slice::Iter<'_, Arc<DataSet>> {
        self.sets.iter()
    }

    pub fn get(&self, id: u32) -> Option<&Arc<DataSet>> {
        self.sets.iter().find(|s| s.id == id)
    }

    /// The data set `id`, copied first when an older version of the drawing shares it.
    pub fn get_mut(&mut self, id: u32) -> Option<&mut DataSet> {
        self.sets.iter_mut().find(|s| s.id == id).map(Arc::make_mut)
    }

    /// The id the next data set takes (the file's `NextID`).
    pub fn next_id(&self) -> u32 {
        self.next_id.max(1)
    }

    /// A name no data set has, ignoring case: `wanted`, else `wanted (2)`, `wanted (3)` and so on. A long `wanted` is cut to leave room for the number.
    pub fn free_name(&self, wanted: &str) -> String {
        let taken: HashSet<String> = self.sets.iter().map(|s| page_name_key(&s.name)).collect();
        if !taken.contains(&page_name_key(wanted)) {
            return wanted.to_owned();
        }
        let base: String = wanted.chars().take(crate::MAX_NAME_CHARS.saturating_sub(8)).collect();
        // Among as many numbers as there are names taken and one, one is free.
        (2..=taken.len().saturating_add(2))
            .map(|n| format!("{base} ({n})"))
            .find(|name| !taken.contains(&page_name_key(name)))
            .unwrap_or_else(|| format!("{base} ({})", self.next_id()))
    }

    /// Adds a data set made of `new`, with the next id and a name no other has, and gives its id. The window state is not changed. Nothing changes when this fails.
    pub fn add(&mut self, new: NewDataSet) -> Result<u32, DataSetError> {
        let NewDataSet { name, source, mut columns, rows, key, time_refreshed } = new;
        if self.sets.len() >= MAX_DATA_SETS {
            return Err(DataSetError::TooManySets);
        }
        check_text(&name).map_err(DataSetError::BadName)?;
        if columns.len() > MAX_DATA_COLUMNS {
            return Err(DataSetError::TooManyColumns);
        }
        if rows.len() > MAX_DATA_ROWS {
            return Err(DataSetError::TooManyRows);
        }
        for (place, column) in columns.iter_mut().enumerate() {
            column.order = u32::try_from(place).unwrap_or(u32::MAX);
        }
        let id = self.next_id();
        let next = id.checked_add(1).ok_or(DataSetError::IdsExhausted)?;
        let rows = rows
            .into_iter()
            .enumerate()
            .map(|(at, values)| Row { id: u32::try_from(at.saturating_add(1)).unwrap_or(u32::MAX), values: values.into_boxed_slice() })
            .collect();
        let name = Arc::from(self.free_name(&name));
        let settings = Settings { time_refreshed, ..Settings::default() };
        let set = DataSet::new(DataSetParts { id, name, source, columns, rows, next_row_id: 1, key, settings, ..DataSetParts::default() })?;
        self.sets.push(Arc::new(set));
        self.next_id = next;
        Ok(id)
    }

    /// Takes the data set out with its rows, columns, links and conflicts, and gives it. Its id is not given again. When its tab was in front, the tab to its right comes to the front, or the one to
    /// its left when it was the last.
    pub fn remove(&mut self, id: u32) -> Option<Arc<DataSet>> {
        let at = self.sets.iter().position(|s| s.id == id)?;
        if self.window.active == Some(id) {
            let order = self.tab_order();
            let tab = order.iter().position(|&t| t == id);
            let beside = tab.and_then(|t| order.get(t.saturating_add(1)).or_else(|| order.get(t.checked_sub(1)?)));
            self.window.active = beside.copied();
        }
        // The next id stays above the removed set's.
        self.next_id = self.next_id().max(id.saturating_add(1));
        Some(self.sets.remove(at))
    }

    /// Gives the data set another name, which no other has, ignoring case. → whether the name is another.
    pub fn rename(&mut self, id: u32, name: &str) -> Result<bool, DataSetError> {
        if self.get(id).is_none() {
            return Err(DataSetError::NoSuchSet(id));
        }
        check_text(name).map_err(DataSetError::BadName)?;
        let wanted = page_name_key(name);
        if self.sets.iter().any(|s| s.id != id && page_name_key(&s.name) == wanted) {
            return Err(DataSetError::NameTaken(name.to_owned()));
        }
        match self.sets.iter_mut().find(|s| s.id == id) {
            Some(set) if &*set.name != name => {
                Arc::make_mut(set).name = Arc::from(name);
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// Whether a data set holds a link or a conflict of a shape of page `page` that `named` picks.
    pub fn names_shapes(&self, page: u32, named: impl Fn(u32) -> bool) -> bool {
        self.sets.iter().any(|set| set.names(|p, s| p == page && named(s)))
    }

    /// Takes away the links and the conflicts of the shapes of page `page` that `gone` picks, from every data set: a shape that goes keeps no link. → whether there was any.
    pub fn forget_shapes(&mut self, page: u32, gone: impl Fn(u32) -> bool) -> bool {
        self.forget(|p, s| p == page && gone(s))
    }

    /// [`DataSets::forget_shapes`] for every shape of a page that goes.
    pub fn forget_page(&mut self, page: u32) -> bool {
        self.forget(|p, _| p == page)
    }

    /// The shapes of page `page` renumbered by `map` (old `ID` to new) keep their links and conflicts under the new ones (Change Shape). → whether there was any.
    pub fn move_shapes(&mut self, page: u32, map: &HashMap<u32, u32>) -> bool {
        let moved = |p: u32, s: u32| p == page && map.contains_key(&s);
        let mut any = false;
        for set in &mut self.sets {
            if !set.names(moved) {
                continue;
            }
            any = true;
            let set = Arc::make_mut(set);
            let links = Arc::make_mut(&mut set.links);
            let was: Vec<(u32, u32)> = links.iter().filter(|&(&(p, s), _)| moved(p, s)).map(|(&(_, s), &row)| (s, row)).collect();
            // All the old keys go before any new one comes: one shape's new `ID` may be another's old one.
            for &(old, _) in &was {
                links.remove(&(page, old));
            }
            for (old, row) in was {
                if let Some(&new) = map.get(&old) {
                    links.insert((page, new), row);
                }
            }
            if set.conflicts.iter().any(|c| moved(c.page, c.shape)) {
                for conflict in Arc::make_mut(&mut set.conflicts) {
                    if conflict.page == page
                        && let Some(&new) = map.get(&conflict.shape)
                    {
                        conflict.shape = new;
                    }
                }
            }
        }
        any
    }

    /// The shapes of page `to`, a copy of page `from`, are linked to the rows their originals are, except in a data set whose links are not copied (option 16). A row that
    /// links as many shapes as it may takes no more. → whether there was any.
    pub fn copy_page_links(&mut self, from: u32, to: u32) -> bool {
        let mut any = false;
        for set in &mut self.sets {
            if !set.settings.copies_links() || set.links_on_page(from).next().is_none() {
                continue;
            }
            let originals: Vec<(u32, u32)> = set.links_on_page(from).collect();
            let set = Arc::make_mut(set);
            for (shape, row) in originals {
                // A row full already is left as it is, which is no failure of the copy.
                any |= set.link(row, to, shape).is_ok();
            }
        }
        any
    }

    fn forget(&mut self, hit: impl Fn(u32, u32) -> bool + Copy) -> bool {
        let mut any = false;
        for set in &mut self.sets {
            if !set.names(hit) {
                continue;
            }
            any = true;
            let set = Arc::make_mut(set);
            Arc::make_mut(&mut set.links).retain(|&(page, shape), _| !hit(page, shape));
            if set.conflicts.iter().any(|c| hit(c.page, c.shape)) {
                Arc::make_mut(&mut set.conflicts).retain(|c| !hit(c.page, c.shape));
            }
        }
        any
    }

    pub fn window(&self) -> &WindowState {
        &self.window
    }

    pub fn set_window(&mut self, window: WindowState) {
        self.window = window;
    }

    /// The ids of the data sets in the order of the window's tabs: those the window state orders first, the others after them in the order they were made.
    pub fn tab_order(&self) -> Vec<u32> {
        let there: HashSet<u32> = self.sets.iter().map(|s| s.id).collect();
        let mut seen = HashSet::new();
        let ordered = self.window.order.iter().copied().filter(|id| there.contains(id));
        ordered.chain(self.sets.iter().map(|s| s.id)).filter(|id| seen.insert(*id)).collect()
    }

    /// The data set whose tab is in front, if it names one that is there.
    pub fn active(&self) -> Option<u32> {
        self.window.active.filter(|id| self.get(*id).is_some())
    }

    /// The sort the window shows the data set in; `None` for its original order.
    pub fn sort_of(&self, id: u32) -> Option<&Sort> {
        let set = self.get(id)?;
        self.window.sorts.iter().find(|s| s.set == id && set.column(&s.column).is_some())
    }

    /// What `self` holds that `other`, a later version, does not share: what a step of the history that keeps `self` costs.
    pub fn unshared_bytes(&self, other: &DataSets) -> u64 {
        self.sets.iter().fold(0_u64, |sum, set| match other.get(set.id) {
            Some(next) if Arc::ptr_eq(set, next) => sum,
            next => sum.saturating_add(set.unshared_bytes(next.map(Arc::as_ref))),
        })
    }
}
