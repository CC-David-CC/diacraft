//! Refresh of linked data: `data.refresh`, `data.configure_refresh`, `data.refresh_status`, `data.conflicts` and `data.resolve`. The rules are
//! part E and `docs/editing-commands.md`, "Refreshing data". What the file's rows are to the set's is [`crate::data_refresh`],
//! the writes to the drawing [`crate::draw::data_refresh`].
//!
//! **A file is read only with the person's yes**: one they picked in this session (an import, Change Data Source), or one a call says they said yes to (`trust`).
//! No command opens a dialog: a data set whose file may not be read yet answers `needs_trust`, and nothing of it is read.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use diacraft_data::Encoding;
use diacraft_doc::data_sets::{Conflict, ConflictKind, DataSet, Key, MAX_DATA_COLUMNS, MAX_DATA_SETS, Source};
use serde_json::{Map, Value, json};

use super::data_link::{
    data_set, file_problem, file_request, has_data_set, headings_in, no_set, notes, refused, set_answer, the_document, time_text,
};
use super::data_linking::refuse_locked;
use super::params::{optional_bool, optional_whole};
use super::{CommandSpec, optional_text, required_text, required_u32};
use crate::data_import::{self, Input, KeyChoice, Problem, Request, Reread};
use crate::data_refresh::{self, Matched, RowsByKey};
use crate::draw::data_linking::Decorated;
use crate::draw::data_refresh as drawn;
use crate::draw::page_index::{self, InUse, KeptPageIndex};
use crate::draw::protect;
use crate::error::{Result, bad, failed, shown};
use crate::{Session, find_command};

// The names of the undo steps, in the build's own words until a census reads them.
const REFRESH_STEP: &str = "Refresh Data";
/// What Undo offers after Change Data Source, and so after any change `data.configure_refresh` makes (census, read 2026-12-11).
const CONFIGURE_STEP: &str = "Configure Data Refresh";
const RESOLVE_STEP: &str = "Resolve Conflict";
/// What Undo offers after Keep Shape: the conflict is deleted (census ask 3, read 2026-12-11). The other actions keep the project's own words until a census reads them.
const KEEP_STEP: &str = "Delete Conflict";

/// The longest interval of an automatic refresh, in minutes: a day, where the dialog's spinner ends.
const MAX_INTERVAL: u32 = 1_440;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "data.refresh",
            "Refresh Data",
            ["Data", "External Data"],
            None,
            "sets: array of 1 to 64 whole numbers, optional, the ids of the data sets to refresh, in this order (default: every data set Refresh Data lists, in the order of their tabs); \
             trust: true or array of whole numbers, optional, the person said to read the files, true for every data set of the call or the ids of those they said yes to; \
             bytes: text, optional, the file's bytes in base64, read instead of the file, with exactly one id in sets; \
             autolink: true or false, optional, also link the rows the refresh adds to shapes that have no row of the set, by the pairs of its last Link Data run (Autolink After Refresh); \
             page: whole number, optional, with autolink the id of the page whose shapes it looks at (default: the first page that is not a background). \
             A file the person did not pick in this session is read only with trust. A row is matched by the set's key: a field with DataLinked 1 takes the new value, one a person typed over \
             only when the set overwrites, and a field GUARD holds never. A shape on a locked layer is written like any other. One undo step called Refresh Data, none when no data set is read. \
             Answers {changed, results, sets}: results lists {set, name, status} for each, where status is completed (with rows, added, removed, shapes, conflicts, and linked, needs_rules and notes when they apply), \
             needs_trust (with path), needs_file, failed or skipped (with reason)",
            has_data_set,
            refresh
        ),
        cmd!(
            "data.configure_refresh",
            "Configure Refresh",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             interval: whole number, optional, refresh every this many minutes, 1 to 1440, or 0 for never; \
             overwrite: true or false, optional, whether a refresh also writes the fields a person typed over (Overwrite user changes to shape data); \
             key: text or array of texts, optional, row_order, or the identities of the columns that together tell the rows apart; \
             source: object, optional, another file for the same data set (Change Data Source), {kind, path or bytes, selection, headers, delimiter, encoding} as data.import takes them. \
             The columns are matched by their identity and the file is not applied until the next data.refresh. \
             Give set and at least one other. One undo step called Configure Data Refresh, none when nothing changes. Answers {changed, sets}",
            has_data_set,
            configure
        ),
        cmd!(
            query "data.refresh_status",
            "Data Refresh Status",
            ["Data", "External Data"],
            None,
            "none",
            has_data_set,
            status
        ),
        cmd!(
            query "data.conflicts",
            "Refresh Conflicts",
            ["Data", "External Data"],
            None,
            "set: whole number, optional, the id of a data set (default: every data set). \
             Changes nothing. Answers {conflicts} of {set, set_name, page, page_name, shape, shape_name, row, kind, rows}: the names are those the Refresh Conflicts list shows (a shape with no name is Sheet.<id>), \
             kind is deleted_row for a shape whose row is gone and repeated_row for one whose row has the key of another row, and rows are the ids of the rows it could be linked to. \
             Lists at most 4096 conflicts and 256 rows for each: conflict_count is how many there are, left_out how many are not listed, and a conflict with more rows has rows_left_out, how many more",
            has_data_set,
            conflicts
        ),
        cmd!(
            "data.resolve",
            "Resolve Conflict",
            ["Data", "External Data"],
            None,
            "set: whole number, the id of a data set as data.sets lists it; \
             action: text, delete (delete the shape) or keep (keep it with its values and no link) for a shape whose row is gone, row (link it to the row given) or ignore_all (unlink every shape in conflict of two rows with one key) for the other; \
             shape: whole number, optional, the shape in conflict, left out for delete and keep means every shape of the set whose row is gone; \
             page: whole number, optional, the id of the page of the shape (default: the page where the set has a conflict of that shape); \
             row: whole number, optional, with action row the id of the row to link the shape to, one of those data.conflicts lists. \
             One undo step, called Delete Conflict for keep and Resolve Conflict for the others. Answers {changed, resolved, conflicts, sets}, where resolved lists {page, shape} and conflicts counts those left in the set",
            has_data_set,
            resolve
        ),
    ]
}

// ------------------------------------------------------------------------------------------------------------ data.refresh

/// Whose files a call says the person said yes to.
enum Trust {
    None,
    All,
    Of(HashSet<u32>),
}

impl Trust {
    fn gives(&self, set: u32) -> bool {
        match self {
            Trust::None => false,
            Trust::All => true,
            Trust::Of(ids) => ids.contains(&set),
        }
    }
}

/// The ids of `value`: an array of data set ids, each once, in the order given.
fn set_list(value: &Value, key: &str, cmd: &str) -> Result<Vec<u32>> {
    let wrong = || bad(cmd, format!("`{key}` must be an array of 1 to {MAX_DATA_SETS} data set ids"));
    let Value::Array(items) = value else { return Err(wrong()) };
    if items.is_empty() || items.len() > MAX_DATA_SETS {
        return Err(wrong());
    }
    let mut seen = HashSet::new();
    let mut ids = Vec::with_capacity(items.len());
    for item in items {
        let id = item.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(wrong)?;
        if seen.insert(id) {
            ids.push(id);
        }
    }
    Ok(ids)
}

fn trust_of(p: &Value, cmd: &str) -> Result<Trust> {
    match p.get("trust") {
        None | Some(Value::Null | Value::Bool(false)) => Ok(Trust::None),
        Some(Value::Bool(true)) => Ok(Trust::All),
        Some(value @ Value::Array(_)) => Ok(Trust::Of(set_list(value, "trust", cmd)?.into_iter().collect())),
        Some(_) => Err(bad(cmd, "`trust` must be true or an array of data set ids")),
    }
}

/// Whether a path can be read again: a web program holds no path, only a file's name, and a drawing from another computer may hold one that is no path here.
fn can_read(path: &str) -> bool {
    !crate::memfs::active() && Path::new(path).is_absolute()
}

/// What one data set got from its file.
enum Outcome {
    /// The rows to put in it, and what to tell.
    Read(Matched, Vec<String>),
    NeedsTrust(String),
    NeedsFile(String),
    Skipped(String),
    Failed(String),
}

/// How the file of `source` is read again.
fn request_of<'a>(source: &'a Source, bytes: Option<&'a str>) -> Request<'a> {
    Request {
        kind: source.kind,
        input: match bytes {
            Some(base64) => Input::Bytes { base64, name: Some(&source.path) },
            None => Input::Path(&source.path),
        },
        selection: source.selection.as_deref(),
        headers: source.headers,
        delimiter: source.delimiter,
        encoding: source.encoding.as_deref().and_then(Encoding::from_name),
        columns: None,
        rows: None,
        key: KeyChoice::RowOrder,
    }
}

/// The words of a problem with a file, with the file's name where the reader's words do not say it.
fn words(problem: Problem, file: Option<&data_import::File>) -> String {
    match (problem, file) {
        (Problem::Reader(words), Some(file)) => format!("{}: {words}", file.shown),
        (Problem::Asked(words) | Problem::Unreadable(words) | Problem::Reader(words), _) => words,
    }
}

/// The file of `request` read again for the columns of `set`.
fn read_again(request: &Request<'_>, set: &DataSet) -> std::result::Result<(data_import::File, Reread), String> {
    let file = data_import::load(request).map_err(|e| words(e, None))?;
    match data_import::reread(request, &file, set.columns()) {
        Ok(read) => Ok((file, read)),
        Err(e) => Err(words(e, Some(&file))),
    }
}

/// The notes of a refresh that read `read` for `set`: the columns the file has no more, and the formula cells that had no saved result.
fn read_notes(set: &DataSet, read: &Reread) -> Vec<String> {
    let mut said: Vec<String> = read
        .gone
        .iter()
        .filter_map(|identity| set.column(identity))
        .map(|column| format!("the column \"{}\" is not in the file any more, and reads blank", shown(&column.display_name)))
        .collect();
    said.extend(notes(read.blank_formulas));
    said
}

/// The rows the file holds now for `set`, matched to its rows, without the rows the person left out at import.
fn matched_rows(set: &DataSet, source: &Source, read: Reread) -> Outcome {
    if let Some(column) = data_refresh::missing_key_column(set, &read.gone) {
        return Outcome::Failed(format!(
            "the key column \"{}\" is not in the file any more: choose another key in Configure Refresh, or another file with Change Data Source",
            shown(column)
        ));
    }
    let said = read_notes(set, &read);
    let out = data_refresh::left_out(set, &source.rows_left_out, &read.rows);
    let rows: Vec<_> = read.rows.into_iter().zip(out).filter(|(_, out)| !out).map(|(row, _)| row).collect();
    match data_refresh::match_rows(set, rows) {
        Ok(matched) => Outcome::Read(matched, said),
        Err(e) => Outcome::Failed(e.to_string()),
    }
}

/// Reads the file of data set `set`, when it may be read.
fn read_set(s: &mut Session, set: &DataSet, bytes: Option<&str>, trusted_now: bool) -> Outcome {
    if let Some(why) = set.read_only() {
        return Outcome::Skipped(why.tip().to_owned());
    }
    if !set.settings().refreshes() {
        return Outcome::Skipped("the data set takes no part in a refresh".to_owned());
    }
    let Some(source) = set.source() else { return Outcome::Skipped("the data set does not say where its rows came from".to_owned()) };
    // With the bytes in the call, nothing is read from the disk.
    if bytes.is_none() {
        if !can_read(&source.path) {
            return Outcome::NeedsFile("DiaCraft holds only this file's name: choose the file again".to_owned());
        }
        if trusted_now {
            s.data_files_mut().trust(&source.path);
        } else if !s.data_files().trusts(&source.path) {
            return Outcome::NeedsTrust(source.path.to_string());
        }
    }
    match read_again(&request_of(source, bytes), set) {
        Ok((_, read)) => matched_rows(set, source, read),
        Err(said) => Outcome::Failed(said),
    }
}

/// What the refresh of one data set did, as the answer lists it.
fn completed(done: &drawn::Refreshed, said: Vec<String>, rows: usize) -> Map<String, Value> {
    let mut out = Map::new();
    out.insert("status".to_owned(), json!("completed"));
    out.insert("rows".to_owned(), json!(rows));
    out.insert("added".to_owned(), json!(done.added.len()));
    out.insert("removed".to_owned(), json!(done.removed));
    out.insert("shapes".to_owned(), json!(done.updated));
    out.insert("conflicts".to_owned(), json!(done.conflicts));
    if !said.is_empty() {
        out.insert("notes".to_owned(), json!(said));
    }
    out
}

/// What the answer says of a data set that was not refreshed.
fn not_completed(outcome: &Outcome) -> Map<String, Value> {
    let (status, key, text) = match outcome {
        Outcome::NeedsTrust(path) => ("needs_trust", "path", path.as_str()),
        Outcome::NeedsFile(why) => ("needs_file", "reason", why.as_str()),
        Outcome::Skipped(why) => ("skipped", "reason", why.as_str()),
        Outcome::Failed(why) => ("failed", "reason", why.as_str()),
        // A set that was read is answered by `completed`.
        Outcome::Read(..) => ("failed", "reason", ""),
    };
    Map::from_iter([("status".to_owned(), json!(status)), (key.to_owned(), json!(text))])
}

/// The data sets a call refreshes: those it names, or those Refresh Data lists.
fn wanted_sets(s: &Session, p: &Value, cmd: &str) -> Result<Vec<u32>> {
    let doc = the_document(s, cmd)?;
    match p.get("sets").filter(|v| !v.is_null()) {
        Some(value) => {
            let ids = set_list(value, "sets", cmd)?;
            for &id in &ids {
                data_set(&doc.data_sets, id, cmd)?;
            }
            Ok(ids)
        }
        None => {
            let listed = |id: &u32| doc.data_sets.get(*id).is_some_and(|set| set.settings().listed_in_refresh());
            Ok(doc.data_sets.tab_order().into_iter().filter(listed).collect())
        }
    }
}

/// The page Autolink After Refresh looks at, when the call asks for it.
fn autolink_page(s: &Session, p: &Value, cmd: &str) -> Result<Option<u32>> {
    let page = optional_whole(p, "page", cmd)?;
    if !optional_bool(p, "autolink", cmd)?.unwrap_or(false) {
        return if page.is_some() { Err(bad(cmd, "`page` goes with `autolink`")) } else { Ok(None) };
    }
    let doc = the_document(s, cmd)?;
    match page {
        Some(page) if doc.page(page).is_some() => Ok(Some(page)),
        Some(page) => Err(bad(cmd, format!("there is no page {page}"))),
        None => doc.first_foreground_page().map(|first| Some(first.id)).ok_or_else(|| bad(cmd, "the document has no pages")),
    }
}

/// The results of the sets, as they are applied.
struct Applying {
    /// The page to autolink on, and the `ID` new data graphics are above.
    page: Option<u32>,
    above: u32,
    results: Vec<Map<String, Value>>,
    done: Vec<u32>,
}

impl Applying {
    /// Puts what was read of data set `id` into `doc`, all of it or none of it.
    fn apply(&mut self, doc: &mut diacraft_doc::Document, id: u32, matched: Matched, said: Vec<String>, time: Option<Arc<str>>) -> bool {
        let rows = matched.rows.len();
        let mut trial = doc.clone();
        let outcome = drawn::apply(&mut trial, id, matched, time).and_then(|done| {
            let Some(page) = self.page else { return Ok((done, None)) };
            let linked = drawn::autolink(&mut trial, id, page, &done.added, self.above)?;
            Ok((done, Some(linked)))
        });
        match outcome {
            Ok((done, linked)) => {
                let mut result = completed(&done, said, rows);
                if let Some(drawn::Autolinked { linked, decorated }) = linked {
                    let Decorated { highest, notes, .. } = decorated;
                    self.above = self.above.max(highest);
                    if trial.data_sets.get(id).is_some_and(|set| set.link_rules().is_empty()) {
                        result.insert("needs_rules".to_owned(), json!(true));
                    }
                    result.insert("linked".to_owned(), json!(linked));
                    if !notes.is_empty() {
                        let mut said: Vec<Value> = result.get("notes").and_then(Value::as_array).cloned().unwrap_or_default();
                        said.extend(notes.into_iter().map(Value::String));
                        result.insert("notes".to_owned(), Value::Array(said));
                    }
                }
                *doc = trial;
                self.results.push(result);
                self.done.push(id);
                true
            }
            Err(problem) => {
                self.results.push(not_completed(&Outcome::Failed(problem.message)));
                false
            }
        }
    }
}

fn refresh(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.refresh";
    let sets = wanted_sets(s, p, ID)?;
    let trust = trust_of(p, ID)?;
    let bytes = optional_text(p, "bytes", ID)?;
    if bytes.is_some() && (p.get("sets").is_none_or(Value::is_null) || sets.len() != 1) {
        return Err(bad(ID, "`bytes` is the file of one data set: name it in `sets`"));
    }
    let page = autolink_page(s, p, ID)?;
    // Every file is read before the drawing changes.
    let mut read = Vec::with_capacity(sets.len());
    for id in sets {
        let set = Arc::clone(data_set(&the_document(s, ID)?.data_sets, id, ID)?);
        let outcome = read_set(s, &set, bytes, trust.gives(id));
        read.push((id, set.name().to_owned(), outcome));
    }
    let now = s.now();
    let time = now.and_then(time_text);
    let above = page.map_or(0, |page| s.id_floor(page));
    let named: Vec<(u32, String)> = read.iter().map(|(id, name, _)| (*id, name.clone())).collect();
    let applying = s.edit_if(REFRESH_STEP, |doc| {
        let mut applying = Applying { page, above, results: Vec::new(), done: Vec::new() };
        let mut changed = false;
        for (id, _, outcome) in read {
            match outcome {
                Outcome::Read(matched, said) => changed |= applying.apply(doc, id, matched, said, time.clone()),
                other => applying.results.push(not_completed(&other)),
            }
        }
        Ok((applying, changed))
    })?;
    if let Some(page) = page {
        s.note_id(page, applying.above);
    }
    if let Some(now) = now {
        let drawing = s.document_serial();
        for (id, result) in named.iter().map(|(id, _)| *id).zip(&applying.results) {
            // A set that waits for a yes was not tried.
            if matches!(result.get("status").and_then(Value::as_str), Some("completed" | "failed")) {
                s.data_files_mut().note_try(drawing, id, now);
            }
        }
    }
    let results: Vec<Value> = named
        .into_iter()
        .zip(applying.results)
        .map(|((id, name), mut result)| {
            result.insert("set".to_owned(), json!(id));
            result.insert("name".to_owned(), json!(name));
            Value::Object(result)
        })
        .collect();
    let doc = the_document(s, ID)?;
    let changed_sets: Vec<Value> = applying.done.iter().filter_map(|&id| doc.data_sets.get(id).map(|set| set_answer(&doc.data_sets, set))).collect();
    Ok(json!({"changed": !applying.done.is_empty(), "results": results, "sets": changed_sets}))
}

// ------------------------------------------------------------------------------------------------------------ data.refresh_status

/// What `data.refresh_status` says of one data set.
fn status_of(s: &Session, set: &DataSet) -> (bool, Value) {
    let settings = set.settings();
    let path = set.source().map(|source| &*source.path);
    let needs_file = path.is_some_and(|path| !can_read(path));
    let refreshes = set.read_only().is_none() && settings.refreshes() && path.is_some();
    let read_at = settings.time_refreshed.as_deref().and_then(data_refresh::seconds_of);
    let tried_at = s.data_files().last_try(s.document_serial(), set.id());
    let last = read_at.max(tried_at);
    let due = refreshes && !needs_file && s.now().is_some_and(|now| data_refresh::is_due(settings.interval, last, now));
    let answer = json!({
        "set": set.id(),
        "name": set.name(),
        "path": path,
        "interval": settings.interval,
        "listed": settings.listed_in_refresh(),
        "refreshes": refreshes,
        "read_only": set.read_only().map(|why| why.tip()),
        "needs_file": needs_file,
        "trusted": path.is_some_and(|path| s.data_files().trusts(path)),
        "due": due,
        "time_refreshed": settings.time_refreshed.as_deref(),
    });
    (due, answer)
}

fn status(s: &mut Session, _: &Value) -> Result<Value> {
    const ID: &str = "data.refresh_status";
    let doc = the_document(s, ID)?;
    let mut listed = Vec::new();
    let mut due = Vec::new();
    for id in doc.data_sets.tab_order() {
        let Some(set) = doc.data_sets.get(id) else { continue };
        let (is_due, answer) = status_of(s, set);
        if is_due {
            due.push(id);
        }
        listed.push(answer);
    }
    Ok(json!({"sets": listed, "due": due, "refresh_on_open": doc.data_sets.window().refresh_on_open}))
}

// ------------------------------------------------------------------------------------------------------------ data.configure_refresh

/// The key a call asks for: `row_order` or the identities of columns of the set.
fn key_asked(p: &Value, cmd: &str) -> Result<Option<Key>> {
    match p.get("key") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(word)) if word == "row_order" => Ok(Some(Key::RowOrder)),
        Some(value @ Value::Array(_)) => {
            let named = headings_in(value, "key", cmd)?;
            if named.is_empty() {
                return Err(bad(cmd, "`key` must name at least one column, or be row_order"));
            }
            Ok(Some(Key::Columns(named.into_iter().map(Arc::from).collect())))
        }
        Some(_) => Err(bad(cmd, "`key` must be row_order or an array of column identities")),
    }
}

/// Another source for a data set, as Change Data Source picks it, and the file's rows.
struct Picked {
    source: Source,
    read: Reread,
    /// The path to trust: the person picked the file.
    path: Option<String>,
}

/// Reads the file the object `value` names for the columns of `set`, and makes the source the set keeps for it: the columns are matched by identity. The key `key`, which
/// the set will have, must be in it.
fn new_source(set: &DataSet, key: &Key, value: &Value, cmd: &str) -> Result<Picked> {
    let wrong = || bad(cmd, "`source` must be an object {kind, path or bytes, selection, headers, delimiter, encoding}");
    let Value::Object(object) = value else { return Err(wrong()) };
    const KEYS: [&str; 7] = ["kind", "path", "bytes", "selection", "headers", "delimiter", "encoding"];
    if object.keys().any(|k| !KEYS.contains(&k.as_str())) {
        return Err(wrong());
    }
    let request = file_request(value, cmd)?;
    let file = data_import::load(&request).map_err(|e| file_problem(cmd, None, e))?;
    let read = data_import::reread(&request, &file, set.columns()).map_err(|e| file_problem(cmd, Some(&file), e))?;
    if read.gone.len() == set.columns().len() {
        return Err(failed(cmd, "the file has none of the data set's columns"));
    }
    if let Key::Columns(named) = key
        && let Some(missing) = named.iter().find(|identity| read.gone.contains(identity))
    {
        return Err(failed(cmd, format!("the key column \"{}\" is not in that file: give another key too", shown(missing))));
    }
    let present: Vec<Arc<str>> = set.columns().iter().filter(|c| !read.gone.contains(&c.identity)).map(|c| Arc::clone(&c.identity)).collect();
    let columns_kept = (read.headings.len() > present.len()).then_some(present);
    // The rows left out at import are told apart by their key values. A place in the old file means nothing in another.
    let rows_left_out = match (set.source(), set.key()) {
        (Some(old), Key::Columns(_)) => old.rows_left_out.clone(),
        _ => Vec::new(),
    };
    let source = Source {
        kind: request.kind,
        path: Arc::from(file.path.as_str()),
        selection: read.selection.as_deref().map(Arc::from),
        named_range: read.named_range,
        headers: request.headers,
        delimiter: read.delimiter,
        encoding: read.encoding.map(Arc::from),
        columns_kept,
        rows_left_out,
    };
    let path = matches!(request.input, Input::Path(_)).then(|| file.path.clone());
    Ok(Picked { source, read, path })
}

/// The rows left out at import told apart by the key `key` instead of the key the set has: `rows` are the file's rows, among which the old key finds them.
fn left_out_by(set: &DataSet, key: &Key, entries: &[Vec<Arc<str>>], rows: &[Vec<diacraft_doc::data_sets::Cell>]) -> Vec<Vec<Arc<str>>> {
    let places: Vec<usize> = match key {
        Key::RowOrder => Vec::new(),
        Key::Columns(named) => {
            named.iter().filter_map(|identity| set.columns().iter().position(|c| c.identity == *identity)).take(MAX_DATA_COLUMNS).collect()
        }
    };
    data_refresh::left_out(set, entries, rows)
        .into_iter()
        .zip(rows)
        .enumerate()
        .filter(|(_, (out, _))| *out)
        .map(|(at, (_, row))| match key {
            Key::RowOrder => vec![Arc::from(at.saturating_add(1).to_string())],
            Key::Columns(_) => places.iter().map(|&place| Arc::from(row.get(place).and_then(|v| v.as_deref()).unwrap_or_default())).collect(),
        })
        .collect()
}

/// The source of `set` with the rows left out told apart by `key`, which needs the file's rows: those of `picked` for another file, else those the set's own file holds, which must be
/// one the session may read.
fn rekeyed_source(s: &Session, set: &DataSet, key: &Key, picked: Option<&Picked>, cmd: &str) -> Result<Option<Source>> {
    let source = picked.map(|p| &p.source).or_else(|| set.source());
    let Some(source) = source else { return Ok(None) };
    if source.rows_left_out.is_empty() {
        return Ok(picked.map(|p| p.source.clone()));
    }
    let own;
    let rows = match picked {
        Some(picked) => &picked.read.rows,
        None => {
            if !can_read(&source.path) || !s.data_files().trusts(&source.path) {
                return Err(failed(cmd, "the rows left out at import can only be told apart again by reading the file: refresh the data set first"));
            }
            own = read_again(&request_of(source, None), set).map_err(|said| failed(cmd, said))?.1.rows;
            &own
        }
    };
    let rows_left_out = left_out_by(set, key, &source.rows_left_out, rows);
    Ok(Some(Source { rows_left_out, ..source.clone() }))
}

/// What a call of `data.configure_refresh` asks of a data set.
struct Configure<'a> {
    interval: Option<u32>,
    overwrite: Option<bool>,
    key: Option<Key>,
    source: Option<&'a Value>,
}

fn configure_asked<'a>(p: &'a Value, cmd: &str) -> Result<Configure<'a>> {
    let interval = optional_whole(p, "interval", cmd)?;
    if interval.is_some_and(|n| n > MAX_INTERVAL) {
        return Err(bad(cmd, format!("`interval` is 0 for never, or 1 to {MAX_INTERVAL} minutes")));
    }
    let asked = Configure {
        interval,
        overwrite: optional_bool(p, "overwrite", cmd)?,
        key: key_asked(p, cmd)?,
        source: p.get("source").filter(|v| !v.is_null()),
    };
    if asked.interval.is_none() && asked.overwrite.is_none() && asked.key.is_none() && asked.source.is_none() {
        return Err(bad(cmd, "give at least one of `interval`, `overwrite`, `key` and `source`"));
    }
    Ok(asked)
}

fn configure(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.configure_refresh";
    let id = required_u32(p, "set", ID)?;
    let asked = configure_asked(p, ID)?;
    let set = Arc::clone(data_set(&the_document(s, ID)?.data_sets, id, ID)?);
    if let Some(why) = set.read_only() {
        return Err(failed(ID, format!("the data set cannot be configured: {}", why.tip())));
    }
    let key = asked.key.clone().unwrap_or_else(|| set.key().clone());
    let key_changes = key != *set.key();
    if !set.settings().key_can_change() && (key_changes || asked.overwrite.is_some_and(|on| on != set.settings().overwrite)) {
        return Err(failed(ID, "the key and the overwrite box of this data set cannot be changed"));
    }
    // The key names columns of the set, each once.
    (*set).clone().set_key(key.clone()).map_err(|e| refused(ID, &e))?;
    let picked = asked.source.map(|value| new_source(&set, &key, value, ID)).transpose()?;
    // **Change Data Source records the new source, and the next refresh reads it** (owner's question: the census first, and this meanwhile).
    let source = if key_changes { rekeyed_source(s, &set, &key, picked.as_ref(), ID)? } else { picked.as_ref().map(|p| p.source.clone()) };
    let changed = s.edit_if(CONFIGURE_STEP, |doc| {
        let before = Arc::clone(data_set(&doc.data_sets, id, ID)?);
        let mut after = (*before).clone();
        if let Some(interval) = asked.interval {
            after.settings_mut().interval = interval;
        }
        if let Some(overwrite) = asked.overwrite {
            after.settings_mut().overwrite = overwrite;
        }
        after.set_key(key).map_err(|e| refused(ID, &e))?;
        if let Some(source) = source {
            after.set_source(Some(source));
        }
        if after == *before {
            return Ok((false, false));
        }
        let held = Arc::make_mut(&mut doc.data_sets).get_mut(id).ok_or_else(|| no_set(ID, id))?;
        *held = after;
        Ok((true, true))
    })?;
    // A file the person picked may be read for the rest of the session.
    if let Some(path) = picked.and_then(|p| p.path) {
        s.data_files_mut().trust(&path);
    }
    let doc = the_document(s, ID)?;
    let set = data_set(&doc.data_sets, id, ID)?;
    Ok(json!({"changed": changed, "sets": [set_answer(&doc.data_sets, set)]}))
}

// ------------------------------------------------------------------------------------------------------------ data.conflicts

fn kind_word(kind: ConflictKind) -> &'static str {
    match kind {
        ConflictKind::RowDeleted => "deleted_row",
        ConflictKind::RowRepeated => "repeated_row",
    }
}

/// The rows a shape in `conflict` could be linked to.
fn candidates(set: &DataSet, conflict: &Conflict) -> Vec<u32> {
    match conflict.kind {
        ConflictKind::RowDeleted => Vec::new(),
        ConflictKind::RowRepeated => data_refresh::same_key(set, conflict.row),
    }
}

/// The most conflicts one answer lists, which is what the Refresh Conflicts pane shows. A file may hold a million for each data set.
const MOST_CONFLICTS: usize = 4_096;

/// The most rows one conflict lists of those its shape could be linked to: more than the pane's box shows. A file may hold 16,384 rows of one key, and each conflict would list them all.
const MOST_CANDIDATES: usize = 256;

/// The most characters of each name a conflict is listed with: every conflict repeats the names of its set and its page, which a file may make as long as it likes.
const MOST_NAME_CHARS: usize = 1_024;

/// `name` cut to [`MOST_NAME_CHARS`] characters.
fn cut(name: &str) -> &str {
    name.char_indices().nth(MOST_NAME_CHARS).and_then(|(at, _)| name.get(..at)).unwrap_or(name)
}

fn conflicts(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.conflicts";
    let only = optional_whole(p, "set", ID)?;
    let doc = the_document(s, ID)?;
    if let Some(id) = only {
        data_set(&doc.data_sets, id, ID)?;
    }
    // One index of the pages' shapes finds the shape of every conflict: the whole page would be read for each.
    let kept = KeptPageIndex::default();
    let _pages_in_use = InUse::enter(&kept);
    let mut listed = Vec::new();
    let mut count = 0_usize;
    for id in doc.data_sets.tab_order().into_iter().filter(|id| only.is_none_or(|o| o == *id)) {
        let Some(set) = doc.data_sets.get(id) else { continue };
        count = count.saturating_add(set.conflicts().len());
        let mut by_key: Option<RowsByKey> = None;
        for c in set.conflicts().iter().take(MOST_CONFLICTS.saturating_sub(listed.len())) {
            // The words the Refresh Conflicts list shows for a shape: the data set's name, the shape's and the name of its page (census ask 3: `Data: Rectangle.3` under `Page-1`).
            let page_name = doc.page(c.page).map(|page| cut(&page.name));
            let shape_name = match page_index::find_shape(doc, c.page, c.shape) {
                Some(at) => protect::name_of(doc, &at, c.shape),
                None => format!("Sheet.{}", c.shape),
            };
            let could: &[u32] = match c.kind {
                ConflictKind::RowDeleted => &[],
                ConflictKind::RowRepeated => by_key.get_or_insert_with(|| RowsByKey::of(set)).like(c.row),
            };
            let rows = could.get(..MOST_CANDIDATES).unwrap_or(could);
            let mut entry = json!({
                "set": id,
                "set_name": cut(set.name()),
                "page": c.page,
                "page_name": page_name,
                "shape": c.shape,
                "shape_name": cut(&shape_name),
                "row": c.row,
                "kind": kind_word(c.kind),
                "rows": rows,
            });
            if let (Some(fields), Some(more @ 1..)) = (entry.as_object_mut(), could.len().checked_sub(rows.len())) {
                fields.insert("rows_left_out".to_owned(), json!(more));
            }
            listed.push(entry);
        }
    }
    let left_out = count.saturating_sub(listed.len());
    Ok(json!({"conflicts": listed, "conflict_count": count, "left_out": left_out}))
}

// ------------------------------------------------------------------------------------------------------------ data.resolve

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action {
    Delete,
    Keep,
    Row,
    IgnoreAll,
}

impl Action {
    fn of(word: &str, cmd: &str) -> Result<Action> {
        match word {
            "delete" => Ok(Action::Delete),
            "keep" => Ok(Action::Keep),
            "row" => Ok(Action::Row),
            "ignore_all" => Ok(Action::IgnoreAll),
            _ => Err(bad(cmd, "`action` must be delete, keep, row or ignore_all")),
        }
    }

    /// The undo step the action makes.
    fn step(self) -> &'static str {
        match self {
            Action::Keep => KEEP_STEP,
            Action::Delete | Action::Row | Action::IgnoreAll => RESOLVE_STEP,
        }
    }

    /// The kind of conflict the action resolves: Delete Shape and Keep Shape are for a deleted row, Select Matching Row and Ignore All Conflicts for rows that cannot be told apart.
    fn resolves(self) -> ConflictKind {
        match self {
            Action::Delete | Action::Keep => ConflictKind::RowDeleted,
            Action::Row | Action::IgnoreAll => ConflictKind::RowRepeated,
        }
    }
}

/// The conflicts of `set` the call is about, one for each shape: a file may name a shape in many.
fn targets(set: &DataSet, action: Action, shape: Option<u32>, page: Option<u32>, cmd: &str) -> Result<Vec<Conflict>> {
    let here = |c: &&Conflict| shape.is_none_or(|s| s == c.shape) && page.is_none_or(|p| p == c.page);
    let mut seen = HashSet::new();
    let found: Vec<Conflict> =
        set.conflicts().iter().filter(here).filter(|c| c.kind == action.resolves() && seen.insert((c.page, c.shape))).copied().collect();
    if found.is_empty() {
        let other = set.conflicts().iter().find(here);
        return Err(match (shape, other.map(|c| c.kind)) {
            (Some(shape), Some(ConflictKind::RowDeleted)) => failed(cmd, format!("the row of shape {shape} is gone: delete or keep the shape")),
            (Some(shape), Some(ConflictKind::RowRepeated)) => {
                failed(cmd, format!("the row of shape {shape} cannot be told from another: choose a row for it, or ignore all"))
            }
            (Some(shape), None) => failed(cmd, format!("shape {shape} has no conflict in this data set")),
            (None, _) => failed(cmd, "the data set has no conflict that this resolves"),
        });
    }
    if shape.is_some() && found.len() > 1 {
        return Err(bad(cmd, "that shape number is in conflict on more than one page: give `page`"));
    }
    Ok(found)
}

/// Deletes the shapes, as Delete does, in the one undo step. → the shapes that are gone: one a lock keeps stays in conflict.
fn delete_shapes(s: &mut Session, at: &[(u32, u32)], cmd: &str) -> Result<Vec<(u32, u32)>> {
    let delete = find_command("shape.delete").ok_or_else(|| failed(cmd, "there is no command that deletes a shape"))?;
    let mut pages: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
    for &(page, shape) in at {
        pages.entry(page).or_default().push(shape);
    }
    let run = |s: &mut Session| -> Result<()> {
        for (page, ids) in &pages {
            s.run_spec(delete, &json!({"page": page, "ids": ids}))?;
        }
        Ok(())
    };
    if s.in_group() {
        run(s)?
    } else {
        s.grouped(RESOLVE_STEP, run)?
    }
    let kept = KeptPageIndex::default();
    let _pages_in_use = InUse::enter(&kept);
    let doc = the_document(s, cmd)?;
    Ok(at.iter().copied().filter(|&(page, shape)| crate::draw::require_shape_indexed(doc, page, shape).is_err()).collect())
}

fn resolve(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.resolve";
    let id = required_u32(p, "set", ID)?;
    let action = Action::of(required_text(p, "action", ID)?, ID)?;
    let shape = optional_whole(p, "shape", ID)?;
    let page = optional_whole(p, "page", ID)?;
    let row = optional_whole(p, "row", ID)?;
    match (action, shape, row) {
        (Action::Row, None, _) | (Action::Row, _, None) => return Err(bad(ID, "`action` row needs `shape` and `row`")),
        (Action::IgnoreAll, Some(_), _) => return Err(bad(ID, "`ignore_all` takes no `shape`: it is for every shape in conflict")),
        (Action::Delete | Action::Keep | Action::IgnoreAll, _, Some(_)) => return Err(bad(ID, "`row` goes with `action` row")),
        _ => {}
    }
    let doc = the_document(s, ID)?;
    let set = data_set(&doc.data_sets, id, ID)?;
    let found = targets(set, action, shape, page, ID)?;
    let at: Vec<(u32, u32)> = found.iter().map(|c| (c.page, c.shape)).collect();
    if let (Action::Row, Some(row), Some(conflict)) = (action, row, found.first())
        && !candidates(set, conflict).contains(&row)
    {
        return Err(bad(ID, format!("row {row} is not one of the rows that shape could be linked to")));
    }
    if action != Action::Delete {
        refuse_locked(doc, &at, ID)?;
    }
    let resolved = if action == Action::Delete {
        delete_shapes(s, &at, ID)?
    } else {
        s.edit(action.step(), |doc| {
            let done = match (action, row, at.first()) {
                (Action::Keep, ..) => drawn::keep(doc, id, &at),
                (Action::IgnoreAll, ..) => drawn::ignore(doc, id, &at),
                (_, Some(row), Some(&(page, shape))) => crate::draw::data_linking::relink(doc, id, page, shape, row),
                _ => Ok(()),
            };
            done.map_err(|e| e.into_engine(ID))
        })?;
        at.clone()
    };
    let doc = the_document(s, ID)?;
    let set = data_set(&doc.data_sets, id, ID)?;
    let listed: Vec<Value> = resolved.iter().map(|&(page, shape)| json!({"page": page, "shape": shape})).collect();
    Ok(json!({"changed": !resolved.is_empty(), "resolved": listed, "conflicts": set.conflicts().len(), "sets": [set_answer(&doc.data_sets, set)]}))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::panic)]

    use std::sync::Arc;

    use diacraft_doc::data_sets::{Column, Conflict, ConflictKind, DataSet, DataSetParts, DataSets, Key, Row};
    use diacraft_doc::{Document, Shape};
    use serde_json::{Value, json};

    use crate::Session;

    /// A drawing as a file may hold one: a page of `shapes` shapes, and data set 1 with `rows` rows that all have the key `same` and with the conflicts `conflicts`, which nothing holds to
    /// one for each shape.
    fn drawing(shapes: u32, rows: u32, conflicts: Vec<Conflict>) -> Session {
        let mut doc = Document::new_blank();
        let page = crate::draw::page_mut(&mut doc, 1).unwrap();
        for id in 1..=shapes {
            page.push_shape(Arc::new(Shape::new(id)));
        }
        let set = DataSet::new(DataSetParts {
            id: 1,
            name: Arc::from("Data"),
            columns: vec![Column::new("ID", "_VisDM_ID")],
            rows: (1..=rows).map(|id| Row { id, values: vec![Some(Box::from("same"))].into_boxed_slice() }).collect(),
            key: Key::Columns(vec![Arc::from("ID")]),
            conflicts,
            ..DataSetParts::default()
        })
        .unwrap();
        doc.data_sets = Arc::new(DataSets::from_parts(vec![set], 2, Default::default()).unwrap());
        let mut session = Session::isolated();
        session.replace_document("file.open", doc).unwrap();
        session
    }

    fn repeated(shape: u32) -> Conflict {
        Conflict { row: 1, page: 1, shape, kind: ConflictKind::RowRepeated }
    }

    fn ask(session: &mut Session, command: &str, params: &Value) -> Value {
        session.execute(command, params).unwrap()
    }

    /// The answer does not grow with the conflicts of the file times the rows of their key: 4,000 conflicts over 16,383 rows of one key, a file of 88 KB, took 5 GB.
    #[test]
    fn the_list_of_conflicts_is_held_to_its_caps_and_says_what_it_leaves_out() {
        let mut session = drawing(1, 300, (1..=4_200).map(repeated).collect());
        let answer = ask(&mut session, "data.conflicts", &json!({}));
        let listed = answer["conflicts"].as_array().unwrap();
        assert_eq!(listed.len(), 4_096, "the conflicts listed");
        let most = listed.iter().map(|one| one["rows"].as_array().unwrap().len()).max();
        assert_eq!(most, Some(256), "the rows listed for one conflict");
        assert_eq!(listed[0]["rows_left_out"], json!(44));
        assert_eq!((&answer["conflict_count"], &answer["left_out"]), (&json!(4_200), &json!(104)));
        // A row that is not listed can be chosen all the same: it has the key of the shape's row.
        let resolved = ask(&mut session, "data.resolve", &json!({"set": 1, "shape": 1, "action": "row", "row": 300}));
        assert_eq!(resolved["resolved"], json!([{"page": 1, "shape": 1}]));
    }

    /// A list that is whole says so, and an entry that is whole names nothing left out.
    #[test]
    fn a_short_list_of_conflicts_leaves_nothing_out() {
        let mut session = drawing(2, 3, vec![repeated(1), repeated(2)]);
        let answer = ask(&mut session, "data.conflicts", &json!({}));
        assert_eq!((&answer["conflict_count"], &answer["left_out"]), (&json!(2), &json!(0)));
        assert_eq!(answer["conflicts"][1]["rows"], json!([1, 2, 3]));
        assert_eq!(answer["conflicts"][1].get("rows_left_out"), None);
    }

    /// The shape of a conflict is found without a read of its whole page for each.
    #[test]
    fn the_conflicts_of_a_page_are_listed_without_a_read_of_the_page_for_each() {
        const SHAPES: u32 = 500;
        let mut session = drawing(SHAPES, 2, (1..=SHAPES).map(repeated).collect());
        let before = crate::draw::page_index::SHAPES_READ.with(std::cell::Cell::get);
        let answer = ask(&mut session, "data.conflicts", &json!({}));
        let read = crate::draw::page_index::SHAPES_READ.with(std::cell::Cell::get) - before;
        assert_eq!(answer["conflicts"].as_array().unwrap().len(), 500);
        assert!(read <= 1_000, "{read} shapes were read to find 500");
    }

    /// Every conflict repeats the names of its set and its page, so a long one is cut.
    #[test]
    fn the_names_a_conflict_is_listed_with_are_cut() {
        let mut session = drawing(1, 2, vec![repeated(1)]);
        session
            .edit("Test", |doc| {
                crate::draw::page_mut(doc, 1).unwrap().name = Arc::from("p".repeat(5_000));
                Ok(())
            })
            .unwrap();
        let answer = ask(&mut session, "data.conflicts", &json!({}));
        let length = |key: &str| answer["conflicts"][0][key].as_str().unwrap().len();
        assert_eq!((length("set_name"), length("page_name")), (4, 1_024));
    }

    /// A shape that a file names in many conflicts is resolved once, and all of them end.
    #[test]
    fn a_shape_with_many_conflicts_is_resolved_once() {
        for action in ["keep", "ignore_all"] {
            let kind = if action == "keep" { ConflictKind::RowDeleted } else { ConflictKind::RowRepeated };
            let many = [1, 2, 1, 1, 2].map(|shape| Conflict { row: 1, page: 1, shape, kind }).to_vec();
            let mut session = drawing(2, 2, many);
            let answer = ask(&mut session, "data.resolve", &json!({"set": 1, "action": action}));
            assert_eq!(answer["resolved"], json!([{"page": 1, "shape": 1}, {"page": 1, "shape": 2}]), "{action}");
            assert_eq!(answer["conflicts"], json!(0), "{action}");
        }
    }
}
