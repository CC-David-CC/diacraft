//! The sample diagrams of File, New (project rule): drawings of DiaCraft's own, each a command script under
//! `samples/<id>.jsonl` that is built into the program and run into a new drawing when a person opens it. No binary file is committed, and a sample is never a
//! file that a save could overwrite.
//!
//! A script is JSON Lines. Its first line is the header, `{"sample": {"name": ..., "description": ..., "stencils": [...]}}`, and every other line is a step,
//! `{"command": ID, "params": {...}}`, the form of the command line's `--commands`. A script is read as untrusted input under the command line's caps
//! ([`MAX_STEPS`], [`MAX_BYTES`], [`MAX_LINE_BYTES`]): a step that names an unknown command, or one a sample may not run ([`refused`]), is refused in words
//! before any step runs. The steps run in a session of their own, so a script that fails leaves the drawing on view as it was.

use serde_json::{Map, Value, json};

use diacraft_doc::Document;

use crate::memory::Budget;
use crate::stencil::{self, Units};
use crate::{Session, find_command, shown};

/// Most steps in one script: the command line's most steps in one run.
pub const MAX_STEPS: usize = 100_000;

/// Most bytes of one script: the command line's most bytes of `--commands` text in one run.
pub const MAX_BYTES: usize = 64 * 1024 * 1024;

/// Most bytes of one line of a script: the command line's most bytes in one line of JSON Lines.
pub const MAX_LINE_BYTES: usize = 16 * 1024 * 1024;

/// Most characters of a sample's name.
pub const MAX_NAME_CHARS: usize = 64;

/// Most characters of a sample's description.
pub const MAX_DESCRIPTION_CHARS: usize = 300;

/// Most stencils a script may name.
pub const MAX_STENCILS: usize = 16;

/// One built-in sample: its id and its script.
pub struct Sample {
    pub id: &'static str,
    pub script: &'static str,
}

/// The built-in samples, in the order the gallery shows them.
pub static SAMPLES: [Sample; 5] = [
    Sample { id: "order_process", script: include_str!("../../../samples/order_process.jsonl") },
    Sample { id: "organization_chart", script: include_str!("../../../samples/organization_chart.jsonl") },
    Sample { id: "system_overview", script: include_str!("../../../samples/system_overview.jsonl") },
    Sample { id: "office_network", script: include_str!("../../../samples/office_network.jsonl") },
    Sample { id: "office_floor_plan", script: include_str!("../../../samples/office_floor_plan.jsonl") },
];

/// The sample `id` names.
pub fn find(id: &str) -> Option<&'static Sample> {
    SAMPLES.iter().find(|sample| sample.id == id)
}

/// What the first line of a script says of the sample.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Header {
    pub name: String,
    pub description: String,
    /// The ids of the stencils the drawing needs, built-in or bundled, which are the ones open when the sample is.
    pub stencils: Vec<&'static str>,
}

/// One command of a script.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub command: String,
    pub params: Value,
}

/// A script read and checked: nothing of it has run.
#[derive(Clone, Debug, PartialEq)]
pub struct Script {
    pub header: Header,
    pub steps: Vec<Step>,
}

/// The `(command, params)` an entry of a command script stands for: `{"command": ID, "params": {...}}`, `id` standing for `command` as in the MCP server's
/// `command_batch`. The command line reads its `--commands` with this too.
pub fn command_step(value: Value) -> Result<(String, Value), String> {
    let Value::Object(mut entry) = value else {
        return Err("a step must be an object such as {\"command\": \"file.new\"}".to_owned());
    };
    let command = match (entry.remove("command"), entry.remove("id")) {
        (Some(Value::String(id)), None) | (None, Some(Value::String(id))) => id,
        (Some(_), Some(_)) => return Err("give `command` or `id`, not both".to_owned()),
        (None, None) => return Err("no `command`".to_owned()),
        _ => return Err("`command` must be text: a command id".to_owned()),
    };
    let params = match entry.remove("params") {
        None | Some(Value::Null) => Value::Object(Map::new()),
        Some(object @ Value::Object(_)) => object,
        Some(_) => return Err(format!("`params` of `{}` must be a JSON object", shown(&command, 64))),
    };
    if let Some(key) = entry.keys().next() {
        return Err(format!("unknown key `{}`: a step has `command` (or `id`) and `params`", shown(key, 64)));
    }
    Ok((command, params))
}

/// Whether a sample may not run `command` with `params`: a sample is a recipe for one new drawing, so it makes, opens, saves and reads no file (`file.*`, and any
/// `path`), nests no batch, undoes nothing and drives no window.
pub fn refused(command: &str, params: &Value) -> bool {
    command.starts_with("file.")
        || command.starts_with("window.")
        || command.starts_with("app.")
        || matches!(command, "command.batch" | "edit.undo" | "edit.redo")
        || params.get("path").is_some()
}

/// The first line of `text` that is not blank, with its number, if there is one.
fn first_line(text: &str) -> Option<(usize, &str)> {
    text.strip_prefix('\u{feff}').unwrap_or(text).lines().enumerate().find(|(_, line)| !line.trim().is_empty())
}

fn check_line(number: usize, line: &str) -> Result<(), String> {
    if line.len() > MAX_LINE_BYTES {
        return Err(format!("line {}: the line is longer than {} MiB", number + 1, MAX_LINE_BYTES / (1024 * 1024)));
    }
    Ok(())
}

fn words(value: Option<Value>, key: &str, most: usize) -> Result<String, String> {
    let Some(Value::String(text)) = value else { return Err(format!("the header's `{key}` must be text")) };
    if text.trim().is_empty() || text.chars().count() > most || text.chars().any(char::is_control) {
        return Err(format!("the header's `{key}` must be 1 to {most} characters of text with no control character"));
    }
    Ok(text)
}

/// The id of the stencil `id` names, built-in or bundled, as the program holds it.
fn stencil_id(id: &str) -> Option<&'static str> {
    stencil::builtin_stencil(id).map(|s| s.id).or_else(|| stencil::bundled_rows::find(id).map(|row| row.id))
}

fn header_of(line: &str) -> Result<Header, String> {
    let value: Value = serde_json::from_str(line).map_err(|e| format!("the header is not JSON: {}", shown(&e.to_string(), 200)))?;
    let wrong = || "the first line must be the header, {\"sample\": {\"name\": ..., \"description\": ..., \"stencils\": [...]}}".to_owned();
    let Value::Object(mut outer) = value else { return Err(wrong()) };
    let Some(Value::Object(mut header)) = outer.remove("sample") else { return Err(wrong()) };
    if !outer.is_empty() {
        return Err(wrong());
    }
    let name = words(header.remove("name"), "name", MAX_NAME_CHARS)?;
    let description = words(header.remove("description"), "description", MAX_DESCRIPTION_CHARS)?;
    let Some(Value::Array(listed)) = header.remove("stencils") else {
        return Err("the header's `stencils` must be an array of stencil ids".to_owned());
    };
    if listed.len() > MAX_STENCILS {
        return Err(format!("the header names more than {MAX_STENCILS} stencils"));
    }
    let stencils = listed
        .iter()
        .map(|entry| {
            let id = entry.as_str().ok_or_else(|| "the header's `stencils` must be an array of stencil ids".to_owned())?;
            stencil_id(id).ok_or_else(|| format!("the header names no stencil `{}`", shown(id, 64)))
        })
        .collect::<Result<Vec<_>, String>>()?;
    if let Some(key) = header.keys().next() {
        return Err(format!("the header has an unknown key `{}`", shown(key, 64)));
    }
    Ok(Header { name, description, stencils })
}

/// The header of `text` alone: what a list of the samples shows, with no step read.
pub fn header(text: &str) -> Result<Header, String> {
    let (number, line) = first_line(text).ok_or_else(|| "the script is empty".to_owned())?;
    check_line(number, line)?;
    header_of(line)
}

/// `text` read and checked whole: the header and every step. Nothing runs.
pub fn parse(text: &str) -> Result<Script, String> {
    if text.len() > MAX_BYTES {
        return Err(format!("the script is more than {} MiB", MAX_BYTES / (1024 * 1024)));
    }
    let header = header(text)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut steps = Vec::new();
    for (number, line) in text.lines().enumerate().filter(|(_, line)| !line.trim().is_empty()).skip(1) {
        if steps.len() >= MAX_STEPS {
            return Err(format!("the script has more than {MAX_STEPS} steps"));
        }
        check_line(number, line)?;
        let at = |e: String| format!("line {}: {e}", number + 1);
        let value: Value = serde_json::from_str(line).map_err(|e| at(shown(&e.to_string(), 200)))?;
        let (command, params) = command_step(value).map_err(at)?;
        if find_command(&command).is_none() {
            return Err(at(format!("unknown command `{}`", shown(&command, 64))));
        }
        if refused(&command, &params) {
            return Err(at(format!("a sample cannot run `{}`: it makes one new drawing and touches no file", shown(&command, 64))));
        }
        steps.push(Step { command, params });
    }
    Ok(Script { header, steps })
}

/// The drawing `script` makes, in the units `units`: a blank drawing of those units, then the steps in order, in a session of its own on `budget`. A step that
/// fails is named in the answer and no drawing is made.
pub fn build(budget: &Budget, script: &Script, units: Units) -> Result<Document, String> {
    let mut drawing = Session::with_budget(budget.clone());
    drawing.execute("file.new", &json!({ "units": units.word() })).map_err(|e| e.to_string())?;
    for (index, step) in script.steps.iter().enumerate() {
        drawing
            .execute(&step.command, &step.params)
            .map_err(|e| format!("step {} (`{}`) failed: {}", index + 1, shown(&step.command, 64), shown(&e.to_string(), 300)))?;
    }
    drawing.document().cloned().ok_or_else(|| "the script left no drawing".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = r#"{"sample":{"name":"N","description":"D","stencils":["basic"]}}"#;

    fn script(steps: &[&str]) -> String {
        let mut text = format!("{HEAD}\n");
        for step in steps {
            text.push_str(step);
            text.push('\n');
        }
        text
    }

    fn why(text: &str) -> String {
        parse(text).unwrap_err()
    }

    #[test]
    fn every_built_in_script_reads_and_names_its_stencils() {
        let mut seen = Vec::new();
        for sample in &SAMPLES {
            let script = parse(sample.script).unwrap_or_else(|e| panic!("{}: {e}", sample.id));
            assert!(!script.steps.is_empty(), "{}", sample.id);
            assert!(!seen.contains(&script.header.name), "{}: a second sample of the same name", sample.id);
            seen.push(script.header.name.clone());
            // The ids are those of the built-in or bundled stencils (a header of unknown ones would have been refused) and each is named once.
            let mut stencils = script.header.stencils.clone();
            stencils.dedup();
            assert_eq!(stencils.len(), script.header.stencils.len(), "{}", sample.id);
            // Every stencil a step names is one of the header's: the drawing opens with what it was drawn with.
            for step in &script.steps {
                if let Some(stencil) = step.params.get("stencil").and_then(Value::as_str) {
                    assert!(script.header.stencils.contains(&stencil), "{}: {stencil} is not in the header", sample.id);
                }
            }
            assert!(find(sample.id).is_some_and(|found| found.script == sample.script));
        }
        assert!(find("nothing").is_none());
    }

    /// A built-in script is a file of the repository, so it is written by hand or by a person: the caps and the checks hold for it as for any other.
    #[test]
    fn every_built_in_script_is_within_the_caps() {
        for sample in &SAMPLES {
            assert!(sample.script.len() <= MAX_BYTES, "{}", sample.id);
            assert!(sample.script.lines().count() <= MAX_STEPS, "{}", sample.id);
            assert!(sample.script.lines().all(|l| l.len() <= MAX_LINE_BYTES), "{}", sample.id);
        }
    }

    #[test]
    fn a_header_that_is_not_the_first_line_or_not_whole_is_refused() {
        for (text, part) in [
            ("", "empty"),
            ("\n\n", "empty"),
            ("not json", "not JSON"),
            (r#"{"command":"shape.drop"}"#, "first line must be the header"),
            (r#"{"sample":{"name":"N","description":"D","stencils":[]},"command":"x"}"#, "first line must be the header"),
            (r#"{"sample":{"description":"D","stencils":[]}}"#, "`name`"),
            (r#"{"sample":{"name":"","description":"D","stencils":[]}}"#, "`name`"),
            (r#"{"sample":{"name":"a\nb","description":"D","stencils":[]}}"#, "`name`"),
            (r#"{"sample":{"name":"N","description":4,"stencils":[]}}"#, "`description`"),
            (r#"{"sample":{"name":"N","description":"D"}}"#, "`stencils`"),
            (r#"{"sample":{"name":"N","description":"D","stencils":[3]}}"#, "`stencils`"),
            (r#"{"sample":{"name":"N","description":"D","stencils":["no_such"]}}"#, "no stencil `no_such`"),
            (r#"{"sample":{"name":"N","description":"D","stencils":[],"x":1}}"#, "unknown key `x`"),
        ] {
            assert!(why(text).contains(part), "{text}: {}", why(text));
        }
        let long = format!(r#"{{"sample":{{"name":"{}","description":"D","stencils":[]}}}}"#, "n".repeat(MAX_NAME_CHARS + 1));
        assert!(why(&long).contains("`name`"));
        let many = format!(r#"{{"sample":{{"name":"N","description":"D","stencils":[{}]}}}}"#, vec![r#""basic""#; MAX_STENCILS + 1].join(","));
        assert!(why(&many).contains("more than 16 stencils"));
    }

    #[test]
    fn an_unknown_command_or_one_a_sample_cannot_run_is_refused_before_any_step_runs() {
        let drop = r#"{"command":"shape.drop","params":{"master":"rectangle","stencil":"basic","page":1,"x":1,"y":1}}"#;
        for (step, part) in [
            (r#"{"command":"shape.fly"}"#, "unknown command `shape.fly`"),
            (r#"{"command":"file.save_as","params":{"path":"x.diacraft"}}"#, "a sample cannot run `file.save_as`"),
            (r#"{"command":"file.new"}"#, "a sample cannot run `file.new`"),
            (r#"{"command":"file.export","params":{"path":"x.png"}}"#, "a sample cannot run `file.export`"),
            (r#"{"command":"command.batch","params":{"commands":[]}}"#, "a sample cannot run `command.batch`"),
            (r#"{"command":"edit.undo"}"#, "a sample cannot run `edit.undo`"),
            (r#"{"command":"edit.redo"}"#, "a sample cannot run `edit.redo`"),
            (r#"{"command":"insert.picture","params":{"path":"/etc/passwd"}}"#, "a sample cannot run `insert.picture`"),
            (r#"{"command":"stencil.open","params":{"path":"/tmp/x.vssx"}}"#, "a sample cannot run `stencil.open`"),
            (r#"{"params":{}}"#, "no `command`"),
            (r#"{"command":"shape.drop","params":[1]}"#, "must be a JSON object"),
            (r#"{"command":"shape.drop","extra":1}"#, "unknown key `extra`"),
            ("[1]", "a step must be an object"),
            ("{", "line 3"),
        ] {
            let text = script(&[drop, step]);
            let said = why(&text);
            assert!(said.contains(part), "{step}: {said}");
            assert!(said.starts_with("line 3:"), "{step}: the line is named: {said}");
        }
    }

    /// A step over the command line's caps is refused, and so is a script over them.
    #[test]
    fn a_script_over_the_command_lines_caps_is_refused() {
        let step = r#"{"command":"edit.copy"}"#;
        let mut many = format!("{HEAD}\n");
        for _ in 0..=MAX_STEPS {
            many.push_str(step);
            many.push('\n');
        }
        assert!(why(&many).contains("more than 100000 steps"));
        let long = script(&[&format!(r#"{{"command":"edit.copy","params":{{"x":"{}"}}}}"#, "x".repeat(MAX_LINE_BYTES))]);
        assert!(why(&long).contains("line 2: the line is longer than 16 MiB"));
        assert!(why(&format!("{HEAD}\n{}", " ".repeat(MAX_BYTES))).contains("more than 64 MiB"));
        // A header line over the line cap is refused too.
        let header = format!(r#"{{"sample":{{"name":"{}","description":"D","stencils":[]}}}}"#, "n".repeat(MAX_LINE_BYTES));
        assert!(why(&header).contains("longer than 16 MiB"));
    }

    #[test]
    fn a_script_builds_its_drawing_and_a_failing_step_names_itself_and_makes_none() {
        let good = parse(&script(&[r#"{"command":"shape.drop","params":{"master":"rectangle","stencil":"basic","page":1,"x":1,"y":1}}"#])).unwrap();
        let doc = build(&Budget::private(), &good, Units::Us).unwrap();
        assert_eq!(doc.first_foreground_page().unwrap().shapes.iter().count(), 1);
        let bad = parse(&script(&[
            r#"{"command":"shape.drop","params":{"master":"rectangle","stencil":"basic","page":1,"x":1,"y":1}}"#,
            r#"{"command":"shape.set_text","params":{"id":99,"text":"nobody"}}"#,
        ]))
        .unwrap();
        let said = build(&Budget::private(), &bad, Units::Metric).unwrap_err();
        assert!(said.starts_with("step 2 (`shape.set_text`) failed:"), "{said}");
    }

    /// A byte order mark that an editor puts before the header is not part of it, and a blank line between steps is nothing.
    #[test]
    fn a_byte_order_mark_and_blank_lines_are_passed_over() {
        let text = format!("\u{feff}{HEAD}\n\n{{\"command\":\"edit.copy\"}}\n\n");
        assert_eq!(parse(&text).unwrap().steps.len(), 1);
    }
}
