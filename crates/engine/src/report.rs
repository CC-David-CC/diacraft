//! Shape reports (0.2.6): a report reads the shapes of a page of one class and lists their text and Shape Data, and can place
//! the list on the page as a table. The commands are `report.list` and `report.run` (`cmd/report.rs`); a drop of a report master runs its
//! report and places nothing else (`cmd/shape.rs`); the window's Review > Shape Reports opens the Reports dialog over the same
//! commands.
//!
//! * [`defs`]: the ten definitions, provisional: Inventory first, then the nine of 0.2.6.
//! * [`scan`]: one bounded scan of a page.
//! * [`inventory`]: the rules of Inventory, which counts the shapes of a page by the name of their master (
//!   0.2.7, part E).
//! * [`table`]: the table a run places.
//! * [`export`]: the report written to a CSV file, by `report.export` (0.2.7).
//!
//! What is not built: definitions a person makes, changes, removes or browses for, a report written to a workbook, a web page or XML,
//! and subtotals, grouping and sorting a person chooses.

mod defs;
mod export;
mod inventory;
mod scan;
mod table;

pub use defs::{
    ASSET_REPORT, Column, DOOR_SCHEDULE, EQUIPMENT_LIST, INSTRUMENT_LIST, INVENTORY, MOVE_REPORT, Match, PIPELINE_LIST, REPORTS, Report, Rows,
    SPACE_REPORT, Section, Source, VALVE_LIST, WINDOW_SCHEDULE, find,
};
pub use export::{
    Exported, Limits, MAX_EXPORT_BYTES, MAX_EXPORT_PAGE_SHAPES, MAX_EXPORT_RECORDS, MAX_EXPORT_SHAPES, PAGE_HEADING, Scope, export,
    nothing_matched as nothing_exported,
};
pub use inventory::{NO_MASTER_NAME, Tally, counts, kind_name, kinds_note, name_order};
pub use scan::{
    MAX_CELL_CHARS, MAX_REPORT_COLUMNS, MAX_REPORT_ROWS, MAX_REPORT_SHAPES, REPORT_ROW, Scanned, nothing_matched, plain, plain_whole, scan,
};
pub use table::{CHAR_IN, FONT_PT, LINE_IN, Layout, MARGIN_IN, MAX_COLUMN_IN, MAX_LINES, MIN_COLUMN_IN, Placed, layout, place};
