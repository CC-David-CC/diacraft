//! The labels and keys of the window's controls and of the registered commands, for the site's help pages: a `ctl:` or `cmd:` link reads there as the control's or the
//! command's label and the keys of both platforms (design section 2.3). They are read from the source as text, as the check's `Known::scan` reads the names, so that this
//! tool needs none of the window's or the engine's code.
//!
//! Where a key comes from, in the order the window gives it: the registry's own key (`cmd!` and `UiCommand`), else a second key of the window's table (`ALSO`); a command
//! run with a value takes the key of the window's table for that value (`WINDOW_KEYS`); a window command that stands for an engine command takes the engine's key
//! (`ENGINE_KEYS_FOR_THE_WINDOW`); and on a Mac the Mac's own key replaces another's (`MAC_KEYS`).

use std::collections::BTreeMap;
use std::path::Path;

use diacraft_help::chord::{Chord, Platform};
use serde_json::Value;

/// The ribbon's declarations.
const RIBBON: &str = "crates/ui-egui/src/ribbon/spec.rs";
/// The window's commands.
const WINDOW_COMMANDS: &str = "crates/ui-egui/src/commands.rs";
/// The window's key tables.
const SHORTCUTS: &str = "crates/ui-egui/src/shortcuts.rs";
/// The folder of the engine's commands.
const ENGINE_COMMANDS: &str = "crates/engine/src/cmd";
/// The most bytes of one source file that is read.
const MAX_SOURCE_BYTES: u64 = 4 * 1024 * 1024;
/// The fewest of each the scan of the real source accepts: fewer means a declaration changed its shape and the scan sees nothing, which would print every link bare.
const FLOOR_CONTROLS: usize = 200;
const FLOOR_COMMANDS: usize = 150;
const FLOOR_KEYED: usize = 20;
const FLOOR_VALUE_KEYS: usize = 10;

/// The texts the labels and keys are read from.
#[derive(Debug, Default)]
pub struct Sources {
    /// The ribbon's declarations.
    pub ribbon: String,
    /// The window's commands.
    pub window_commands: String,
    /// The window's key tables.
    pub shortcuts: String,
    /// Every file of the engine's commands.
    pub engine: Vec<String>,
}

/// What a link to a control or a command reads as.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The label, where the source gives one.
    pub label: Option<String>,
    /// The key as Windows and Linux write it.
    pub pc: Option<String>,
    /// The key as a Mac writes it.
    pub mac: Option<String>,
}

#[derive(Debug, Default, Clone)]
struct Command {
    label: Option<String>,
    key: Option<String>,
}

#[derive(Debug, Default, Clone)]
struct Control {
    label: Option<String>,
    command: Option<String>,
    args: Option<Value>,
}

/// The labels and keys.
#[derive(Debug, Default)]
pub struct Keys {
    commands: BTreeMap<String, Command>,
    controls: BTreeMap<String, Control>,
    /// (command, value, key) of the window's table.
    values: Vec<(String, Value, String)>,
    /// The window command that stands for an engine command, to that engine command.
    stands_for: BTreeMap<String, String>,
    /// (command, key elsewhere, key on a Mac).
    mac: Vec<(String, String, String)>,
}

impl Keys {
    /// Reads the repository at `root`.
    pub fn scan(root: &Path) -> Result<Keys, String> {
        let engine = root.join(ENGINE_COMMANDS);
        let mut files: Vec<_> = std::fs::read_dir(&engine)
            .map_err(|e| format!("help: cannot list {ENGINE_COMMANDS}: {e}"))?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|x| x == "rs"))
            .collect();
        files.sort();
        let sources = Sources {
            ribbon: read(&root.join(RIBBON))?,
            window_commands: read(&root.join(WINDOW_COMMANDS))?,
            shortcuts: read(&root.join(SHORTCUTS))?,
            engine: files.iter().map(|p| read(p)).collect::<Result<_, _>>()?,
        };
        let keys = Keys::from_sources(&sources);
        let keyed = keys.commands.values().filter(|c| c.key.is_some()).count();
        for (what, count, floor) in [
            ("controls", keys.controls.len(), FLOOR_CONTROLS),
            ("commands", keys.commands.len(), FLOOR_COMMANDS),
            ("commands with a key", keyed, FLOOR_KEYED),
            ("keys that carry a value", keys.values.len(), FLOOR_VALUE_KEYS),
        ] {
            if count < floor {
                return Err(format!(
                    "help: the scan of the source found only {count} {what} (at least {floor} are expected): a declaration changed its shape, so update the scan in xtask/src/help/keys.rs"
                ));
            }
        }
        Ok(keys)
    }

    /// Reads the declarations of `sources`.
    pub fn from_sources(sources: &Sources) -> Keys {
        let mut keys = Keys::default();
        for text in &sources.engine {
            keys.engine_commands(text);
        }
        keys.window_commands(&sources.window_commands);
        keys.key_tables(&sources.shortcuts);
        keys.ribbon(&sources.ribbon);
        keys
    }

    /// What a `cmd:` link to `id` reads as.
    pub fn command(&self, id: &str) -> Shown {
        let label = self.commands.get(id).and_then(|c| c.label.clone());
        let (pc, mac) = self.keys_of(id, None);
        Shown { label, pc, mac }
    }

    /// What a `ctl:` link to `id` reads as.
    pub fn control(&self, id: &str) -> Shown {
        let Some(control) = self.controls.get(id) else { return Shown::default() };
        let (pc, mac) = control.command.as_deref().map_or((None, None), |command| self.keys_of(command, control.args.as_ref()));
        Shown { label: control.label.clone(), pc, mac }
    }

    /// The key of a command run with `value`, as both platforms write it.
    fn keys_of(&self, id: &str, value: Option<&Value>) -> (Option<String>, Option<String>) {
        let empty = value.is_none_or(|v| v.as_object().is_some_and(serde_json::Map::is_empty));
        let from_value = |v: &Value| self.values.iter().find(|(c, wanted, _)| c == id && wanted == v).map(|(.., k)| (id.to_owned(), k.clone()));
        let found = if empty {
            self.commands
                .get(id)
                .and_then(|c| c.key.clone())
                .map(|k| (id.to_owned(), k))
                .or_else(|| from_value(&Value::Object(serde_json::Map::new())))
                .or_else(|| {
                    let engine = self.stands_for.get(id)?;
                    self.commands.get(engine).and_then(|c| c.key.clone()).map(|k| (engine.clone(), k))
                })
        } else {
            value.and_then(from_value)
        };
        let Some((owner, key)) = found else { return (None, None) };
        let mac = self.mac.iter().find(|(c, elsewhere, _)| *c == owner && *elsewhere == key).map_or(key.as_str(), |(.., mac)| mac.as_str());
        (shown(&key, Platform::Windows), shown(mac, Platform::Mac))
    }

    fn engine_commands(&mut self, text: &str) {
        for open in calls(text, "cmd!") {
            let Some(parts) = arguments(text, open) else { continue };
            let Some(first) = parts.first() else { continue };
            let id = code(first);
            let id = id.strip_prefix("query ").unwrap_or(id);
            let Some(id) = literal(id) else { continue };
            let label = parts.get(1).and_then(|p| literal(p));
            let key = parts.get(3).and_then(|p| some(p));
            self.commands.insert(id, Command { label, key });
        }
    }

    fn window_commands(&mut self, text: &str) {
        for at in places(text, "UiCommand {") {
            let open = at + "UiCommand ".len();
            let Some(close) = closing(text, open) else { continue };
            let Some(body) = text.get(open + 1..close) else { continue };
            let (mut id, mut label, mut key) = (None, None, None);
            for field in split(body) {
                let field = code(field);
                if let Some(v) = field.strip_prefix("id:") {
                    id = literal(v);
                } else if let Some(v) = field.strip_prefix("label:") {
                    label = literal(v);
                } else if let Some(v) = field.strip_prefix("shortcut:") {
                    key = some(v);
                }
            }
            if let Some(id) = id {
                self.commands.insert(id, Command { label, key });
            }
        }
    }

    fn key_tables(&mut self, text: &str) {
        for [command, key] in tuples::<2>(text, "ALSO") {
            // A second key is the key of a command that has none of its own.
            let entry = self.commands.entry(command).or_default();
            entry.key.get_or_insert(key);
        }
        for [command, elsewhere, mac] in tuples::<3>(text, "MAC_KEYS") {
            self.mac.push((command, elsewhere, mac));
        }
        for [engine, window, _source] in tuples::<3>(text, "ENGINE_KEYS_FOR_THE_WINDOW") {
            self.stands_for.insert(window, engine);
        }
        let Some(table) = array(text, "WINDOW_KEYS") else { return };
        for open in calls(table, "key") {
            let Some(parts) = arguments(table, open) else { continue };
            let (Some(key), Some(command), Some(params)) =
                (parts.first().and_then(|p| literal(p)), parts.get(1).and_then(|p| literal(p)), parts.get(2).and_then(|p| literal(p)))
            else {
                continue;
            };
            if let Ok(value) = serde_json::from_str(&params) {
                self.values.push((command, value, key));
            }
        }
    }

    fn ribbon(&mut self, text: &str) {
        for open in calls(text, "c") {
            let Some(close) = closing(text, open) else { continue };
            let Some(parts) = arguments(text, open) else { continue };
            let Some(id) = parts.first().and_then(|p| literal(p)) else { continue };
            let mut control = Control::default();
            let mut at = close + 1;
            while let Some((method, parts, next)) = method_call(text, at) {
                let first = parts.first().and_then(|p| literal(p));
                match method {
                    "l" | "g" => control.label = first,
                    "cmd" => control.command = first,
                    "cmd_with" => {
                        control.command = first;
                        control.args = parts.get(1).and_then(|p| literal(p)).and_then(|t| serde_json::from_str(&t).ok());
                    }
                    _ => {}
                }
                at = next;
            }
            // A control of two places is one control: the first declaration that runs something says what it does.
            let known = self.controls.entry(id).or_insert_with(|| control.clone());
            if known.command.is_none() && control.command.is_some() {
                known.command = control.command;
                known.args = control.args;
            }
            if known.label.is_none() {
                known.label = control.label;
            }
        }
    }
}

/// A key as a platform writes it, `None` for a key the help format does not name.
fn shown(key: &str, platform: Platform) -> Option<String> {
    Chord::parse(key).map(|c| c.display(platform))
}

fn read(path: &Path) -> Result<String, String> {
    use std::io::Read as _;
    let mut text = String::new();
    std::fs::File::open(path)
        .and_then(|f| f.take(MAX_SOURCE_BYTES + 1).read_to_string(&mut text))
        .map_err(|e| format!("help: cannot read {}: {e}", path.display()))?;
    if text.len() as u64 > MAX_SOURCE_BYTES {
        return Err(format!("help: {} is more than {MAX_SOURCE_BYTES} bytes", path.display()));
    }
    Ok(text)
}

// ------------------------------------------------------------------------------------------------ reading Rust as text

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// The index just past the comment, string or character literal that starts at `i`, or `None` when none starts there.
fn skip_atom(b: &[u8], i: usize) -> Option<usize> {
    let at = |n: usize| b.get(n).copied();
    match at(i)? {
        b'/' if at(i + 1) == Some(b'/') => Some(b.get(i..).and_then(|r| r.iter().position(|&c| c == b'\n')).map_or(b.len(), |n| i + n)),
        b'/' if at(i + 1) == Some(b'*') => Some(b.get(i + 2..).and_then(|r| r.windows(2).position(|w| w == b"*/")).map_or(b.len(), |n| i + 4 + n)),
        b'"' => {
            let mut j = i + 1;
            while let Some(c) = at(j) {
                match c {
                    b'\\' => j += 2,
                    b'"' => return Some(j + 1),
                    _ => j += 1,
                }
            }
            Some(b.len())
        }
        b'r' if i == 0 || !at(i - 1).is_some_and(is_ident) => {
            let hashes = b.get(i + 1..).map_or(0, |r| r.iter().take_while(|&&c| c == b'#').count());
            if at(i + 1 + hashes) != Some(b'"') {
                return None;
            }
            let mut end = vec![b'"'];
            end.resize(hashes + 1, b'#');
            let start = i + 2 + hashes;
            Some(b.get(start..).and_then(|r| r.windows(end.len()).position(|w| w == end.as_slice())).map_or(b.len(), |n| start + n + end.len()))
        }
        // A character literal; a lifetime has no closing quote near and is not skipped.
        b'\'' => {
            if at(i + 1) == Some(b'\\') {
                b.get(i + 3..).and_then(|r| r.iter().position(|&c| c == b'\'')).map(|n| i + 4 + n)
            } else {
                (2..=5).find(|&n| at(i + n) == Some(b'\'')).map(|n| i + n + 1)
            }
        }
        _ => None,
    }
}

/// The index of the bracket that closes the one at `open`.
fn closing(text: &str, open: usize) -> Option<usize> {
    let b = text.as_bytes();
    let mut depth = 0usize;
    let mut i = open;
    while i < b.len() {
        if let Some(next) = skip_atom(b, i) {
            i = next;
            continue;
        }
        match b.get(i) {
            Some(b'(' | b'[' | b'{') => depth += 1,
            Some(b')' | b']' | b'}') => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

/// The parts of `text` between its commas at the top level.
fn split(text: &str) -> Vec<&str> {
    let b = text.as_bytes();
    let (mut parts, mut depth, mut start, mut i) = (Vec::new(), 0usize, 0usize, 0usize);
    while i < b.len() {
        if let Some(next) = skip_atom(b, i) {
            i = next;
            continue;
        }
        match b.get(i) {
            Some(b'(' | b'[' | b'{') => depth += 1,
            Some(b')' | b']' | b'}') => depth = depth.saturating_sub(1),
            Some(b',') if depth == 0 => {
                parts.push(text.get(start..i).unwrap_or_default());
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    let last = text.get(start..).unwrap_or_default();
    if !code(last).is_empty() {
        parts.push(last);
    }
    parts
}

/// `part` without the white space and comments before it and the white space after it.
fn code(part: &str) -> &str {
    let mut rest = part.trim_start();
    while rest.starts_with("//") || rest.starts_with("/*") {
        let Some(next) = skip_atom(rest.as_bytes(), 0) else { break };
        rest = rest.get(next..).unwrap_or_default().trim_start();
    }
    rest.trim_end()
}

/// The parts of the call whose `(` is at `open`.
fn arguments(text: &str, open: usize) -> Option<Vec<&str>> {
    let close = closing(text, open)?;
    Some(split(text.get(open + 1..close)?))
}

/// The value of a string literal that is the whole of `part`.
fn literal(part: &str) -> Option<String> {
    let part = code(part);
    if let Some(rest) = part.strip_prefix('r') {
        let hashes = rest.bytes().take_while(|&c| c == b'#').count();
        let inner = rest.get(hashes..)?.strip_prefix('"')?;
        let mut end = String::from("\"");
        end.extend(std::iter::repeat_n('#', hashes));
        return inner.strip_suffix(end.as_str()).map(str::to_owned);
    }
    let inner = part.strip_prefix('"')?.strip_suffix('"')?;
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return None,
            '\\' => match chars.next()? {
                c @ ('"' | '\\' | '\'') => out.push(c),
                'n' => out.push('\n'),
                't' => out.push('\t'),
                _ => return None,
            },
            c => out.push(c),
        }
    }
    Some(out)
}

/// The literal inside `Some("…")`.
fn some(part: &str) -> Option<String> {
    literal(code(part).strip_prefix("Some(")?.strip_suffix(')')?)
}

/// Where `what` stands in `text` outside comments and literals, not inside a longer name.
fn places(text: &str, what: &str) -> Vec<usize> {
    let b = text.as_bytes();
    let (mut found, mut i) = (Vec::new(), 0usize);
    while i < b.len() {
        if let Some(next) = skip_atom(b, i) {
            i = next;
            continue;
        }
        let before = i.checked_sub(1).and_then(|j| b.get(j)).copied();
        if b.get(i..).is_some_and(|r| r.starts_with(what.as_bytes())) && !before.is_some_and(|c| is_ident(c) || c == b'.') {
            found.push(i);
        }
        i += 1;
    }
    found
}

/// The `(` of each call of `name`.
fn calls(text: &str, name: &str) -> Vec<usize> {
    places(text, &format!("{name}(")).into_iter().map(|at| at + name.len()).collect()
}

/// The `.name(…)` that follows `at`, after white space and comments: the name, its parts, and where it ends.
fn method_call(text: &str, at: usize) -> Option<(&str, Vec<&str>, usize)> {
    let b = text.as_bytes();
    let mut i = at;
    loop {
        if b.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        } else if b.get(i) == Some(&b'/') {
            i = skip_atom(b, i)?;
        } else {
            break;
        }
    }
    if b.get(i) != Some(&b'.') {
        return None;
    }
    let start = i + 1;
    let len = b.get(start..)?.iter().take_while(|&&c| is_ident(c)).count();
    let open = start + len;
    if len == 0 || b.get(open) != Some(&b'(') {
        return None;
    }
    let close = closing(text, open)?;
    Some((text.get(start..open)?, split(text.get(open + 1..close)?), close + 1))
}

/// The inside of the array of the constant `name`: `const NAME: … = &[ … ]`.
fn array<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let at = *places(text, &format!("const {name}:")).first()?;
    let equals = at + text.get(at..)?.find('=')?;
    let open = equals + text.get(equals..)?.find('[')?;
    let close = closing(text, open)?;
    text.get(open + 1..close)
}

/// The tuples of `N` string literals of the array of the constant `name`.
fn tuples<const N: usize>(text: &str, name: &str) -> Vec<[String; N]> {
    let Some(table) = array(text, name) else { return Vec::new() };
    split(table)
        .into_iter()
        .filter_map(|entry| {
            let entry = code(entry).strip_prefix('(')?.strip_suffix(')')?;
            let values: Vec<String> = split(entry).into_iter().map(literal).collect::<Option<_>>()?;
            <[String; N]>::try_from(values).ok()
        })
        .collect()
}
