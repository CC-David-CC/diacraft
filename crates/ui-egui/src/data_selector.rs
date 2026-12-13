//! Custom Import's Data Selector: pages that choose a source, a file, a worksheet or range (or a text file's delimiter and encoding), the columns
//! and rows to keep and the key that tells the rows apart. **Finish** sends one `data.import` with what was chosen and brings up the External Data window.
//!
//! The dialog reads a file only through `data.preview`, so what it shows is what an import would make. Select Columns, Select Rows and Select Custom Range are boxes over the page: they
//! change the choices only at their OK. The grid of a custom range is the sheet as `data.preview` reads it, read only (owner's ruling: DiaCraft has no spreadsheet to drag in).

use std::collections::BTreeSet;

use egui::{
    ComboBox, Context, CornerRadius, Id, Key, Modifiers, Rect, RichText, ScrollArea, Sense, Stroke, StrokeKind, TextEdit, Ui, Vec2, pos2, vec2,
};
use serde_json::{Map, Value, json};

use crate::app::DiacraftApp;
use crate::data_file::{self, FileKind, PathBox, Preview, Seen, Wanted};
use crate::help::ScreenTips as _;
use crate::theme::{self, Tokens, size};

/// The rows Select Rows lists: as many as a data set can hold.
const ALL_ROWS: usize = 16_384;
/// The cells of a custom range's grid: the first thousand rows of the sheet and its columns A to AZ. A range beyond them is typed.
const GRID_ROWS: usize = 1_000;
const GRID_COLUMNS: usize = 52;
/// The size of a cell of the grid, and the width of the column that numbers its rows.
const CELL: Vec2 = vec2(72.0, 20.0);
const ROW_NUMBERS: f32 = 44.0;
/// The height of a row of a check list.
const ROW_H: f32 = 22.0;
/// The most characters of a value a list or a preview shows.
const SHOWN_CHARS: usize = 40;

/// The sources of the first page, in the reference's order with the text file after the workbook: the word the controls are named by, the label, and the kind of file DiaCraft reads for it. The
/// sources DiaCraft does not read are greyed (the owner's rulings).
const SOURCES: [(&str, &str, Option<FileKind>); 7] = [
    ("excel", "Excel workbook", Some(FileKind::Workbook)),
    ("csv", "Text file (CSV)", Some(FileKind::Text)),
    ("access", "Access database", None),
    ("sharepoint", "SharePoint Foundation list", None),
    ("sqlserver", "SQL Server database", None),
    ("odbc", "Other OLEDB or ODBC data source", None),
    ("previous", "Previously created connection", None),
];

/// The tip of a source that is greyed.
const NOT_READ: &str = "Not available in DiaCraft";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Source,
    File,
    Table,
    Choose,
    Key,
}

impl Page {
    fn word(self) -> &'static str {
        match self {
            Page::Source => "source",
            Page::File => "file",
            Page::Table => "table",
            Page::Choose => "choose",
            Page::Key => "key",
        }
    }

    fn back(self) -> Option<Page> {
        match self {
            Page::Source => None,
            Page::File => Some(Page::Source),
            Page::Table => Some(Page::File),
            Page::Choose => Some(Page::Table),
            Page::Key => Some(Page::Choose),
        }
    }
}

/// The delimiter chosen on a text file's page; `Told` while the one the file was read with stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
enum Delimiter {
    #[default]
    Told,
    Comma,
    Semicolon,
    Tab,
    Other,
}

/// The radio buttons of the delimiter: its value, the word its control is named by and its label.
const DELIMITERS: [(Delimiter, &str, &str); 4] = [
    (Delimiter::Comma, "comma", "Comma"),
    (Delimiter::Semicolon, "semicolon", "Semicolon"),
    (Delimiter::Tab, "tab", "Tab"),
    (Delimiter::Other, "other", "Other"),
];

/// The encodings a text file is read in: what `data.import` takes and what the list says.
const ENCODINGS: [(&str, &str); 3] = [("utf-8", "UTF-8"), ("utf-16", "UTF-16"), ("windows-1252", "Windows-1252")];

/// How the person chose the table to be read.
#[derive(Default)]
struct Options {
    /// A workbook's worksheet, named range or range; the first worksheet when there is none.
    selection: Option<String>,
    /// The first row is data and not headings.
    no_headings: bool,
    delimiter: Delimiter,
    other: String,
    encoding: Option<&'static str>,
}

/// What the person left out of the table, and the key.
#[derive(Default)]
struct Picks {
    skipped_columns: BTreeSet<usize>,
    skipped_rows: BTreeSet<usize>,
    /// The key the person set; `None` while the engine's suggestion stands.
    key: Option<KeyPick>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum KeyPick {
    RowOrder,
    /// The columns of the table that together tell the rows apart, by their places.
    Columns(BTreeSet<usize>),
}

/// A box over a page: it changes the choices only at its OK.
enum Boxed {
    /// Which columns are ticked.
    Columns(Vec<bool>),
    /// Which rows are ticked, and the words of those the list shows.
    Rows {
        ticked: Vec<bool>,
        listed: Vec<String>,
    },
    Range(RangeBox),
}

impl Boxed {
    fn word(&self) -> &'static str {
        match self {
            Boxed::Columns(_) => "columns",
            Boxed::Rows { .. } => "rows",
            Boxed::Range(_) => "range",
        }
    }

    fn title(&self) -> &'static str {
        match self {
            Boxed::Columns(_) => "Select Columns",
            Boxed::Rows { .. } => "Select Rows",
            Boxed::Range(_) => "Select Custom Range",
        }
    }
}

/// The box of a custom range.
struct RangeBox {
    /// The range field.
    text: String,
    sheet: String,
    /// The cells of the grid, row by row.
    cells: Vec<Vec<String>>,
    /// The cell a drag started on, as (row, column) from 0.
    anchor: (usize, usize),
}

/// What a frame of the dialog was asked to do.
enum Act {
    Cancel,
    Back,
    Next,
    Finish,
    Source(FileKind),
    PathChanged,
    Browse,
    Choose(usize),
    CustomRange,
    ToggleHeadings,
    Delimiter(Delimiter),
    OtherTyped,
    Encoding(&'static str),
    SelectColumns,
    SelectRows,
    KeyByColumns,
    KeyByOrder,
    ToggleKey(usize),
    BoxOk,
    BoxCancel,
    TickAll(bool),
}

/// The Data Selector.
pub(crate) struct Selector {
    page: Page,
    kind: FileKind,
    file: PathBox,
    options: Options,
    /// What the file said with the path and the options chosen now; `None` until it has been read.
    preview: Option<Preview>,
    picks: Picks,
    /// The headings of the key the engine suggests for the columns and rows kept.
    suggested: Vec<String>,
    boxed: Option<Boxed>,
    message: Option<String>,
    /// Change Data Source of Configure Refresh: the pages that choose a file and its table, and Finish hands the choice to Configure Refresh instead of importing it.
    changing: bool,
}

impl Selector {
    fn new() -> Selector {
        Selector {
            page: Page::Source,
            kind: FileKind::Workbook,
            file: PathBox::default(),
            options: Options::default(),
            preview: None,
            picks: Picks::default(),
            suggested: Vec::new(),
            boxed: None,
            message: None,
            changing: false,
        }
    }

    /// The Data Selector of Change Data Source: on its file page for a file of `kind`, with no key page, which Configure Refresh has.
    pub(crate) fn changing(kind: FileKind) -> Selector {
        Selector { page: Page::File, kind, changing: true, ..Selector::new() }
    }

    /// The Data Selector on its file page with `file`, which Quick Import offers when it fails.
    pub(crate) fn on_file(file: PathBox) -> Selector {
        let kind = FileKind::of_path(&file.path);
        Selector { page: Page::File, kind, file, ..Selector::new() }
    }

    /// Whether a chooser is open.
    pub(crate) fn choosing(&self) -> bool {
        self.file.choosing()
    }

    fn path(&self) -> &str {
        self.file.path.trim()
    }

    fn wanted(&self) -> Wanted {
        match self.kind {
            FileKind::Workbook => Wanted::Workbook,
            FileKind::Text => Wanted::Text,
        }
    }

    /// Another file or another source: nothing chosen of the old one stands.
    fn forget_file(&mut self) {
        self.options = Options::default();
        self.preview = None;
        self.picks = Picks::default();
        self.message = None;
    }

    // ---------------------------------------------------------------------------------------------------------- what is sent

    /// The delimiter `data.import` is given, when the person chose one.
    fn delimiter_word(&self) -> Option<String> {
        match self.options.delimiter {
            Delimiter::Told => None,
            Delimiter::Comma => Some(",".to_owned()),
            Delimiter::Semicolon => Some(";".to_owned()),
            Delimiter::Tab => Some("tab".to_owned()),
            Delimiter::Other => self.options.other.chars().next().map(String::from),
        }
    }

    /// The file and the options of its table, as `data.preview` and `data.import` take them.
    fn file_params(&self) -> Map<String, Value> {
        let mut p = Map::new();
        p.insert("kind".to_owned(), json!(self.kind.word()));
        p.insert("path".to_owned(), json!(self.path()));
        if self.options.no_headings {
            p.insert("headers".to_owned(), json!(false));
        }
        match self.kind {
            FileKind::Workbook => {
                if let Some(selection) = &self.options.selection {
                    p.insert("selection".to_owned(), json!(selection));
                }
            }
            FileKind::Text => {
                if let Some(delimiter) = self.delimiter_word() {
                    p.insert("delimiter".to_owned(), json!(delimiter));
                }
                if let Some(encoding) = self.options.encoding {
                    p.insert("encoding".to_owned(), json!(encoding));
                }
            }
        }
        p
    }

    /// [`Selector::file_params`] with the columns and rows kept, when any is left out.
    fn kept_params(&self) -> Map<String, Value> {
        let mut p = self.file_params();
        let Some(preview) = &self.preview else { return p };
        if !self.picks.skipped_columns.is_empty() {
            let kept: Vec<&String> = self.kept_columns().filter_map(|i| preview.headings.get(i)).collect();
            p.insert("columns".to_owned(), json!(kept));
        }
        if !self.picks.skipped_rows.is_empty() {
            let kept: Vec<usize> = (0..preview.row_count).filter(|i| !self.picks.skipped_rows.contains(i)).map(|i| i.saturating_add(1)).collect();
            p.insert("filter".to_owned(), json!(kept));
        }
        p
    }

    /// The headings of the table as it was read.
    fn headings(&self) -> &[String] {
        self.preview.as_ref().map_or(&[], |p| p.headings.as_slice())
    }

    /// The places of the columns kept.
    fn kept_columns(&self) -> impl Iterator<Item = usize> {
        let count = self.preview.as_ref().map_or(0, |p| p.headings.len());
        (0..count).filter(|i| !self.picks.skipped_columns.contains(i))
    }

    /// What Finish sends to `data.import`. An `Err` says what is still to be chosen.
    fn import_params(&self) -> Result<Value, String> {
        let mut p = self.kept_params();
        match &self.picks.key {
            None => {}
            Some(KeyPick::RowOrder) => {
                p.insert("key".to_owned(), json!("row_order"));
            }
            Some(KeyPick::Columns(columns)) => {
                let names: Vec<&String> =
                    columns.iter().filter(|i| !self.picks.skipped_columns.contains(*i)).filter_map(|&i| self.headings().get(i)).collect();
                if names.is_empty() {
                    return Err("Choose at least one column that tells the rows apart, or use the order of the rows.".to_owned());
                }
                p.insert("key".to_owned(), json!(names));
            }
        }
        Ok(Value::Object(p))
    }

    /// The key as the key page shows it: the person's, or else the engine's suggestion.
    fn key_now(&self) -> KeyPick {
        if let Some(key) = &self.picks.key {
            return key.clone();
        }
        let columns: BTreeSet<usize> = self.suggested.iter().filter_map(|name| self.headings().iter().position(|h| h == name)).collect();
        if columns.is_empty() { KeyPick::RowOrder } else { KeyPick::Columns(columns) }
    }

    // ---------------------------------------------------------------------------------------------------------- reading the file

    /// Reads the file as chosen now. An `Err` is a file that cannot be read at all.
    fn read(&mut self, app: &mut DiacraftApp) -> Result<(), String> {
        let preview = data_file::preview(app, &Value::Object(self.file_params()))?;
        self.message = preview.refusal.clone();
        self.preview = Some(preview);
        Ok(())
    }

    /// The table is read another way: what was left out and the key were of the table as it was read before.
    fn reread(&mut self, app: &mut DiacraftApp) {
        self.picks = Picks::default();
        if let Err(words) = self.read(app) {
            self.message = Some(words);
        }
    }

    /// Whether the table of the page was read and can be imported.
    fn table_read(&self) -> bool {
        self.preview.as_ref().is_some_and(|p| p.refusal.is_none())
    }

    /// Asks the engine which key it suggests for the columns and rows kept.
    fn suggest(&mut self, app: &mut DiacraftApp) {
        match data_file::preview(app, &Value::Object(self.kept_params())) {
            Ok(preview) => self.suggested = preview.key,
            Err(words) => self.message = Some(words),
        }
    }

    // ---------------------------------------------------------------------------------------------------------- the pages

    fn next_enabled(&self) -> bool {
        match self.page {
            Page::Source => true,
            Page::File => !self.path().is_empty(),
            Page::Table => self.table_read() && !self.changing,
            Page::Choose => true,
            Page::Key => false,
        }
    }

    fn finish_enabled(&self) -> bool {
        self.page != Page::Source && !self.path().is_empty()
    }

    fn next(&mut self, app: &mut DiacraftApp) {
        match self.page {
            Page::Source => self.page = Page::File,
            Page::File => match self.read(app) {
                Err(words) => self.message = Some(words),
                // A file the reader refuses whole stays on the page; one it lists tables of goes on, where another table can be chosen.
                Ok(()) if self.preview.as_ref().is_some_and(|p| p.refusal.is_some() && p.choices.is_empty()) => {}
                Ok(()) => self.page = Page::Table,
            },
            Page::Table => {
                self.message = None;
                self.page = Page::Choose;
            }
            Page::Choose => {
                self.message = None;
                self.suggest(app);
                self.page = Page::Key;
            }
            Page::Key => {}
        }
    }

    /// Finish: one `data.import`. → whether the Data Selector is done.
    fn finish(&mut self, app: &mut DiacraftApp) -> bool {
        if self.changing {
            return self.finish_source(app);
        }
        let params = match self.import_params() {
            Ok(params) => params,
            Err(words) => {
                self.message = Some(words);
                return false;
            }
        };
        match app.execute("data.import", &params) {
            Ok(answer) => {
                app.imported_data_file(&self.file);
                app.set_notice(&said_of_import(&answer, self.path()));
                app.show_external_data();
                true
            }
            Err(error) => {
                self.message = Some(data_file::words(&error));
                false
            }
        }
    }

    /// Finish of Change Data Source: the file is read once to see that it can be, and the choice goes to Configure Refresh, which sends it with its OK. → whether the Data Selector is done.
    fn finish_source(&mut self, app: &mut DiacraftApp) -> bool {
        if let Err(words) = self.read(app) {
            self.message = Some(words);
            return false;
        }
        if !self.table_read() {
            return false;
        }
        let selection = self.preview.as_ref().and_then(|p| p.selection.clone());
        app.chose_new_source(Value::Object(self.file_params()), self.path(), selection.as_deref());
        app.imported_data_file(&self.file);
        true
    }

    // ---------------------------------------------------------------------------------------------------------- the boxes

    fn open_columns(&mut self) {
        let Some(preview) = &self.preview else { return };
        let ticked = (0..preview.headings.len()).map(|i| !self.picks.skipped_columns.contains(&i)).collect();
        self.message = None;
        self.boxed = Some(Boxed::Columns(ticked));
    }

    fn open_rows(&mut self, app: &mut DiacraftApp) {
        let mut params = self.file_params();
        params.insert("count".to_owned(), json!(ALL_ROWS));
        match data_file::preview(app, &Value::Object(params)) {
            Ok(preview) => {
                let ticked = (0..preview.row_count).map(|i| !self.picks.skipped_rows.contains(&i)).collect();
                let listed = preview.rows.iter().enumerate().map(|(i, row)| format!("{}.  {}", i.saturating_add(1), cut(&row.join(", ")))).collect();
                self.message = None;
                self.boxed = Some(Boxed::Rows { ticked, listed });
            }
            Err(words) => self.message = Some(words),
        }
    }

    /// The worksheet the grid of a custom range shows: that of the table chosen, else the first.
    fn sheet_now(&self) -> Option<String> {
        let preview = self.preview.as_ref()?;
        let selection = preview.selection.as_deref().unwrap_or_default();
        let chosen = preview.choices.iter().find(|c| c.selection == selection).map(|c| c.sheet.clone());
        let typed = selection.rsplit_once('!').map(|(sheet, _)| sheet.trim_matches('\'').replace("''", "'"));
        chosen.or(typed).or_else(|| preview.choices.iter().find(|c| c.worksheet).map(|c| c.name.clone()))
    }

    fn open_range(&mut self, app: &mut DiacraftApp) {
        let Some(sheet) = self.sheet_now() else { return };
        let mut params = self.file_params();
        params.insert("selection".to_owned(), json!(range_text(&sheet, (0, 0), (GRID_ROWS - 1, GRID_COLUMNS - 1))));
        params.insert("headers".to_owned(), json!(false));
        params.insert("count".to_owned(), json!(GRID_ROWS));
        let cells = match data_file::preview(app, &Value::Object(params)) {
            Ok(preview) => preview.rows,
            Err(words) => {
                self.message = Some(words);
                return;
            }
        };
        self.message = None;
        self.boxed = Some(Boxed::Range(RangeBox { text: String::new(), sheet, cells, anchor: (0, 0) }));
    }

    /// The box's OK: its choices become the page's, or the box says why not and stays.
    fn box_ok(&mut self, app: &mut DiacraftApp) {
        match self.boxed.take() {
            Some(Boxed::Columns(ticked)) => match skipped(&ticked) {
                Some(skipped) => {
                    self.picks.skipped_columns = skipped;
                    self.picks.key = None;
                    self.message = None;
                }
                None => {
                    self.message = Some("Keep at least one column.".to_owned());
                    self.boxed = Some(Boxed::Columns(ticked));
                }
            },
            Some(Boxed::Rows { ticked, listed }) => match skipped(&ticked) {
                Some(skipped) => {
                    self.picks.skipped_rows = skipped;
                    self.message = None;
                }
                None => {
                    self.message = Some("Keep at least one row.".to_owned());
                    self.boxed = Some(Boxed::Rows { ticked, listed });
                }
            },
            Some(Boxed::Range(range)) => self.take_range(app, range),
            None => {}
        }
    }

    /// The range typed or dragged becomes the table, when the workbook has it.
    fn take_range(&mut self, app: &mut DiacraftApp, range: RangeBox) {
        let text = range.text.trim().to_owned();
        if text.is_empty() {
            self.message = Some("Drag over the cells, or type a range such as A1:D20.".to_owned());
            self.boxed = Some(Boxed::Range(range));
            return;
        }
        let mut params = self.file_params();
        params.insert("selection".to_owned(), json!(text));
        match data_file::preview(app, &Value::Object(params)) {
            Ok(preview) if preview.refusal.is_none() => {
                self.options.selection = preview.selection.clone().or(Some(text));
                self.preview = Some(preview);
                self.picks = Picks::default();
                self.message = None;
            }
            Ok(preview) => {
                self.message = preview.refusal;
                self.boxed = Some(Boxed::Range(range));
            }
            Err(words) => {
                self.message = Some(words);
                self.boxed = Some(Boxed::Range(range));
            }
        }
    }

    // ---------------------------------------------------------------------------------------------------------- what a frame asked

    /// Does what the frame asked. → whether the Data Selector is done.
    fn act(&mut self, app: &mut DiacraftApp, ctx: &Context, act: Act) -> bool {
        match act {
            Act::Cancel => return true,
            Act::Finish => return self.finish(app),
            Act::Next => self.next(app),
            Act::Back => {
                if let Some(page) = self.page.back() {
                    self.page = page;
                    self.message = None;
                }
            }
            Act::Source(kind) => {
                if kind != self.kind {
                    self.kind = kind;
                    self.file = PathBox::default();
                    self.forget_file();
                }
            }
            Act::PathChanged => self.forget_file(),
            Act::Browse => {
                let wanted = self.wanted();
                if let Err(words) = app.browse_data_file(ctx, &mut self.file, wanted) {
                    self.message = Some(words);
                }
            }
            other => self.table_act(app, other),
        }
        false
    }

    /// What the worksheet and text pages ask.
    fn table_act(&mut self, app: &mut DiacraftApp, act: Act) {
        match act {
            Act::Choose(n) => {
                if let Some(selection) = self.preview.as_ref().and_then(|p| p.choices.get(n)).map(|c| c.selection.clone()) {
                    self.options.selection = Some(selection);
                    self.reread(app);
                }
            }
            Act::CustomRange => self.open_range(app),
            Act::ToggleHeadings => {
                self.options.no_headings = !self.options.no_headings;
                self.reread(app);
            }
            Act::Delimiter(delimiter) => {
                self.options.delimiter = delimiter;
                self.reread(app);
            }
            Act::OtherTyped => {
                self.options.delimiter = Delimiter::Other;
                self.reread(app);
            }
            Act::Encoding(encoding) => {
                self.options.encoding = Some(encoding);
                self.reread(app);
            }
            other => self.choice_act(app, other),
        }
    }

    /// What the columns and rows page, the key page and the boxes ask.
    fn choice_act(&mut self, app: &mut DiacraftApp, act: Act) {
        match act {
            Act::SelectColumns => self.open_columns(),
            Act::SelectRows => self.open_rows(app),
            Act::KeyByColumns => {
                let columns = match self.key_now() {
                    KeyPick::Columns(columns) => columns,
                    KeyPick::RowOrder => self.kept_columns().take(1).collect(),
                };
                self.picks.key = Some(KeyPick::Columns(columns));
            }
            Act::KeyByOrder => self.picks.key = Some(KeyPick::RowOrder),
            Act::ToggleKey(column) => {
                let mut columns = match self.key_now() {
                    KeyPick::Columns(columns) => columns,
                    KeyPick::RowOrder => BTreeSet::new(),
                };
                if !columns.remove(&column) {
                    columns.insert(column);
                }
                self.picks.key = Some(KeyPick::Columns(columns));
                self.message = None;
            }
            Act::BoxOk => self.box_ok(app),
            Act::BoxCancel => {
                self.boxed = None;
                self.message = None;
            }
            Act::TickAll(on) => {
                if let Some(Boxed::Rows { ticked, .. }) = &mut self.boxed {
                    ticked.iter_mut().for_each(|t| *t = on);
                }
            }
            _ => {}
        }
    }

    /// Escape closes the box, else the dialog. Enter is the box's OK, else Next, else Finish. A list that is open takes the keys itself.
    fn keys(&self, ctx: &Context) -> Vec<Act> {
        let mut acts = Vec::new();
        if egui::Popup::is_any_open(ctx) {
            return acts;
        }
        let in_box = self.boxed.is_some();
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) {
            acts.push(if in_box { Act::BoxCancel } else { Act::Cancel });
        }
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            if in_box {
                acts.push(Act::BoxOk);
            } else if self.next_enabled() {
                acts.push(Act::Next);
            } else if self.finish_enabled() {
                acts.push(Act::Finish);
            }
        }
        acts
    }

    // ---------------------------------------------------------------------------------------------------------- drawing

    fn draw(&mut self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        let t = view.t;
        let title = self.boxed.as_ref().map_or("Data Selector", Boxed::title);
        ui.label(RichText::new(title).font(theme::font(size::TAB + 1.0)).color(t.text));
        ui.add_space(6.0);
        if let Some(boxed) = &mut self.boxed {
            let table = self.preview.as_ref();
            draw_box(ui, view, boxed, table, seen, acts);
        } else {
            match self.page {
                Page::Source => self.source_page(ui, view, seen, acts),
                Page::File => self.file_page(ui, view, seen, acts),
                Page::Table => self.table_page(ui, view, seen, acts),
                Page::Choose => self.choose_page(ui, view, seen, acts),
                Page::Key => self.key_page(ui, view, seen, acts),
            }
        }
        if let Some(message) = &self.message {
            ui.add_space(4.0);
            let said = ui.add(egui::Label::new(RichText::new(message).font(theme::font(size::LABEL)).color(t.notice_text)).wrap());
            seen.push(("data.selector.message".to_owned(), said.rect, true));
        }
        ui.add_space(10.0);
        self.buttons(ui, seen, acts);
    }

    fn buttons(&self, ui: &mut Ui, seen: &mut Seen, acts: &mut Vec<Act>) {
        ui.horizontal_wrapped(|ui| {
            // The dialog's help button and F1 open the topic's section on the dialog.
            crate::widgets::dialog_help(ui, "data_selector", None);
            if self.boxed.is_some() {
                if button(ui, seen, "OK", "data.box.ok", true) {
                    acts.push(Act::BoxOk);
                }
                if button(ui, seen, "Cancel", "data.box.cancel", true) {
                    acts.push(Act::BoxCancel);
                }
                return;
            }
            if button(ui, seen, "Cancel", "data.selector.cancel", true) {
                acts.push(Act::Cancel);
            }
            if button(ui, seen, "< Back", "data.selector.back", self.page.back().is_some()) {
                acts.push(Act::Back);
            }
            if button(ui, seen, "Next >", "data.selector.next", self.next_enabled()) {
                acts.push(Act::Next);
            }
            if button(ui, seen, "Finish", "data.selector.finish", self.finish_enabled()) {
                acts.push(Act::Finish);
            }
        });
    }

    fn source_page(&self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        heading(ui, view.t, "What data do you want to use?");
        for (word, label, kind) in SOURCES {
            let enabled = kind.is_some();
            let radio = ui
                .add_enabled(enabled, egui::RadioButton::new(kind == Some(self.kind), RichText::new(label).font(theme::font(size::LABEL))))
                .disabled_screen_tip(NOT_READ);
            seen.push((format!("data.selector.source.{word}"), radio.rect, enabled));
            if radio.clicked()
                && let Some(kind) = kind
            {
                acts.push(Act::Source(kind));
            }
        }
    }

    fn file_page(&mut self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        let (question, finish) = match (self.kind, self.changing) {
            (FileKind::Workbook, false) => ("What workbook do you want to import?", "Finish imports the first worksheet. Next lets you choose."),
            (FileKind::Text, false) => ("What text file do you want to import?", "Finish imports the file as it is read. Next lets you choose."),
            (FileKind::Workbook, true) => {
                ("What workbook should the data set be read from?", "Finish takes the first worksheet. Next lets you choose.")
            }
            (FileKind::Text, true) => {
                ("What text file should the data set be read from?", "Finish takes the file as it is read. Next lets you choose.")
            }
        };
        let asked = self.file.show(ui, view.t, question, "data.selector", view.recent, seen);
        if asked.changed {
            acts.push(Act::PathChanged);
        }
        if asked.browse {
            acts.push(Act::Browse);
        }
        ui.add_space(4.0);
        ui.label(RichText::new(finish).font(theme::font(size::LABEL)).color(view.t.text_dim));
    }

    fn table_page(&mut self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        match self.kind {
            FileKind::Workbook => self.sheet_page(ui, view, seen, acts),
            FileKind::Text => self.text_page(ui, view, seen, acts),
        }
    }

    fn sheet_page(&self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        heading(ui, view.t, "What worksheet or range do you want to use?");
        let Some(preview) = &self.preview else { return };
        let selection = preview.selection.as_deref().or(self.options.selection.as_deref());
        let height = view.list_h.min(ROW_H * 5.0);
        ScrollArea::vertical().id_salt("data_choices").min_scrolled_height(height).max_height(height).auto_shrink([false, false]).show(ui, |ui| {
            for (n, choice) in preview.choices.iter().enumerate() {
                let row =
                    ui.selectable_label(selection == Some(choice.selection.as_str()), RichText::new(&choice.label).font(theme::font(size::LABEL)));
                seen.push((format!("data.selector.choice.{n}"), row.rect, true));
                if row.clicked() {
                    acts.push(Act::Choose(n));
                }
            }
        });
        if let Some(range) = selection.filter(|s| preview.choices.iter().all(|c| c.selection != *s)) {
            ui.label(RichText::new(format!("Range: {range}")).font(theme::font(size::LABEL)).color(view.t.text));
        }
        ui.add_space(4.0);
        if button(ui, seen, "Select Custom Range...", "data.selector.customRange", !preview.choices.is_empty()) {
            acts.push(Act::CustomRange);
        }
        ui.add_space(4.0);
        self.headings_box(ui, seen, acts);
    }

    fn headings_box(&self, ui: &mut Ui, seen: &mut Seen, acts: &mut Vec<Act>) {
        let mut on = !self.options.no_headings;
        let box_ = ui.checkbox(&mut on, RichText::new("First row of data contains column headings").font(theme::font(size::LABEL)));
        seen.push(("data.selector.headers".to_owned(), box_.rect, true));
        if box_.changed() {
            acts.push(Act::ToggleHeadings);
        }
    }

    /// The delimiter the radio buttons show: the one chosen, else the one the file was read with.
    fn delimiter_shown(&self) -> Delimiter {
        if self.options.delimiter != Delimiter::Told {
            return self.options.delimiter;
        }
        match self.preview.as_ref().and_then(|p| p.delimiter.as_deref()) {
            Some(",") => Delimiter::Comma,
            Some(";") => Delimiter::Semicolon,
            Some("\t") => Delimiter::Tab,
            Some(_) => Delimiter::Other,
            None => Delimiter::Told,
        }
    }

    fn text_page(&mut self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        heading(ui, view.t, "How is the text file laid out?");
        let shown = self.delimiter_shown();
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Delimiter:").font(theme::font(size::LABEL)).color(view.t.text));
            for (delimiter, word, label) in DELIMITERS {
                let radio = ui.radio(shown == delimiter, RichText::new(label).font(theme::font(size::LABEL)));
                seen.push((format!("data.selector.delimiter.{word}"), radio.rect, true));
                if radio.clicked() && shown != delimiter {
                    acts.push(Act::Delimiter(delimiter));
                }
            }
            let typed = ui.add_enabled(
                shown == Delimiter::Other,
                TextEdit::singleline(&mut self.options.other).desired_width(24.0).char_limit(1).font(theme::font(size::LABEL)),
            );
            crate::widgets::name_button(&typed, shown == Delimiter::Other, "Other delimiter");
            seen.push(("data.selector.otherDelimiter".to_owned(), typed.rect, shown == Delimiter::Other));
            if typed.changed() {
                acts.push(Act::OtherTyped);
            }
        });
        self.encoding_row(ui, view, seen, acts);
        self.headings_box(ui, seen, acts);
        ui.add_space(4.0);
        if let Some(preview) = &self.preview {
            preview_table(ui, view, preview, seen);
        }
    }

    fn encoding_row(&self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        let Some(preview) = &self.preview else { return };
        let read = preview.encoding.as_deref().unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            let label = preview.encoding_label.as_deref().unwrap_or("UTF-8");
            ui.label(RichText::new(format!("Encoding: {label}")).font(theme::font(size::LABEL)).color(view.t.text));
            let list = ComboBox::from_id_salt("data_encoding").width(130.0).selected_text(
                RichText::new(ENCODINGS.iter().find(|(word, _)| *word == read).map_or("UTF-8", |&(_, name)| name)).font(theme::font(size::LABEL)),
            );
            let shown = list.show_ui(ui, |ui| {
                for (word, name) in ENCODINGS {
                    if ui.selectable_label(word == read, name).clicked() && word != read {
                        acts.push(Act::Encoding(word));
                    }
                }
            });
            shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::ComboBox, true, "Encoding"));
            seen.push(("data.selector.encoding".to_owned(), shown.response.rect, true));
        });
    }

    fn choose_page(&self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        heading(ui, view.t, "Which columns and rows do you want to import?");
        let Some(preview) = &self.preview else { return };
        let (columns, rows) = (preview.headings.len(), preview.row_count);
        let (columns_kept, rows_kept) =
            (columns.saturating_sub(self.picks.skipped_columns.len()), rows.saturating_sub(self.picks.skipped_rows.len()));
        let words = format!("{columns_kept} of {columns} columns and {rows_kept} of {rows} rows are imported.");
        ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(view.t.text));
        ui.add_space(6.0);
        if button(ui, seen, "Select Columns...", "data.selector.selectColumns", true) {
            acts.push(Act::SelectColumns);
        }
        ui.add_space(4.0);
        if button(ui, seen, "Select Rows...", "data.selector.selectRows", true) {
            acts.push(Act::SelectRows);
        }
    }

    fn key_page(&self, ui: &mut Ui, view: &View<'_>, seen: &mut Seen, acts: &mut Vec<Act>) {
        heading(ui, view.t, "Configure Refresh Unique Identifier");
        let key = self.key_now();
        let by_columns = matches!(key, KeyPick::Columns(_));
        let words = "Rows in my data are uniquely identified by the value(s) in the following column(s)";
        let radio = ui.radio(by_columns, RichText::new(words).font(theme::font(size::LABEL)));
        seen.push(("data.selector.keyColumns".to_owned(), radio.rect, true));
        if radio.clicked() && !by_columns {
            acts.push(Act::KeyByColumns);
        }
        let kept: Vec<usize> = self.kept_columns().collect();
        let headings = self.headings();
        let suggested: BTreeSet<usize> = self.suggested.iter().filter_map(|name| headings.iter().position(|h| h == name)).collect();
        let height = view.list_h.min(ROW_H * 6.0);
        ScrollArea::vertical().id_salt("data_key").min_scrolled_height(height).max_height(height).auto_shrink([false, false]).show(ui, |ui| {
            for (n, &column) in kept.iter().enumerate() {
                let mut on = matches!(&key, KeyPick::Columns(columns) if columns.contains(&column));
                let name = headings.get(column).map_or("", String::as_str);
                let words = if suggested.contains(&column) { format!("{} (Recommended)", cut(name)) } else { cut(name) };
                let box_ = ui.add_enabled(by_columns, egui::Checkbox::new(&mut on, RichText::new(words).font(theme::font(size::LABEL))));
                seen.push((format!("data.selector.key.{n}"), box_.rect, by_columns));
                if box_.changed() {
                    acts.push(Act::ToggleKey(column));
                }
            }
        });
        let words = "Rows in my data do not have a unique identifier. Use the order of the rows to identify changes";
        let radio = ui.radio(!by_columns, RichText::new(words).font(theme::font(size::LABEL)));
        seen.push(("data.selector.keyOrder".to_owned(), radio.rect, true));
        if radio.clicked() && by_columns {
            acts.push(Act::KeyByOrder);
        }
    }

    // ---------------------------------------------------------------------------------------------------------- state

    /// What `ui.inspect` says of the Data Selector.
    fn state(&self) -> Value {
        let preview = self.preview.as_ref();
        let key = match self.key_now() {
            KeyPick::RowOrder => json!("row_order"),
            KeyPick::Columns(columns) => json!(columns.iter().filter_map(|&i| self.headings().get(i)).collect::<Vec<_>>()),
        };
        let range = match &self.boxed {
            Some(Boxed::Range(range)) => Some(range.text.as_str()),
            _ => None,
        };
        let kept = |count: usize, skipped: usize| count.saturating_sub(skipped);
        json!({
            "page": self.page.word(),
            "box": self.boxed.as_ref().map(Boxed::word),
            "kind": if self.kind == FileKind::Workbook { "excel" } else { "csv" },
            "path": self.file.path,
            "choices": preview.map(|p| p.choices.iter().map(|c| &c.name).collect::<Vec<_>>()),
            "selection": preview.and_then(|p| p.selection.as_deref()),
            "headers": !self.options.no_headings,
            "delimiter": preview.and_then(|p| p.delimiter.as_deref()),
            "encoding": preview.and_then(|p| p.encoding.as_deref()),
            "headings": preview.map(|p| &p.headings),
            "columnsKept": preview.map(|p| kept(p.headings.len(), self.picks.skipped_columns.len())),
            "rowsKept": preview.map(|p| kept(p.row_count, self.picks.skipped_rows.len())),
            "key": key,
            "range": range,
            "changing": self.changing,
            "message": self.message,
        })
    }
}

/// What a page is drawn with.
struct View<'a> {
    t: &'a Tokens,
    recent: &'a [String],
    /// The height a list of the dialog may take.
    list_h: f32,
}

/// A line over a page's controls.
fn heading(ui: &mut Ui, t: &Tokens, words: &str) {
    ui.add(egui::Label::new(RichText::new(words).font(theme::font_strong(size::LABEL)).color(t.text)).wrap());
    ui.add_space(4.0);
}

/// A button of the dialog, noted as `name`. → whether it was clicked.
fn button(ui: &mut Ui, seen: &mut Seen, label: &str, name: &str, enabled: bool) -> bool {
    let b = ui.add_enabled(enabled, egui::Button::new(RichText::new(label).font(theme::font(size::LABEL))).min_size(vec2(76.0, 26.0)));
    seen.push((name.to_owned(), b.rect, enabled));
    b.clicked()
}

/// `text` cut to what a list shows, on one line.
fn cut(text: &str) -> String {
    let mut shown: String = text.chars().map(|c| if c.is_control() { ' ' } else { c }).take(SHOWN_CHARS + 1).collect();
    if shown.chars().count() > SHOWN_CHARS {
        shown = shown.chars().take(SHOWN_CHARS - 3).collect();
        shown.push_str("...");
    }
    shown
}

/// The places a check list leaves unticked; `None` when none is ticked.
fn skipped(ticked: &[bool]) -> Option<BTreeSet<usize>> {
    ticked.iter().any(|t| *t).then(|| ticked.iter().enumerate().filter(|(_, t)| !**t).map(|(i, _)| i).collect())
}

/// The first rows of a table under its headings.
fn preview_table(ui: &mut Ui, view: &View<'_>, preview: &Preview, seen: &mut Seen) {
    let height = view.list_h.min(ROW_H * 6.0);
    let out = ScrollArea::both().id_salt("data_preview").min_scrolled_height(height).max_height(height).auto_shrink([false, false]).show(ui, |ui| {
        egui::Grid::new("data_preview_grid").striped(true).spacing(vec2(14.0, 3.0)).show(ui, |ui| {
            for heading in &preview.headings {
                ui.label(RichText::new(cut(heading)).font(theme::font_strong(size::LABEL)).color(view.t.text));
            }
            ui.end_row();
            for row in &preview.rows {
                for value in row {
                    ui.label(RichText::new(cut(value)).font(theme::font(size::LABEL)).color(view.t.text));
                }
                ui.end_row();
            }
        });
    });
    seen.push(("data.selector.preview".to_owned(), out.inner_rect, true));
}

/// The box over a page. `table` is the table as it was read.
fn draw_box(ui: &mut Ui, view: &View<'_>, boxed: &mut Boxed, table: Option<&Preview>, seen: &mut Seen, acts: &mut Vec<Act>) {
    match boxed {
        Boxed::Columns(ticked) => columns_box(ui, view, ticked, table, seen),
        Boxed::Rows { ticked, listed } => rows_box(ui, view, ticked, listed, seen, acts),
        Boxed::Range(range) => range_box(ui, view, range, seen),
    }
}

/// Select Columns: a check list of the columns, each with the first value it holds.
fn columns_box(ui: &mut Ui, view: &View<'_>, ticked: &mut [bool], table: Option<&Preview>, seen: &mut Seen) {
    let height = view.list_h;
    ScrollArea::vertical().id_salt("data_columns").min_scrolled_height(height).max_height(height).auto_shrink([false, false]).show(ui, |ui| {
        for (n, on) in ticked.iter_mut().enumerate() {
            let name = table.and_then(|p| p.headings.get(n)).map_or("", String::as_str);
            let rows = table.map(|p| p.rows.iter()).into_iter().flatten();
            let sample = rows.filter_map(|row| row.get(n)).find(|v| !v.is_empty()).map_or("", String::as_str);
            let words = if sample.is_empty() { cut(name) } else { format!("{}  ({})", cut(name), cut(sample)) };
            let box_ = ui.checkbox(on, RichText::new(words).font(theme::font(size::LABEL)));
            seen.push((format!("data.columns.{n}"), box_.rect, true));
        }
    });
}

/// Select Rows: a check list of the rows, drawn only where it is seen.
fn rows_box(ui: &mut Ui, view: &View<'_>, ticked: &mut [bool], listed: &[String], seen: &mut Seen, acts: &mut Vec<Act>) {
    ui.horizontal(|ui| {
        if button(ui, seen, "Select All", "data.rows.selectAll", true) {
            acts.push(Act::TickAll(true));
        }
        if button(ui, seen, "Clear All", "data.rows.clearAll", true) {
            acts.push(Act::TickAll(false));
        }
    });
    let height = view.list_h;
    let count = listed.len().min(ticked.len());
    ScrollArea::vertical().id_salt("data_rows").min_scrolled_height(height).max_height(height).auto_shrink([false, false]).show_rows(
        ui,
        ROW_H,
        count,
        |ui, range| {
            for n in range {
                let (Some(on), Some(words)) = (ticked.get_mut(n), listed.get(n)) else { break };
                let box_ = ui.checkbox(on, RichText::new(words).font(theme::font(size::LABEL)));
                seen.push((format!("data.rows.{n}"), box_.rect, true));
            }
        },
    );
    if count < ticked.len() {
        let words = format!("The list shows the first {count} of {} rows. The others are imported.", ticked.len());
        ui.label(RichText::new(words).font(theme::font(size::LABEL)).color(view.t.text_dim));
    }
}

/// Select Custom Range: the range field over a read-only grid of the sheet, where dragging over cells fills the field.
fn range_box(ui: &mut Ui, view: &View<'_>, range: &mut RangeBox, seen: &mut Seen) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Range").font(theme::font(size::LABEL)).color(view.t.text));
        let field = ui.add(
            TextEdit::singleline(&mut range.text)
                .hint_text("A1:D20")
                .desired_width(ui.available_width() - 8.0)
                .font(theme::font(size::LABEL))
                .char_limit(512),
        );
        crate::widgets::name_button(&field, true, "Range");
        seen.push(("data.range.field".to_owned(), field.rect, true));
    });
    ui.add_space(4.0);
    range_grid(ui, view, range, seen);
    ui.label(
        RichText::new(format!("Drag over the cells of {}, headings included.", range.sheet)).font(theme::font(size::LABEL)).color(view.t.text_dim),
    );
}

/// The cell of the grid at `at`, as (row, column) from 0, the grid's first cell being under and beside the headers at `origin`.
fn cell_at(origin: egui::Pos2, at: egui::Pos2) -> (usize, usize) {
    let index = |offset: f32, step: f32, count: usize| ((offset / step).floor().max(0.0) as usize).min(count - 1);
    (index(at.y - origin.y - CELL.y, CELL.y, GRID_ROWS), index(at.x - origin.x - ROW_NUMBERS, CELL.x, GRID_COLUMNS))
}

/// A click or a drag over the grid: it fills the range field.
fn point_at_grid(ui: &Ui, response: &egui::Response, origin: egui::Pos2, range: &mut RangeBox) {
    let Some(at) = response.interact_pointer_pos() else { return };
    if response.drag_started() {
        let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(at);
        range.anchor = cell_at(origin, from);
    } else if response.clicked() {
        range.anchor = cell_at(origin, at);
    }
    if response.dragged() || response.drag_stopped() || response.clicked() {
        range.text = range_text(&range.sheet, range.anchor, cell_at(origin, at));
    }
}

fn range_grid(ui: &mut Ui, view: &View<'_>, range: &mut RangeBox, seen: &mut Seen) {
    let whole = vec2(ROW_NUMBERS + CELL.x * GRID_COLUMNS as f32, CELL.y * (GRID_ROWS as f32 + 1.0));
    let height = view.list_h.max(CELL.y * 6.0);
    let area = ScrollArea::both().id_salt("data_range").min_scrolled_height(height).max_height(height).auto_shrink([false, false]);
    let out = area.show_viewport(ui, |ui, viewport| {
        let (rect, response) = ui.allocate_exact_size(whole, Sense::click_and_drag());
        let origin = rect.min;
        point_at_grid(ui, &response, origin, range);
        draw_cells(ui, view.t, range, origin, viewport, seen);
    });
    seen.push(("data.range.grid".to_owned(), out.inner_rect, true));
}

/// The cells of the grid that are in view, with the letters over the columns and the numbers beside the rows.
fn draw_cells(ui: &Ui, t: &Tokens, range: &RangeBox, origin: egui::Pos2, viewport: Rect, seen: &mut Seen) {
    let span = |from: f32, to: f32, step: f32, count: usize| {
        let first = (from / step).floor().max(0.0) as usize;
        let last = ((to / step).ceil().max(0.0) as usize).min(count);
        first.min(count)..last
    };
    let rows = span(viewport.min.y - CELL.y, viewport.max.y, CELL.y, GRID_ROWS);
    let columns = span(viewport.min.x - ROW_NUMBERS, viewport.max.x, CELL.x, GRID_COLUMNS);
    let chosen = chosen_cells(&range.sheet, &range.text);
    let painter = ui.painter();
    let font = theme::font(size::LABEL);
    for column in columns.clone() {
        let at = pos2(origin.x + ROW_NUMBERS + CELL.x * column as f32, origin.y);
        painter.text(at + vec2(CELL.x / 2.0, CELL.y / 2.0), egui::Align2::CENTER_CENTER, letters(column), font.clone(), t.text_dim);
    }
    for row in rows {
        let y = origin.y + CELL.y * (row as f32 + 1.0);
        painter.text(pos2(origin.x + ROW_NUMBERS - 6.0, y + CELL.y / 2.0), egui::Align2::RIGHT_CENTER, row + 1, font.clone(), t.text_dim);
        for column in columns.clone() {
            let cell = Rect::from_min_size(pos2(origin.x + ROW_NUMBERS + CELL.x * column as f32, y), CELL);
            let within = chosen.is_some_and(|((r0, c0), (r1, c1))| (r0..=r1).contains(&row) && (c0..=c1).contains(&column));
            if within {
                painter.rect_filled(cell, CornerRadius::ZERO, t.accent_soft);
            }
            painter.rect_stroke(cell, CornerRadius::ZERO, Stroke::new(0.5, t.group_divider), StrokeKind::Inside);
            let value = range.cells.get(row).and_then(|r| r.get(column)).map_or("", String::as_str);
            if !value.is_empty() {
                let text: String = value.chars().map(|c| if c.is_control() { ' ' } else { c }).take(12).collect();
                painter.with_clip_rect(cell.intersect(ui.clip_rect())).text(
                    cell.left_center() + vec2(4.0, 0.0),
                    egui::Align2::LEFT_CENTER,
                    text,
                    font.clone(),
                    t.text,
                );
            }
            if ui.clip_rect().contains_rect(cell) {
                seen.push((format!("data.range.cell.{}{}", letters(column), row + 1), cell, true));
            }
        }
    }
}

/// The cells the range field names, when it names cells of the grid's sheet as the grid writes them.
fn chosen_cells(sheet: &str, text: &str) -> Option<((usize, usize), (usize, usize))> {
    let cells = text.strip_prefix(&format!("{}!", quoted(sheet)))?;
    let (first, last) = cells.split_once(':')?;
    Some((address(first)?, address(last)?))
}

/// `B3` as (row, column) from 0.
fn address(text: &str) -> Option<(usize, usize)> {
    let split = text.find(|c: char| c.is_ascii_digit())?;
    let (letters, digits) = text.split_at(split);
    if letters.is_empty() || !letters.bytes().all(|b| b.is_ascii_uppercase()) || letters.len() > 3 {
        return None;
    }
    let column = letters.bytes().fold(0usize, |n, b| n * 26 + usize::from(b - b'A' + 1));
    let row: usize = digits.parse().ok()?;
    Some((row.checked_sub(1)?, column.checked_sub(1)?))
}

/// The letters of the column `column` counted from 0: `A`, `Z`, `AA`.
fn letters(column: usize) -> String {
    let mut left = column.saturating_add(1);
    let mut backwards = Vec::new();
    while left > 0 {
        let digit = (left - 1) % 26;
        // `digit` is under 26.
        backwards.push(char::from(b'A' + u8::try_from(digit).unwrap_or(0)));
        left = (left - 1) / 26;
    }
    backwards.into_iter().rev().collect()
}

/// A sheet's name as a range writes it: in single quotes when it holds more than ASCII letters, digits and `_`.
fn quoted(sheet: &str) -> String {
    let plain = !sheet.is_empty() && sheet.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if plain { sheet.to_owned() } else { format!("'{}'", sheet.replace('\'', "''")) }
}

/// The range between the cells `a` and `b` of `sheet`, (row, column) from 0, as `data.import` takes it: `Sheet1!A1:D20`.
fn range_text(sheet: &str, a: (usize, usize), b: (usize, usize)) -> String {
    let corner = |row: usize, column: usize| format!("{}{}", letters(column), row.saturating_add(1));
    format!("{}!{}:{}", quoted(sheet), corner(a.0.min(b.0), a.1.min(b.1)), corner(a.0.max(b.0), a.1.max(b.1)))
}

/// What the status bar says after an import: how many rows came, and the notes of the engine.
pub(crate) fn said_of_import(answer: &Value, path: &str) -> String {
    let rows = answer["sets"][0]["rows"].as_u64().unwrap_or(0);
    let mut said = format!("Imported {rows} {} from {}.", if rows == 1 { "row" } else { "rows" }, data_file::name_of(path));
    for note in answer["notes"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        said.push(' ');
        said.push_str(note);
        said.push('.');
    }
    said
}

impl DiacraftApp {
    /// Opens the Data Selector on its first page.
    pub(crate) fn open_data_selector(&mut self) {
        self.ui.data.quick = None;
        self.ui.data.selector = Some(Box::new(Selector::new()));
    }

    /// Closes the Data Selector without importing.
    pub(crate) fn close_data_selector(&mut self) {
        self.ui.data.selector = None;
    }

    /// What `ui.inspect` says of the Data Selector (`null` while it is closed).
    pub(crate) fn data_selector_state(&self) -> Value {
        self.ui.data.selector.as_ref().map_or(Value::Null, |s| s.state())
    }

    pub(crate) fn data_selector_dialog(&mut self, ctx: &Context, t: Tokens) {
        let Some(mut selector) = self.ui.data.selector.take() else { return };
        match selector.file.poll() {
            Ok(true) => selector.forget_file(),
            Ok(false) => {}
            Err(words) => selector.message = Some(words),
        }
        let recent = self.ui.data.recent.offered(selector.wanted());
        let screen = ctx.content_rect();
        let width = (screen.width() - 60.0).clamp(300.0, 500.0);
        let list_h = (screen.height() - 340.0).clamp(80.0, 220.0);
        let mut seen: Seen = Vec::new();
        let mut acts = Vec::new();
        let modal = egui::Modal::new(Id::unique("data_selector_dialog")).backdrop_color(t.scrim).frame(Self::card_frame(&t)).show(ctx, |ui| {
            ui.set_width(width);
            selector.draw(ui, &View { t: &t, recent: &recent, list_h }, &mut seen, &mut acts);
        });
        crate::ask::keep_centred(ctx, modal.response.rect);
        seen.push(("data.selector.dialog".to_owned(), modal.response.rect, true));
        for (name, rect, enabled) in seen {
            self.note(name, rect, enabled);
        }
        acts.extend(selector.keys(ctx));
        for act in acts {
            if selector.act(self, ctx, act) {
                return;
            }
        }
        self.ui.data.selector = Some(selector);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_between_two_cells_is_written_with_its_sheet() {
        assert_eq!(range_text("Data", (0, 0), (2, 1)), "Data!A1:B3");
        assert_eq!(range_text("Data", (2, 1), (0, 0)), "Data!A1:B3", "dragged backwards");
        assert_eq!(range_text("My Sheet", (0, 25), (0, 26)), "'My Sheet'!Z1:AA1");
        assert_eq!(range_text("It's", (0, 0), (0, 0)), "'It''s'!A1:A1");
    }

    #[test]
    fn the_cells_of_a_range_are_read_back() {
        assert_eq!(chosen_cells("Data", "Data!A1:B3"), Some(((0, 0), (2, 1))));
        assert_eq!(chosen_cells("My Sheet", "'My Sheet'!AA10:AB11"), Some(((9, 26), (10, 27))));
        for no in ["A1:B3", "Other!A1:B3", "Data!A0:B1", "Data!1:2", "Data!ABCD1:B2", ""] {
            assert_eq!(chosen_cells("Data", no), None, "{no}");
        }
    }

    #[test]
    fn a_pointer_outside_the_grid_names_its_nearest_cell() {
        let origin = pos2(10.0, 10.0);
        assert_eq!(cell_at(origin, pos2(0.0, 0.0)), (0, 0));
        assert_eq!(cell_at(origin, pos2(1e9, 1e9)), (GRID_ROWS - 1, GRID_COLUMNS - 1));
        assert_eq!(cell_at(origin, pos2(origin.x + ROW_NUMBERS + CELL.x * 1.5, origin.y + CELL.y * 3.5)), (2, 1));
    }

    #[test]
    fn a_list_of_ticks_gives_the_places_left_out() {
        assert_eq!(skipped(&[true, false, true]), Some(BTreeSet::from([1])));
        assert_eq!(skipped(&[false, false]), None);
        assert_eq!(skipped(&[]), None);
    }
}

#[cfg(kani)]
mod kani_proofs {
    //! The cell of the custom range's grid under the pointer (`cell_at`) and a cell's address as the range field writes and reads it
    //! (`letters`, `address`). Harnesses: `any_pointer_names_a_cell_of_the_grid`, `a_press_inside_a_drawn_row_names_that_row`, `a_press_inside_a_drawn_column_names_that_column`,
    //! `a_column_of_one_letter_is_read_back_from_its_address`, and `address_reads_every_ascii_text_of_two_characters` (to six). A text of one character is no cell by reading
    //! (a letter alone has no digit, a digit alone no letter).
    //!
    //! **Not proved here:** `skipped` (`None` exactly when nothing is ticked: one `any`, then `then`, which holds by reading; its unit test holds it); `chosen_cells` and `range_text`
    //! (`format!` and texts); `address` of texts with characters past ASCII (none is a digit or a capital letter, so such a text gives `None` by reading). Out of reach: the
    //! round trip of the columns of two letters (26 to 701) and of three letters up to `XFD` (702 to 16,383): CBMC ran out of memory on both, also with the loops unwound only
    //! once past the text (the `Vec` of letters that `letters` collects into a `String`).
    use super::*;

    /// A whole or half point within 32,768 points of the screen's origin, where the grid's scrolled area may put its corner (the grid is 3,788 by 20,020 points): every sum and
    /// difference of the presses below is then exact.
    fn half_point() -> f32 {
        let halves: i32 = kani::any();
        kani::assume((-65_536..=65_536).contains(&halves));
        halves as f32 / 2.0
    }

    /// `cell_at` for a pointer and a corner of the grid at **any** point an `f32` holds, NaN and both infinities included: always a cell of the grid. Kani fails a NaN made from
    /// two infinities of one sign (the pointer's less the corner's), which Rust makes and `cell_at` then takes as it takes any NaN: a pointer at no number stands for it.
    #[kani::proof]
    fn any_pointer_names_a_cell_of_the_grid() {
        let origin = pos2(kani::any(), kani::any());
        let at = pos2(kani::any(), kani::any());
        kani::assume(!(at.x.is_infinite() & (at.x == origin.x)) & !(at.y.is_infinite() & (at.y == origin.y)));
        let (row, column) = cell_at(origin, at);
        assert!(row < GRID_ROWS);
        assert!(column < GRID_COLUMNS);
        kani::cover!(at.y.is_nan() & at.x.is_nan(), "a pointer at no number");
        kani::cover!((row == GRID_ROWS - 1) & (column == GRID_COLUMNS - 1), "the last cell");
        kani::cover!((row == 0) & (column == 0) & (at.y > origin.y + CELL.y), "the first cell under its heading");
    }

    /// `cell_at` for a press at **every** whole point inside a row's cell as `draw_cells` draws it, the grid's corner at any half point within 32,768 points: it names that row.
    /// The columns have a harness of their own, with the rows fixed.
    #[kani::proof]
    fn a_press_inside_a_drawn_row_names_that_row() {
        let row: usize = kani::any();
        kani::assume(row < GRID_ROWS);
        let down: u8 = kani::any();
        kani::assume(f32::from(down) < CELL.y);
        let origin = pos2(0.0, half_point());
        let top = origin.y + CELL.y * (row as f32 + 1.0);
        let (got, column) = cell_at(origin, pos2(ROW_NUMBERS, top + f32::from(down)));
        assert!(got == row);
        assert!(column == 0);
        kani::cover!(row == GRID_ROWS - 1, "the last row");
        kani::cover!(f32::from(down) == CELL.y - 1.0, "the last whole point of a row");
    }

    /// `cell_at` for a press at **every** whole point inside a column's cell as `draw_cells` draws it, the grid's corner at any half point within 32,768 points: it names that
    /// column.
    #[kani::proof]
    fn a_press_inside_a_drawn_column_names_that_column() {
        let column: usize = kani::any();
        kani::assume(column < GRID_COLUMNS);
        let across: u8 = kani::any();
        kani::assume(f32::from(across) < CELL.x);
        let origin = pos2(half_point(), 0.0);
        let left = origin.x + ROW_NUMBERS + CELL.x * column as f32;
        let (row, got) = cell_at(origin, pos2(left + f32::from(across), CELL.y));
        assert!(got == column);
        assert!(row == 0);
        kani::cover!(column == GRID_COLUMNS - 1, "the last column");
        kani::cover!(f32::from(across) == CELL.x - 1.0, "the last whole point of a column");
    }

    /// `address` of `letters(column)` and `1`, for **every** column of this many letters: the first row of that column. Each harness has its loops unwound once more than
    /// its text has characters (at 6, CBMC ran out of memory). Of one letter only: two and three letters ran out of memory also so (see the module notes).
    macro_rules! round_trips {
        ($($name:ident: $from:literal .. $to:literal, unwind $unwind:tt),* $(,)?) => {
            $(
                #[kani::proof]
                #[kani::unwind($unwind)]
                fn $name() {
                    let column: usize = kani::any();
                    kani::assume(($from..$to).contains(&column));
                    let mut text = letters(column);
                    text.push('1');
                    assert!(address(&text) == Some((0, column)));
                    kani::cover!(column == $to - 1, "the last column of this many letters");
                }
            )*
        };
    }

    round_trips! {
        a_column_of_one_letter_is_read_back_from_its_address: 0..26, unwind 3,
    }

    /// What `address` should make of `text`, worked byte by byte: one to three capital letters, then only digits, whose value is 1 or more.
    fn address_by_bytes(text: &[u8]) -> Option<(usize, usize)> {
        let split = text.iter().position(u8::is_ascii_digit)?;
        let (letters, digits) = text.split_at(split);
        if letters.is_empty() || letters.len() > 3 || !letters.iter().all(u8::is_ascii_uppercase) || !digits.iter().all(u8::is_ascii_digit) {
            return None;
        }
        let column = letters.iter().fold(0usize, |n, &b| n * 26 + usize::from(b - b'A' + 1));
        let row = digits.iter().fold(0usize, |n, &b| n * 10 + usize::from(b - b'0'));
        Some((row.checked_sub(1)?, column - 1))
    }

    /// `address` for **every** ASCII text of this many characters: it never panics, and it reads a cell exactly when the text is one to three capital letters and then digits
    /// of a value of 1 or more (so `A0`, `a1`, `ABCD1`, `A1B` and `A+1` are none), the column below 18,278 (`ZZZ`). One harness for each length.
    macro_rules! texts {
        ($($name:ident: $n:literal),* $(,)?) => {
            $(
                #[kani::proof]
                #[kani::unwind(9)]
                fn $name() {
                    let bytes: [u8; $n] = kani::any();
                    kani::assume(bytes.is_ascii());
                    let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
                    let got = address(&text);
                    assert!(got == address_by_bytes(&bytes));
                    if let Some((_, column)) = got {
                        assert!(column < 18_278);
                    }
                    kani::cover!(got.is_some(), "a cell");
                    kani::cover!(got.is_none(), "no cell");
                }
            )*
        };
    }

    texts! {
        address_reads_every_ascii_text_of_two_characters: 2,
        address_reads_every_ascii_text_of_three_characters: 3,
        address_reads_every_ascii_text_of_four_characters: 4,
        address_reads_every_ascii_text_of_five_characters: 5,
        address_reads_every_ascii_text_of_six_characters: 6,
    }
}
