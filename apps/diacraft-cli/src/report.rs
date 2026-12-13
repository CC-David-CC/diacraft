//! `diacraft-cli report`: a shape report of a drawing written as a CSV file, or the list of the reports.
//!
//! **The drawing is opened by `file.open`** in a session of this process, as `convert` opens it, and the report is the engine's `report.export` (or `report.list`), run through the
//! registry: the same definitions, the same matching, the same file as the window and the control channel make, and the same refusals in the engine's words. This command line has no
//! granted folders (the automation roots are `mcp`'s): the file is written exactly where `--out` says, whole or not at all, and never over the drawing itself (the session knows the
//! drawing's own file).
//!
//! **The line** is one JSON object: the engine's answer, `{report, name, path, bytes, scope, pages, matched, rows, read, cut, notes}` and, for a run that matches nothing (no file is
//! written), `message`; with `--list` the answer of `report.list`, `{reports: [{id, name, description, provisional, columns}], caps}`.
//!
//! **Exit status:** 0 when the file is written or nothing matched (the line says which), 1 when the drawing cannot be read or the file cannot be written, 2 for a mistake in the line
//! (the parser says it: a name that does not end in `.csv`, no `--report` or `--out`, `--list` with anything else, `--all-pages` with `--page`).

use serde_json::{Value, json};

use crate::args::ReportArgs;
use crate::convert::engine_words;
use crate::{Failure, write_answer};

pub fn run(args: ReportArgs) -> Result<(), Failure> {
    let line = make(&args)?;
    write_answer(&line)
}

/// Opens the drawing and answers the line `report` prints; with `--list` it answers the list without opening any file.
pub fn make(args: &ReportArgs) -> Result<Value, Failure> {
    let mut session = crate::new_session();
    if args.list {
        return session.execute("report.list", &json!({})).map_err(|e| Failure::Message(format!("cannot list the reports: {}", engine_words(&e))));
    }
    let Some(file) = args.file.as_deref() else {
        return Err(Failure::Message("nothing to report on: give the drawing's file".to_owned()));
    };
    // A template is the file itself, as `convert` and `roundtrip` open one: the file is what is reported on.
    session
        .execute("file.open", &json!({ "path": file, "edit_template": true }))
        .map_err(|e| Failure::Message(format!("cannot open the drawing: {}", engine_words(&e))))?;
    let (Some(report), Some(out)) = (args.report.as_deref(), args.out.as_deref()) else {
        return Err(Failure::Message("nothing to run: give --report ID and --out PATH".to_owned()));
    };
    let mut params = json!({ "report": report, "path": out });
    if args.all_pages {
        params["scope"] = json!("all");
    } else if let Some(number) = args.page {
        // The page's number, as `export` counts them: the foreground pages first, then the background pages.
        let id = {
            let doc = session.document().ok_or_else(|| Failure::Message("cannot open the drawing: it holds no document".to_owned()))?;
            let count = doc.pages.len();
            doc.page_numbered(number).map(|page| page.id).ok_or_else(|| {
                let pages = if count == 1 { "1 page".to_owned() } else { format!("{count} pages") };
                Failure::Message(format!("the drawing has {pages}: there is no page {number}"))
            })?
        };
        params["page"] = json!(id);
    }
    if let Some(word) = args.separator.as_deref() {
        params["separator"] = json!(word);
    }
    session.execute("report.export", &params).map_err(|e| Failure::Message(format!("cannot write the report: {}", engine_words(&e))))
}
