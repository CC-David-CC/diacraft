//! The recipes of the templates' pictures (`crates/engine/src/template/previews.txt`): what each one is, read from its text.
//!
//! A recipe starts with `template <id>` and lists, one to a line, the steps that make the template's drawing. A line whose first word starts with `#` is a
//! comment (a `#` later in a line is the line's: a colour of a formula), and blank lines are passed over. The steps:
//!
//! * `drop <name> <master> <x> <y>`: the master (an id or a name of a master of the template's own stencils) dropped with its centre at `x`, `y` inches
//!   from the page's lower left corner (`shape.drop`); `<name>` is the recipe's own word for the shape, which the later steps use.
//! * `size <name> <width> <height>`: the shape given that size in inches (`shape.size`); `-` keeps a side as it is.
//! * `link <from> <to> [<master>]`: a connector glued from one shape to the other: the page's own (`connector.add`), or the one-dimensional master named, dropped
//!   and glued at both ends (`connector.reconnect`).
//! * `line <name> <master> <x1> <y1> <x2> <y2>`: a one-dimensional master dropped and its ends put at the two places (`shape.set_end`).
//! * `cell <name> <cell> <formula>`: a cell of the shape written (`sheet.set_cell`); the formula is the rest of the line.
//! * `name <name> <id>`: the recipe's name for a shape the template's drawing already holds (a seed, such as an org chart's first position), by its `ID`.
//! * `run <command> <params>`: any engine command, its parameters as JSON on the rest of the line, where the text `"@name"` (with its quotes) stands for the
//!   id of the shape the recipe calls `name`.
//!
//! The text is the repository's, so a fault in it is the author's: every fault is an error that names its line, and nothing is guessed.

use std::collections::HashSet;

/// The most recipes the file may hold, and the most steps of one: far above the catalogue's, so that a runaway file is refused before anything is drawn.
pub const MAX_RECIPES: usize = 512;
pub const MAX_STEPS: usize = 64;
/// The most bytes of the recipes' file.
pub const MAX_BYTES: usize = 1 << 20;
/// How far from the page's corner a place may be, in inches: far beyond any template's page.
const MAX_INCHES: f64 = 10_000.0;

/// One step of a recipe.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Drop { name: String, master: String, x: f64, y: f64 },
    Size { name: String, width: Option<f64>, height: Option<f64> },
    Link { from: String, to: String, master: Option<String> },
    Line { name: String, master: String, from: (f64, f64), to: (f64, f64) },
    Cell { name: String, cell: String, formula: String },
    Name { name: String, id: u32 },
    Run { command: String, params: String },
}

impl Step {
    /// The master the step places, if it places one.
    #[cfg(test)]
    pub fn master(&self) -> Option<&str> {
        match self {
            Step::Drop { master, .. } | Step::Line { master, .. } => Some(master),
            Step::Link { master, .. } => master.as_deref(),
            _ => None,
        }
    }
}

/// A template's recipe: its id, its steps, and the text it was read from (its lines, without comments and with single spaces), of which the check keeps a digest.
#[derive(Clone, Debug, PartialEq)]
pub struct Recipe {
    pub template: String,
    pub steps: Vec<Step>,
    pub text: String,
}

/// The words of a line; `None` for a blank line or a comment.
fn words(line: &str) -> Option<Vec<&str>> {
    let words: Vec<&str> = line.split_whitespace().collect();
    words.first().is_some_and(|first| !first.starts_with('#')).then_some(words)
}

fn number(word: &str, at: usize) -> Result<f64, String> {
    let n: f64 = word.parse().map_err(|_| format!("line {at}: `{word}` is not a number"))?;
    if n.is_finite() && n.abs() <= MAX_INCHES { Ok(n) } else { Err(format!("line {at}: `{word}` is not a length of a page")) }
}

/// A side of `size`: a positive number, or `-` for the side kept.
fn side(word: &str, at: usize) -> Result<Option<f64>, String> {
    if word == "-" {
        return Ok(None);
    }
    let n = number(word, at)?;
    if n > 0.0 { Ok(Some(n)) } else { Err(format!("line {at}: a size of `{word}` inches is not more than 0")) }
}

/// A name of the recipe's own: letters, digits, `-` and `_`.
fn name(word: &str, at: usize) -> Result<String, String> {
    if !word.is_empty() && word.len() <= 32 && word.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_') {
        Ok(word.to_owned())
    } else {
        Err(format!("line {at}: `{word}` is not a name (letters, digits, - and _)"))
    }
}

/// The rest of `line` after its first `skip` words, trimmed: the formula of `cell`, the parameters of `run`.
fn rest_after(line: &str, skip: usize) -> String {
    let mut rest = line.trim_start();
    for _ in 0..skip {
        rest = rest.trim_start();
        let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
        rest = rest.get(end..).unwrap_or_default();
    }
    rest.trim().to_owned()
}

/// Reads every recipe of `text`, in its order. Fails, naming the line, on a line that is no step, a step before the first `template`, a template given two
/// recipes, a recipe with no step, a name used before it is given or given twice, and a file past the caps.
pub fn parse(text: &str) -> Result<Vec<Recipe>, String> {
    if text.len() > MAX_BYTES {
        return Err(format!("the recipes are {} bytes, and at most {MAX_BYTES} are read", text.len()));
    }
    let mut recipes: Vec<Recipe> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    let mut templates: HashSet<String> = HashSet::new();
    for (n, line) in text.lines().enumerate() {
        let at = n + 1;
        let Some(w) = words(line) else { continue };
        if let ["template", id] = w.as_slice() {
            let id = name(id, at)?;
            if !templates.insert(id.clone()) {
                return Err(format!("line {at}: a second recipe for `{id}`"));
            }
            if recipes.len() >= MAX_RECIPES {
                return Err(format!("line {at}: more than {MAX_RECIPES} recipes"));
            }
            names.clear();
            recipes.push(Recipe { template: id, steps: Vec::new(), text: String::new() });
            continue;
        }
        let Some(recipe) = recipes.last_mut() else { return Err(format!("line {at}: a step before the first `template`")) };
        if recipe.steps.len() >= MAX_STEPS {
            return Err(format!("line {at}: the recipe for `{}` has more than {MAX_STEPS} steps", recipe.template));
        }
        let known = |word: &str| -> Result<String, String> {
            let word = name(word, at)?;
            if names.contains(&word) { Ok(word) } else { Err(format!("line {at}: no shape is called `{word}` yet")) }
        };
        let step = match w.as_slice() {
            ["drop", shape, master, x, y] => {
                Step::Drop { name: name(shape, at)?, master: (*master).to_owned(), x: number(x, at)?, y: number(y, at)? }
            }
            ["size", shape, width, height] => Step::Size { name: known(shape)?, width: side(width, at)?, height: side(height, at)? },
            ["link", from, to] => Step::Link { from: known(from)?, to: known(to)?, master: None },
            ["link", from, to, master] => Step::Link { from: known(from)?, to: known(to)?, master: Some((*master).to_owned()) },
            ["line", shape, master, x1, y1, x2, y2] => Step::Line {
                name: name(shape, at)?,
                master: (*master).to_owned(),
                from: (number(x1, at)?, number(y1, at)?),
                to: (number(x2, at)?, number(y2, at)?),
            },
            ["cell", shape, cell, _, ..] => Step::Cell { name: known(shape)?, cell: (*cell).to_owned(), formula: rest_after(line, 3) },
            ["name", shape, id] => Step::Name {
                name: name(shape, at)?,
                id: id.parse().ok().filter(|n| *n > 0).ok_or_else(|| format!("line {at}: `{id}` is not the ID of a shape"))?,
            },
            ["run", command, _, ..] => Step::Run { command: (*command).to_owned(), params: rest_after(line, 2) },
            _ => return Err(format!("line {at}: `{}` is no step of a recipe", w.join(" "))),
        };
        if let Step::Drop { name: given, .. } | Step::Line { name: given, .. } | Step::Name { name: given, .. } = &step
            && !names.insert(given.clone())
        {
            return Err(format!("line {at}: a second shape called `{given}`"));
        }
        recipe.text.push_str(&w.join(" "));
        recipe.text.push('\n');
        recipe.steps.push(step);
    }
    if let Some(empty) = recipes.iter().find(|r| r.steps.is_empty()) {
        return Err(format!("the recipe for `{}` has no step", empty.template));
    }
    Ok(recipes)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    #[test]
    fn a_recipe_is_read_step_by_step_with_its_comments_left_out() {
        let text = "# the file's words\n\ntemplate basic_flowchart\n  # a comment\ndrop start terminator 2 7.5\ndrop step process 2 6.25\nsize step 1.5 -\n\
                    link start step\nlink step start flowchart.connector\nline wall walls.wall 0 0 3 0\ncell step FillForegnd RGB(1, 2, 3)\n\
                    cell step LineColor #336699\nname seed 1\nrun swimlane.create {\"id\": \"@step\", \"lanes\": 2}\n";
        let recipes = parse(text).unwrap();
        assert_eq!(recipes.len(), 1);
        let r = &recipes[0];
        assert_eq!(r.template, "basic_flowchart");
        assert_eq!(
            r.steps,
            [
                Step::Drop { name: "start".into(), master: "terminator".into(), x: 2.0, y: 7.5 },
                Step::Drop { name: "step".into(), master: "process".into(), x: 2.0, y: 6.25 },
                Step::Size { name: "step".into(), width: Some(1.5), height: None },
                Step::Link { from: "start".into(), to: "step".into(), master: None },
                Step::Link { from: "step".into(), to: "start".into(), master: Some("flowchart.connector".into()) },
                Step::Line { name: "wall".into(), master: "walls.wall".into(), from: (0.0, 0.0), to: (3.0, 0.0) },
                Step::Cell { name: "step".into(), cell: "FillForegnd".into(), formula: "RGB(1, 2, 3)".into() },
                Step::Cell { name: "step".into(), cell: "LineColor".into(), formula: "#336699".into() },
                Step::Name { name: "seed".into(), id: 1 },
                Step::Run { command: "swimlane.create".into(), params: "{\"id\": \"@step\", \"lanes\": 2}".into() },
            ]
        );
        assert!(r.text.starts_with("drop start terminator 2 7.5\ndrop step process 2 6.25\n"), "{}", r.text);
        assert!(!r.text.contains("comment") && r.text.contains("#336699"), "the comments are not part of the recipe, and a colour is: {}", r.text);
        assert_eq!(r.steps[0].master(), Some("terminator"));
        assert_eq!(r.steps[4].master(), Some("flowchart.connector"));
        assert_eq!(r.steps[3].master(), None);
    }

    #[test]
    fn a_comment_or_a_space_changes_no_recipe_and_a_word_does() {
        let a = parse("template t\ndrop a process 1 1\n").unwrap();
        let b = parse("# x\ntemplate t\n  drop  a   process 1 1   \n   # y\n").unwrap();
        let c = parse("template t\ndrop a process 1 2\n").unwrap();
        assert_eq!(a[0].text, b[0].text);
        assert_ne!(a[0].text, c[0].text);
    }

    #[test]
    fn a_fault_in_the_file_is_refused_naming_its_line() {
        for (text, said) in [
            ("drop a process 1 1\n", "line 1: a step before the first `template`"),
            ("template t\ndrop a process one 1\n", "line 2: `one` is not a number"),
            ("template t\ndrop a process 1 NaN\n", "line 2: `NaN` is not a length"),
            ("template t\ndrop a process 1 1e9\n", "line 2: `1e9` is not a length"),
            ("template t\nlink a b\n", "line 2: no shape is called `a` yet"),
            ("template t\ndrop a process 1 1\ndrop a process 2 2\n", "line 3: a second shape called `a`"),
            ("template t\ndrop a process 1 1\nsize a 0 1\n", "line 3: a size of `0` inches"),
            ("template t\ndrop a process 1 1\ntemplate t\ndrop b process 1 1\n", "line 3: a second recipe for `t`"),
            ("template t\nfly a\n", "line 2: `fly a` is no step"),
            ("template t\nname a 0\n", "line 2: `0` is not the ID of a shape"),
            ("template t\nname a x\n", "line 2: `x` is not the ID of a shape"),
            ("template t\ndrop a/b process 1 1\n", "line 2: `a/b` is not a name"),
            ("template t\n", "the recipe for `t` has no step"),
            ("template t\ndrop a process 1 1\ntemplate u\n", "the recipe for `u` has no step"),
        ] {
            let why = parse(text).unwrap_err();
            assert!(why.contains(said), "{text:?}: {why}");
        }
        let long: String = std::iter::once("template t\n".to_owned()).chain((0..=MAX_STEPS).map(|n| format!("drop s{n} process 1 1\n"))).collect();
        assert!(parse(&long).unwrap_err().contains("more than 64 steps"));
        assert!(parse(&"#".repeat(MAX_BYTES + 1)).unwrap_err().contains("at most"));
    }

    #[test]
    fn names_belong_to_their_own_recipe() {
        let text = "template t\ndrop a process 1 1\ntemplate u\ndrop a process 1 1\nlink a a\n";
        assert_eq!(parse(text).unwrap().len(), 2, "each recipe has its own names");
        assert!(parse("template t\ndrop a process 1 1\ntemplate u\nlink a a\n").unwrap_err().contains("line 4: no shape is called `a`"));
    }
}
