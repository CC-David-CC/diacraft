//! The help topic What's New, made from the release notes of the site's changelog and committed, so the program shows them with no network.
//!
//! `cargo xtask help --write` takes the `<section id="release-X-Y-Z">` of `site/changelog.html` for the workspace's version and the two releases after it on the page (the
//! two before it in time), turns their headings, paragraphs, lists and links into Help Markdown and writes [`WHATS_NEW`]. `cargo xtask help check` fails while the file is
//! not what the changelog says. Release dates are left out: the website has them, and the topic then does not change when a date is written at the tag.
//!
//! **Names.** The window may name another program only in the file-type labels of `xtask/src/brands.rs`, and the notes name some. [`REWRITES`] says them in neutral
//! words, and a note that still holds a name after that is refused (add a rewrite, or write the note without the name).
//!
//! **Only what it knows.** An element, an entity or a shape of block it does not know is an error and nothing is written, so no part of a note is lost in silence.

use std::collections::BTreeSet;
use std::io::Read;
use std::path::Path;

use crate::{brands, version};

/// Where the topic is written, from the repository's root.
pub const WHATS_NEW: &str = "help/topics/generated/whats-new.md";

/// The release notes it is made from.
const CHANGELOG: &str = "site/changelog.html";

/// The website, which a link that is a path of it goes to.
const SITE: &str = "https://diacraft.dev";

/// The most bytes of the changelog that are read.
const MAX_CHANGELOG_BYTES: u64 = 4 * 1024 * 1024;

/// How many releases the topic holds: the version and the two before it.
const RELEASES: usize = 3;

/// The most releases of the changelog that are read.
const MAX_SECTIONS: usize = 500;

/// The deepest an inline element is nested in another.
const MAX_INLINE_DEPTH: usize = 8;

/// The words said for the names the window may not say, in the order they are applied (the longer phrases come first). The rewrites of the one name that no file of the
/// project may spell out (the public tree refuses it) are [`other_rewrites`].
const REWRITES: &[(&str, &str)] = &[
    ("draw.io diagrams (`.drawio`)", ".drawio diagrams"), // brand-ok: rewritten
    ("draw.io diagrams (.drawio)", ".drawio diagrams"),   // brand-ok: rewritten
    ("in draw.io, its desktop app included,", "in a .drawio editor, its desktop app included,"), // brand-ok: rewritten
    ("copied in draw.io", "copied in a .drawio editor"),  // brand-ok: rewritten
    ("saved files in draw.io", "saved files in a .drawio editor"), // brand-ok: rewritten
    ("for draw.io and", "for .drawio editors and"),       // brand-ok: rewritten
    ("draw.io", ".drawio"),                               // brand-ok: rewritten
    ("\u{2714}", "a check mark"),
];

/// The rewrites of the name the project's own files never spell out: it is taken from the brands list at run time and written as the notes write it, with a capital.
fn other_rewrites() -> Vec<(String, &'static str)> {
    let Some(name) = brands::DENY.iter().find(|name| name.starts_with("vis")) else { return Vec::new() };
    let mut letters = name.chars();
    let shown = letters.next().map(|first| first.to_uppercase().collect::<String>() + letters.as_str()).unwrap_or_default();
    vec![
        (format!("{shown} and third-party VSDX"), "VSDX"),
        (format!("opened in {shown}"), "opened in other programs"),
        (format!("in {shown}"), "in other programs"),
        (format!("{shown} warnings"), "other programs' warnings"),
    ]
}

// ------------------------------------------------------------------------------------------------ the commands

/// Why the committed topic is not what the changelog says now, or `None`.
pub fn stale(root: &Path) -> Result<Option<String>, String> {
    let made = made_for(root)?;
    let held = std::fs::read_to_string(root.join(WHATS_NEW)).ok().map(|text| text.replace("\r\n", "\n"));
    Ok((held.as_deref() != Some(made.as_str()))
        .then(|| format!("{WHATS_NEW}: is not what {CHANGELOG} says of this version: run `cargo xtask help --write`")))
}

/// Writes the topic when it differs from what is committed: whether it was written.
pub fn write(root: &Path) -> Result<bool, String> {
    if stale(root)?.is_none() {
        return Ok(false);
    }
    let path = root.join(WHATS_NEW);
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("help: cannot make {}: {e}", folder.display()))?;
    }
    std::fs::write(&path, made_for(root)?).map_err(|e| format!("help: cannot write {WHATS_NEW}: {e}"))?;
    Ok(true)
}

/// The topic of the repository at `root`.
fn made_for(root: &Path) -> Result<String, String> {
    let manifest = std::fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("help: cannot read Cargo.toml: {e}"))?;
    let version = version::read(&manifest)?;
    let mut text = String::new();
    std::fs::File::open(root.join(CHANGELOG))
        .and_then(|f| f.take(MAX_CHANGELOG_BYTES + 1).read_to_string(&mut text))
        .map_err(|e| format!("help: cannot read {CHANGELOG}: {e}"))?;
    if u64::try_from(text.len()).unwrap_or(u64::MAX) > MAX_CHANGELOG_BYTES {
        return Err(format!("help: {CHANGELOG} is more than {MAX_CHANGELOG_BYTES} bytes"));
    }
    topic(&text, &version)
}

// ------------------------------------------------------------------------------------------------ the topic

/// The topic of `version` from the text of the changelog page.
pub fn topic(changelog: &str, version: &str) -> Result<String, String> {
    let wanted = core_of(version).ok_or_else(|| format!("help: `{version}` is not a version"))?;
    let sections = sections(changelog)?;
    let at = sections
        .iter()
        .position(|s| s.version == wanted)
        .ok_or_else(|| format!("help: {CHANGELOG} has no section for the release {version}: write its notes before the version is set"))?;
    let mut body = format!(
        "These are the notes of DiaCraft {} and of the releases before it. [All release notes]({SITE}/changelog) are on the website.\n",
        dotted(wanted)
    );
    for section in sections.iter().skip(at).take(RELEASES) {
        release(section, &mut body)?;
    }
    for (from, to) in REWRITES.iter().map(|(from, to)| ((*from).to_owned(), *to)).chain(other_rewrites()) {
        body = body.replace(&from, to);
    }
    let text = format!(
        "---\nid: whats-new\ntitle: What's New\nsummary: The release notes of DiaCraft {} and of the versions before it.\nkeywords: what's new, new, release, release notes, changes, changelog, version, update, updated\nunlisted: yes\nsite: no\n---\n{body}",
        dotted(wanted)
    );
    checked(text)
}

/// Whether the window's bundled faces draw `c`: ASCII, Latin-1, the quotes, dashes and ellipsis of General Punctuation, and the arrows. Any other character is a box in the
/// Help pane.
fn drawable(c: char) -> bool {
    c.is_ascii() || matches!(c, '\u{a0}'..='\u{ff}' | '\u{2010}'..='\u{2027}' | '\u{2190}'..='\u{2195}')
}

/// The topic, once it is held to the rules every topic is held to: the program's parser, the names the window may say and the characters it can draw.
fn checked(text: String) -> Result<String, String> {
    let odd: BTreeSet<char> = text.chars().filter(|c| !drawable(*c)).collect();
    if !odd.is_empty() {
        let listed: Vec<String> = odd.iter().map(|c| format!("{c} (U+{:04X})", u32::from(*c))).collect();
        return Err(format!(
            "help: the release notes hold characters the window's faces do not draw: {}; add a rewrite in xtask/src/help/whatsnew.rs or write the note without them",
            listed.join(", ")
        ));
    }
    let parsed =
        diacraft_help::parse(&text).map_err(|p| format!("help: the release notes do not make a topic: line {}: {}", p.line, p.code.words()))?;
    if let Some(p) = parsed.problems.first() {
        return Err(format!("help: the release notes do not make a topic: line {}: {} ({})", p.line, p.code.words(), p.detail));
    }
    let names: Vec<String> =
        brands::scan_text(WHATS_NEW, &text).iter().map(|hit| format!("line {}: `{}` in \"{}\"", hit.line, hit.term, hit.context)).collect();
    if !names.is_empty() {
        return Err(format!(
            "help: the release notes hold names the window may not say; add a rewrite in xtask/src/help/whatsnew.rs or write the note without them:\n  {}",
            names.join("\n  ")
        ));
    }
    Ok(text)
}

// ------------------------------------------------------------------------------------------------ the page

/// One release of the changelog: its version and what is between its tags.
struct Section<'a> {
    version: (u32, u32, u32),
    body: &'a str,
}

/// The three numbers of `version`, without what follows a `-` or a `+`.
fn core_of(version: &str) -> Option<(u32, u32, u32)> {
    let mut parts = version.split(['-', '+']).next()?.split('.');
    let mut number = || parts.next().filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))?.parse::<u32>().ok();
    let found = (number()?, number()?, number()?);
    parts.next().is_none().then_some(found)
}

fn dotted((a, b, c): (u32, u32, u32)) -> String {
    format!("{a}.{b}.{c}")
}

/// The release sections of the page, in the page's order (the newest first).
fn sections(page: &str) -> Result<Vec<Section<'_>>, String> {
    const OPEN: &str = "<section id=\"release-";
    let mut found = Vec::new();
    let mut rest = page;
    while let Some(at) = rest.find(OPEN) {
        if found.len() >= MAX_SECTIONS {
            return Err(format!("help: {CHANGELOG} has more than {MAX_SECTIONS} releases"));
        }
        let after = rest.get(at + OPEN.len()..).unwrap_or_default();
        let (id, tail) = after.split_once('"').ok_or("help: a release section's id is not closed")?;
        let version = core_of(&id.replace('-', ".")).ok_or_else(|| format!("help: `release-{id}` names no version"))?;
        let (_, inside) = tail.split_once('>').ok_or_else(|| format!("help: the section of {id} is not closed"))?;
        let (body, next) = inside.split_once("</section>").ok_or_else(|| format!("help: the section of {id} is not closed"))?;
        if body.contains("<section") {
            return Err(format!("help: the section of {id} holds another section"));
        }
        found.push(Section { version, body });
        rest = next;
    }
    Ok(found)
}

// ------------------------------------------------------------------------------------------------ the markup

#[derive(Debug)]
enum Token {
    Text(String),
    Open { name: String, attrs: Vec<(String, String)> },
    Close(String),
}

/// The tags and the text of `html`, with the entities read and each run of white space as one space.
fn tokens(html: &str) -> Result<Vec<Token>, String> {
    let mut out = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        if let Some(after) = rest.strip_prefix("<!--") {
            let (_, next) = after.split_once("-->").ok_or("help: a comment of the release notes is not closed")?;
            rest = next;
        } else if let Some(after) = rest.strip_prefix('<') {
            let (tag, next) = after.split_once('>').ok_or("help: a `<` of the release notes starts no tag")?;
            out.push(tag_of(tag)?);
            rest = next;
        } else {
            let end = rest.find('<').unwrap_or(rest.len());
            let (text, next) = rest.split_at(end);
            out.push(Token::Text(words(text)?));
            rest = next;
        }
    }
    Ok(out)
}

/// What is between the `<` and the `>` of a tag.
fn tag_of(tag: &str) -> Result<Token, String> {
    let bad = || format!("help: `<{tag}>` of the release notes is not a tag this reads");
    if let Some(name) = tag.strip_prefix('/') {
        return Ok(Token::Close(name.trim().to_owned()));
    }
    let tag = tag.trim_end().trim_end_matches('/');
    let (name, mut rest) = tag.split_once(char::is_whitespace).unwrap_or((tag, ""));
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_alphanumeric()) {
        return Err(bad());
    }
    let mut attrs = Vec::new();
    loop {
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        let (key, after) = rest.split_once("=\"").ok_or_else(bad)?;
        let (value, next) = after.split_once('"').ok_or_else(bad)?;
        attrs.push((key.trim().to_owned(), words(value)?));
        rest = next;
    }
    Ok(Token::Open { name: name.to_owned(), attrs })
}

/// `text` with its entities read and each run of white space as one space.
fn words(text: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if c == '&' {
            let (name, next) = rest.get(1..).and_then(|r| r.split_once(';')).ok_or("help: a `&` of the release notes starts no entity")?;
            out.push(entity(name)?);
            rest = next;
        } else if c.is_ascii_whitespace() {
            if !out.ends_with(' ') {
                out.push(' ');
            }
            rest = rest.get(c.len_utf8()..).unwrap_or_default();
        } else {
            out.push(c);
            rest = rest.get(c.len_utf8()..).unwrap_or_default();
        }
    }
    Ok(out)
}

fn entity(name: &str) -> Result<char, String> {
    let named = match name {
        "amp" => Some('&'),
        "lt" => Some('<'),
        "gt" => Some('>'),
        "quot" => Some('"'),
        "apos" => Some('\''),
        "nbsp" => Some('\u{a0}'),
        "ndash" => Some('\u{2013}'),
        "mdash" => Some('\u{2014}'),
        "lsquo" => Some('\u{2018}'),
        "rsquo" => Some('\u{2019}'),
        "ldquo" => Some('\u{201c}'),
        "rdquo" => Some('\u{201d}'),
        "hellip" => Some('\u{2026}'),
        "rarr" => Some('\u{2192}'),
        "times" => Some('\u{d7}'),
        _ => None,
    };
    let numbered = || {
        let number = name.strip_prefix('#')?;
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        char::from_u32(code).filter(|c| !c.is_control())
    };
    named.or_else(numbered).ok_or_else(|| format!("help: the entity `&{name};` of the release notes is not one this reads"))
}

// ------------------------------------------------------------------------------------------------ the blocks

/// The tokens of a section, read from the front.
struct Reader {
    tokens: std::vec::IntoIter<Token>,
}

impl Reader {
    fn next(&mut self) -> Option<Token> {
        self.tokens.next()
    }

    /// What is inline up to the closing tag `name`, as Help Markdown.
    fn inline(&mut self, name: &str, depth: usize) -> Result<String, String> {
        if depth > MAX_INLINE_DEPTH {
            return Err("help: the release notes nest too many elements".to_owned());
        }
        let mut out = String::new();
        loop {
            match self.next() {
                None => return Err(format!("help: `<{name}>` of the release notes is not closed")),
                Some(Token::Text(text)) => escaped(&text, &mut out),
                Some(Token::Close(closed)) if closed == name => return Ok(out),
                Some(Token::Close(closed)) => return Err(format!("help: `</{closed}>` stands where `</{name}>` should")),
                Some(Token::Open { name: inner, attrs }) => match inner.as_str() {
                    "strong" => out.push_str(&format!("**{}**", self.inline("strong", depth + 1)?)),
                    "em" => out.push_str(&format!("*{}*", self.inline("em", depth + 1)?)),
                    "code" => out.push_str(&format!("`{}`", self.code()?)),
                    "time" => out.push_str(&self.inline("time", depth + 1)?),
                    "br" => out.push(' '),
                    "a" => {
                        let words = self.inline("a", depth + 1)?;
                        match attrs.iter().find(|(key, _)| key == "href").and_then(|(_, href)| link(href)) {
                            Some(url) => out.push_str(&format!("[{words}]({url})")),
                            None => out.push_str(&words),
                        }
                    }
                    other => return Err(format!("help: the release notes hold `<{other}>`, which the What's New topic does not know")),
                },
            }
        }
    }

    /// The text of a `<code>`, which holds no element and no backtick.
    fn code(&mut self) -> Result<String, String> {
        let text = match self.next() {
            Some(Token::Text(text)) => text,
            _ => return Err("help: a `<code>` of the release notes is empty or holds an element".to_owned()),
        };
        match self.next() {
            Some(Token::Close(name)) if name == "code" && !text.contains('`') => Ok(text),
            _ => Err("help: a `<code>` of the release notes is not closed, or holds a backtick".to_owned()),
        }
    }

    /// The items of a list that ends with `</name>`.
    fn items(&mut self, name: &str) -> Result<Vec<String>, String> {
        let mut items = Vec::new();
        loop {
            match self.next() {
                Some(Token::Text(text)) if text.trim().is_empty() => {}
                Some(Token::Open { name: tag, .. }) if tag == "li" => items.push(block_text(&self.inline("li", 0)?)?),
                Some(Token::Close(closed)) if closed == name => return Ok(items),
                _ => return Err(format!("help: a `<{name}>` of the release notes holds something that is not an item")),
            }
        }
    }
}

/// A block's text, trimmed. One that Help Markdown would read as a list, a heading, a note or a table is refused.
fn block_text(text: &str) -> Result<String, String> {
    let text = text.trim().to_owned();
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    let numbered = digits > 0 && text.get(digits..).is_some_and(|rest| rest.starts_with(". "));
    if numbered || text.starts_with("- ") || text.starts_with(['#', '>', '|']) {
        return Err(format!("help: a paragraph of the release notes starts like a list or a heading: {}", text.chars().take(40).collect::<String>()));
    }
    Ok(text)
}

/// `text` written so that it reads as itself.
fn escaped(text: &str, out: &mut String) {
    for c in text.chars() {
        if matches!(c, '\\' | '*' | '[' | ']' | '`' | '|') {
            out.push('\\');
        }
        out.push(c);
    }
}

/// Where a link of the notes goes in the program: a path of the website, or an address help may open; `None` for any other, whose words stay.
fn link(href: &str) -> Option<String> {
    let url = match href.strip_prefix('/') {
        Some(path) if !path.starts_with('/') => format!("{SITE}/{path}"),
        _ => href.to_owned(),
    };
    diacraft_help::url::allowed(&url).then(|| url.replace('\\', "\\\\").replace('(', "\\(").replace(')', "\\)"))
}

/// Adds the release's headings, paragraphs and lists to `out`.
fn release(section: &Section<'_>, out: &mut String) -> Result<(), String> {
    let (a, b, c) = section.version;
    let mut reader = Reader { tokens: tokens(section.body)?.into_iter() };
    let mut anchors = BTreeSet::new();
    while let Some(token) = reader.next() {
        match token {
            Token::Text(text) if text.trim().is_empty() => {}
            Token::Open { name, attrs } => match name.as_str() {
                "h2" => {
                    let title = block_text(&reader.inline("h2", 0)?)?;
                    out.push_str(&format!("\n## {title} {{#v{a}-{b}-{c}}}\n"));
                }
                "h3" => {
                    let title = block_text(&reader.inline("h3", 0)?)?;
                    let anchor = anchor(&format!("v{a}-{b}-{c}"), &title, &mut anchors);
                    out.push_str(&format!("\n### {title} {{#{anchor}}}\n"));
                }
                "p" => {
                    let date = attrs.iter().any(|(key, value)| key == "class" && value == "release-date");
                    let text = reader.inline("p", 0)?;
                    if !date {
                        out.push_str(&format!("\n{}\n", block_text(&text)?));
                    }
                }
                "ul" | "ol" => {
                    out.push('\n');
                    for (n, item) in reader.items(&name)?.iter().enumerate() {
                        let marker = if name == "ol" { format!("{}.", n + 1) } else { "-".to_owned() };
                        out.push_str(&format!("{marker} {item}\n"));
                    }
                }
                other => return Err(format!("help: the release notes hold `<{other}>`, which the What's New topic does not know")),
            },
            _ => return Err("help: the release notes hold text outside a heading, a paragraph and a list".to_owned()),
        }
    }
    Ok(())
}

/// The anchor of a heading under a release: the release and the heading's words, unique in the topic and at most 64 characters.
fn anchor(release: &str, title: &str, taken: &mut BTreeSet<String>) -> String {
    let words = diacraft_help::md::slug(title);
    let mut base: String = format!("{release}-{words}").chars().take(58).collect();
    base.truncate(base.trim_end_matches('-').len());
    let mut anchor = base.clone();
    let mut n = 2;
    while !taken.insert(anchor.clone()) {
        anchor = format!("{base}-{n}");
        n += 1;
    }
    anchor
}
