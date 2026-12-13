//! Rich text of selected label text: the
//! characters of a range as plain text, as Rich Text Format and as an HTML fragment, through `text.copy` and through the function the window calls.
//!
//! The RTF is read back twice: by DiaCraft's own paste reader (the characters) and by a small reader of this file that says what each stretch is formatted with.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use diacraft_engine::draw::{shown_text_view, text_view};
use diacraft_engine::external::{self, Content, Kind, Read};
use diacraft_engine::formatting::{TextOffers, copy_offers};
use proptest::prelude::*;
use serde_json::json;

use crate::edit::{doc, drop_shape, id_of};
use crate::{bad_params_msg, blank_session, run, snapshot};

/// A rectangle holding `text`.
fn shape_with(text: &str) -> (Session, u32) {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": id, "text": text}));
    (s, id)
}

/// `text.format` of the characters `start..end` of shape `id`.
fn format(s: &mut Session, id: u32, start: usize, end: usize, mut props: serde_json::Value) {
    let map = props.as_object_mut().unwrap();
    map.insert("ids".to_owned(), json!([id]));
    map.insert("start".to_owned(), json!(start));
    map.insert("end".to_owned(), json!(end));
    run(s, "text.format", props);
}

fn offers(s: &Session, id: u32, start: usize, end: usize) -> TextOffers {
    copy_offers(doc(s), 1, id, None, start, end).unwrap_or_else(|p| panic!("{start}..{end}: {}", p.message))
}

/// The characters DiaCraft's own paste reads from `bytes` of `kind`; `None` when it finds nothing to paste.
fn read_back(kind: Kind, bytes: &[u8]) -> Option<String> {
    match external::read(kind, bytes).unwrap() {
        Read::Content(read) => match read.content {
            Content::Text(text) => Some(text.to_string()),
            other => panic!("not text: {other:?}"),
        },
        Read::Nothing(_) => None,
        Read::Skipped(why) => panic!("skipped: {why}"),
    }
}

fn rtf_text(offers: &TextOffers) -> Option<String> {
    read_back(Kind::Rtf, offers.rtf.as_deref().expect("rich text").as_bytes())
}

fn html_text(offers: &TextOffers) -> Option<String> {
    read_back(Kind::Html, offers.html.as_deref().expect("HTML").as_bytes())
}

// ---- a small reader of the writer's own RTF -----------------------------------------------------------------------------------------

/// A stretch of characters and what it is formatted with.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    text: String,
    font: String,
    half_points: i64,
    rgb: (u8, u8, u8),
    bold: bool,
    italic: bool,
    underline: bool,
    /// The paragraph's alignment word: `ql`, `qc`, `qr`, `qj` or `qd`.
    align: String,
    rtl: bool,
}

#[derive(Clone, Default)]
struct State {
    font: i64,
    half_points: i64,
    colour: i64,
    bold: bool,
    italic: bool,
    underline: bool,
    align: String,
    rtl: bool,
    /// `""` for the body, else the destination: `fonttbl` or `colortbl`.
    dest: String,
}

/// Reads what the writer writes: its font and colour tables, its paragraphs and its run groups. A character past ASCII is not expected raw.
fn runs(rtf: &str) -> Vec<Seen> {
    let chars: Vec<char> = rtf.chars().collect();
    let mut at = 0;
    let mut stack: Vec<State> = Vec::new();
    let mut state = State::default();
    let mut fonts: Vec<String> = Vec::new();
    let mut colours: Vec<(u8, u8, u8)> = Vec::new();
    let mut pending = (0u8, 0u8, 0u8);
    let mut out: Vec<Seen> = Vec::new();
    let mut units: Vec<u16> = Vec::new();
    // A `\par` ends the stretch it follows, whatever the next one's format is.
    let mut new_stretch = false;
    while at < chars.len() {
        let c = chars[at];
        at += 1;
        let mut literal = None;
        match c {
            '{' => stack.push(state.clone()),
            '}' => state = stack.pop().expect("balanced braces"),
            '\\' => {
                let next = chars[at];
                if next.is_ascii_alphabetic() {
                    let mut word = String::new();
                    while at < chars.len() && chars[at].is_ascii_alphabetic() {
                        word.push(chars[at]);
                        at += 1;
                    }
                    let mut digits = String::new();
                    while at < chars.len() && (chars[at].is_ascii_digit() || chars[at] == '-') {
                        digits.push(chars[at]);
                        at += 1;
                    }
                    if at < chars.len() && chars[at] == ' ' {
                        at += 1;
                    }
                    let n: i64 = digits.parse().unwrap_or(0);
                    match word.as_str() {
                        "fonttbl" | "colortbl" => state.dest = word,
                        "f" => state.font = n,
                        "fs" => state.half_points = n,
                        "cf" => state.colour = n,
                        "b" => state.bold = true,
                        "i" => state.italic = true,
                        "ul" => state.underline = true,
                        "plain" => (state.bold, state.italic, state.underline) = (false, false, false),
                        "pard" => (state.rtl, state.align) = (false, "ql".to_owned()),
                        "rtlpar" => state.rtl = true,
                        "ql" | "qc" | "qr" | "qj" | "qd" => state.align = word,
                        "red" => pending.0 = u8::try_from(n).unwrap(),
                        "green" => pending.1 = u8::try_from(n).unwrap(),
                        "blue" => pending.2 = u8::try_from(n).unwrap(),
                        "tab" => literal = Some('\t'),
                        "line" => literal = Some('\u{2028}'),
                        "par" => {
                            out.last_mut().expect("a paragraph has characters in these vectors").text.push('\n');
                            new_stretch = true;
                        }
                        "u" => {
                            units.push(u16::try_from((n + 65_536) % 65_536).unwrap());
                            assert_eq!(chars[at], '?', "every \\u has its fallback");
                            at += 1;
                        }
                        _ => {}
                    }
                } else {
                    at += 1;
                    literal = Some(next);
                }
            }
            ';' if state.dest == "colortbl" => colours.push(std::mem::take(&mut pending)),
            ';' if state.dest == "fonttbl" => {}
            other => literal = Some(other),
        }
        let decoded: Vec<char> = if units.is_empty() || (0xD800..0xDC00).contains(units.last().unwrap()) {
            Vec::new()
        } else {
            char::decode_utf16(units.drain(..)).map(|c| c.unwrap()).collect()
        };
        for c in literal.into_iter().chain(decoded) {
            if state.dest == "fonttbl" {
                let index = usize::try_from(state.font).unwrap();
                if fonts.len() <= index {
                    fonts.resize(index + 1, String::new());
                }
                fonts[index].push(c);
                continue;
            }
            if state.dest == "colortbl" {
                continue;
            }
            let seen = Seen {
                text: String::new(),
                font: fonts.get(usize::try_from(state.font).unwrap()).cloned().unwrap_or_default(),
                half_points: state.half_points,
                // Colour 0 is the automatic colour, which the writer never names.
                rgb: colours.get(usize::try_from(state.colour).unwrap()).copied().unwrap_or_default(),
                bold: state.bold,
                italic: state.italic,
                underline: state.underline,
                align: state.align.clone(),
                rtl: state.rtl,
            };
            let ended = std::mem::take(&mut new_stretch);
            match out.last_mut() {
                Some(last) if !ended && (Seen { text: String::new(), ..last.clone() }) == seen => last.text.push(c),
                _ => out.push(Seen { text: c.to_string(), ..seen }),
            }
        }
    }
    assert!(stack.is_empty(), "balanced braces");
    out
}

/// Whether the braces of an RTF document balance and the first group is the whole of it.
fn balanced(rtf: &str) -> bool {
    let mut depth = 0_i64;
    let mut chars = rtf.chars().enumerate();
    let last = rtf.chars().count().saturating_sub(1);
    while let Some((at, c)) = chars.next() {
        match c {
            '\\' => {
                chars.next();
            }
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth < 0 || (depth == 0 && at != last) {
                    return false;
                }
            }
            _ => {}
        }
    }
    depth == 0
}

// ---- the vectors --------------------------------------------------------------------------------------------------------------------

#[test]
fn an_ascii_run_is_rtf_and_html_with_its_font_size_colour_and_alignment() {
    let (mut s, id) = shape_with("Hello");
    format(&mut s, id, 0, 5, json!({"font": "Arial", "size": 14, "color": "#CC0000"}));
    let made = offers(&s, id, 0, 5);
    assert_eq!(made.text, "Hello");
    assert_eq!(
        made.rtf.as_deref(),
        Some(r"{\rtf1\ansi\ansicpg1252\deff0\uc1{\fonttbl{\f0\fnil Arial;}}{\colortbl;\red204\green0\blue0;}\pard\plain\qc{\f0\fs28\cf1 Hello}}")
    );
    assert_eq!(
        made.html.as_deref(),
        Some(r#"<p style="margin:0;text-align:center"><span style="font-family:'Arial';font-size:14pt;color:#cc0000">Hello</span></p>"#)
    );
    assert_eq!(rtf_text(&made).as_deref(), Some("Hello"));
    assert_eq!(html_text(&made).as_deref(), Some("Hello"));
    assert_eq!(made.notes, Vec::<String>::new());
}

#[test]
fn a_character_past_ascii_is_a_u_word_with_a_fallback_and_a_surrogate_pair_is_two() {
    let text = "é Ж 😀 \u{a0}\u{fffd}x";
    let (s, id) = shape_with(text);
    let n = text.chars().count();
    let made = offers(&s, id, 0, n);
    let rtf = made.rtf.clone().unwrap();
    assert!(rtf.is_ascii(), "{rtf}");
    for word in [r"\u233?", r"\u1046?", r"\u-10179?\u-8704?", r"\u160?", r"\u-3?"] {
        assert!(rtf.contains(word), "{word} in {rtf}");
    }
    assert_eq!(made.text, text);
    assert_eq!(rtf_text(&made).as_deref(), Some(text));
    assert_eq!(runs(&rtf).into_iter().map(|r| r.text).collect::<String>(), text);
    assert!(made.html.unwrap().contains(text), "HTML is UTF-8 and keeps the characters");
}

#[test]
fn two_runs_of_different_font_size_and_colour_are_two_groups() {
    let (mut s, id) = shape_with("AlphaBeta");
    format(&mut s, id, 0, 5, json!({"font": "Arial", "size": 10, "color": "#000000"}));
    format(&mut s, id, 5, 9, json!({"font": "Courier New", "size": 20, "color": "#0000FF"}));
    let made = offers(&s, id, 0, 9);
    let seen = runs(made.rtf.as_deref().unwrap());
    let look: Vec<_> = seen.iter().map(|r| (r.text.as_str(), r.font.as_str(), r.half_points, r.rgb)).collect();
    assert_eq!(look, [("Alpha", "Arial", 20, (0, 0, 0)), ("Beta", "Courier New", 40, (0, 0, 255))]);
    let html = made.html.clone().unwrap();
    assert!(html.contains("font-family:'Arial';font-size:10pt;color:#000000\">Alpha</span>"), "{html}");
    assert!(html.contains("font-family:'Courier New';font-size:20pt;color:#0000ff\">Beta</span>"), "{html}");
    assert_eq!((made.text.as_str(), rtf_text(&made).as_deref(), html_text(&made).as_deref()), ("AlphaBeta", Some("AlphaBeta"), Some("AlphaBeta")));
}

#[test]
fn bold_italic_and_underline_are_the_style_bits_of_the_runs() {
    let (mut s, id) = shape_with("abcd");
    format(&mut s, id, 0, 1, json!({"bold": true}));
    format(&mut s, id, 1, 2, json!({"italic": true}));
    format(&mut s, id, 2, 3, json!({"underline": true}));
    let made = offers(&s, id, 0, 4);
    let seen = runs(made.rtf.as_deref().unwrap());
    let flags: Vec<_> = seen.iter().map(|r| (r.text.as_str(), r.bold, r.italic, r.underline)).collect();
    assert_eq!(flags, [("a", true, false, false), ("b", false, true, false), ("c", false, false, true), ("d", false, false, false)]);
    let rtf = made.rtf.clone().unwrap();
    assert!(rtf.contains(r"\b a}") && rtf.contains(r"\i b}") && rtf.contains(r"\ul c}"), "{rtf}");
    let html = made.html.clone().unwrap();
    assert!(html.contains("font-weight:bold\">a</span>"), "{html}");
    assert!(html.contains("font-style:italic\">b</span>"), "{html}");
    assert!(html.contains("text-decoration:underline\">c</span>"), "{html}");
}

#[test]
fn a_range_inside_one_run_takes_its_characters_alone() {
    let (mut s, id) = shape_with("Hello world");
    format(&mut s, id, 0, 11, json!({"color": "#CC0000"}));
    let made = offers(&s, id, 2, 7);
    assert_eq!(made.text, "llo w");
    let seen = runs(made.rtf.as_deref().unwrap());
    assert_eq!(seen.iter().map(|r| (r.text.as_str(), r.rgb)).collect::<Vec<_>>(), [("llo w", (204, 0, 0))]);
    assert_eq!(rtf_text(&made).as_deref(), Some("llo w"));
}

#[test]
fn a_range_across_three_runs_is_cut_at_both_ends() {
    let (mut s, id) = shape_with("onetwothree");
    format(&mut s, id, 0, 3, json!({"bold": true}));
    format(&mut s, id, 3, 6, json!({"italic": true}));
    format(&mut s, id, 6, 11, json!({"underline": true}));
    let made = offers(&s, id, 1, 8);
    assert_eq!(made.text, "netwoth");
    let seen = runs(made.rtf.as_deref().unwrap());
    let flags: Vec<_> = seen.iter().map(|r| (r.text.as_str(), r.bold, r.italic, r.underline)).collect();
    assert_eq!(flags, [("ne", true, false, false), ("two", false, true, false), ("th", false, false, true)]);
    assert_eq!(rtf_text(&made).as_deref(), Some("netwoth"));
}

#[test]
fn an_empty_range_offers_nothing() {
    let (s, id) = shape_with("Hello");
    let nothing = TextOffers { text: String::new(), rtf: None, html: None, notes: Vec::new() };
    for at in [0, 3, 5] {
        assert_eq!(offers(&s, id, at, at), nothing, "at {at}");
    }
    let mut s = blank_session();
    let bare = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    assert_eq!(offers(&s, bare, 0, 0), nothing, "a shape with no text");
}

#[test]
fn backslashes_and_braces_are_escaped() {
    let text = r"a\{b}c\par{ \u1? ";
    let (s, id) = shape_with(text);
    let made = offers(&s, id, 0, text.chars().count());
    let rtf = made.rtf.clone().unwrap();
    assert!(rtf.contains(r"a\\\{b\}c\\par\{"), "{rtf}");
    assert!(balanced(&rtf), "{rtf}");
    assert_eq!(rtf_text(&made).as_deref(), Some(text));
    assert_eq!(runs(&rtf).into_iter().map(|r| r.text).collect::<String>(), text);
}

#[test]
fn a_line_is_a_paragraph_with_its_alignment_and_a_tab_is_a_tab() {
    let text = "left\ncentre\n\tright  x";
    let (mut s, id) = shape_with(text);
    let n = text.chars().count();
    format(&mut s, id, 0, 1, json!({"align": "left"}));
    format(&mut s, id, 12, 13, json!({"align": "right"}));
    let made = offers(&s, id, 0, n);
    assert_eq!(made.text, text);
    let rtf = made.rtf.clone().unwrap();
    assert_eq!(rtf.matches(r"\par\pard").count(), 2, "two line feeds, two paragraph ends: {rtf}");
    assert!(rtf.contains(r"\tab "), "{rtf}");
    let seen = runs(&rtf);
    let aligns: Vec<_> = seen.iter().map(|r| (r.text.as_str(), r.align.as_str())).collect();
    assert_eq!(aligns, [("left\n", "ql"), ("centre\n", "qc"), ("\tright  x", "qr")]);
    assert_eq!(rtf_text(&made).as_deref(), Some(text));
    // DiaCraft's own paste reads HTML before rich text, so the spaces and the tab must survive its reading too.
    let html = made.html.clone().unwrap();
    assert!(html.contains("text-align:left") && html.contains("text-align:center") && html.contains("text-align:right"), "{html}");
    assert_eq!(html_text(&made).as_deref(), Some("left\ncentre\n\tright  x"));
}

#[test]
fn a_selection_ending_with_a_line_feed_ends_its_paragraph() {
    let (s, id) = shape_with("one\ntwo");
    let made = offers(&s, id, 0, 4);
    assert_eq!(made.text, "one\n");
    assert_eq!(rtf_text(&made).as_deref(), Some("one\n"));
    assert_eq!(offers(&s, id, 3, 4).text, "\n");
}

#[test]
fn a_soft_line_break_is_a_line_inside_the_paragraph() {
    let (s, id) = shape_with("up\u{2028}down");
    let made = offers(&s, id, 0, 7);
    assert_eq!(made.text, "up\u{2028}down");
    let rtf = made.rtf.clone().unwrap();
    assert!(rtf.contains(r"up\line down") && !rtf.contains(r"\par\pard"), "{rtf}");
    assert!(made.html.unwrap().contains("up<br>down"));
}

#[test]
fn a_right_to_left_paragraph_says_so_and_keeps_the_side_it_is_drawn_on() {
    let (mut s, id) = shape_with("ab\ncd");
    format(&mut s, id, 0, 5, json!({"direction": "rtl"}));
    format(&mut s, id, 0, 1, json!({"align": "left"}));
    format(&mut s, id, 3, 4, json!({"align": "right"}));
    let made = offers(&s, id, 0, 5);
    // `HorzAlign` 0 stands at the start of a right-to-left line, which is its right, and 2 at its left.
    let seen = runs(made.rtf.as_deref().unwrap());
    assert_eq!(seen.iter().map(|r| (r.align.as_str(), r.rtl)).collect::<Vec<_>>(), [("qr", true), ("ql", true)]);
    let html = made.html.unwrap();
    assert!(html.contains(r#"<p dir="rtl" style="margin:0;text-align:right">"#), "{html}");
    assert!(html.contains(r#"<p dir="rtl" style="margin:0;text-align:left">"#), "{html}");
}

// ---- fields ---------------------------------------------------------------------------------------------------------------------------

/// A rectangle holding "ab cd" with a page-number field before the character `at`.
fn with_field(at: usize) -> (Session, u32) {
    let (mut s, id) = shape_with("ab cd");
    run(&mut s, "text.insert_field", json!({"id": id, "category": "page", "field": "page_number", "at": at}));
    (s, id)
}

#[test]
fn a_field_the_selection_covers_is_copied_with_what_it_shows() {
    let (s, id) = with_field(3);
    assert_eq!(offers(&s, id, 0, 5).text, "ab 1cd", "strictly inside");
    assert_eq!(offers(&s, id, 2, 4).text, " 1c");
    assert_eq!(offers(&s, id, 0, 3).text, "ab ", "at the selection's end, not the text's");
    assert_eq!(offers(&s, id, 3, 5).text, "cd", "at the selection's start, not the text's");
    let made = offers(&s, id, 0, 5);
    assert_eq!(rtf_text(&made).as_deref(), Some("ab 1cd"));
    assert_eq!(html_text(&made).as_deref(), Some("ab 1cd"));

    let (s, id) = with_field(5);
    assert_eq!(offers(&s, id, 0, 5).text, "ab cd1", "at the end of the text, and the selection reaches it");
    assert_eq!(offers(&s, id, 0, 4).text, "ab c");
    let (s, id) = with_field(0);
    assert_eq!(offers(&s, id, 0, 2).text, "1ab", "at the start of the text, and the selection reaches it");
    assert_eq!(offers(&s, id, 1, 2).text, "b");
    assert_eq!(offers(&s, id, 0, 0).text, "", "a point selects nothing, a field included");
}

// ---- the edit the box has not sent ------------------------------------------------------------------------------------------------------

#[test]
fn what_the_box_has_typed_and_not_sent_is_what_is_copied_and_the_drawing_is_not_changed() {
    let (mut s, id) = shape_with("Hello");
    format(&mut s, id, 0, 5, json!({"bold": true}));
    let before = snapshot(&s);
    let made = copy_offers(doc(&s), 1, id, Some((5, 5, " there")), 3, 11).unwrap_or_else(|p| panic!("{}", p.message));
    assert_eq!(made.text, "lo there");
    let seen = runs(made.rtf.as_deref().unwrap());
    assert_eq!(seen.iter().map(|r| (r.text.as_str(), r.bold)).collect::<Vec<_>>(), [("lo there", true)], "typed characters join the run before them");
    assert_eq!(snapshot(&s), before);
    // The range counts the characters of the text as edited.
    assert!(copy_offers(doc(&s), 1, id, Some((0, 5, "x")), 0, 5).is_err());
}

#[test]
fn a_member_that_shows_its_masters_text_copies_what_it_shows() {
    let mut s = blank_session();
    let class = id_of(&run(&mut s, "shape.drop", json!({"master": "legacy.uml-class.class", "page": 1, "x": 5.0, "y": 5.0})));
    let at = doc(&s).find_shape(Owner::Page(1), class).unwrap();
    // A UML compartment that has not been typed in holds no text and shows its master's.
    let members: Vec<u32> = doc(&s).shape(&at).unwrap().children.iter().map(|m| m.id).collect();
    let attributes = members
        .into_iter()
        .find(|member| shown_text_view(doc(&s), 1, *member).is_some_and(|view| view.chars == "+ attribute : Type"))
        .expect("the attributes compartment");
    assert!(text_view(doc(&s), 1, attributes).is_some_and(|view| view.chars.is_empty()), "it holds no text of its own");
    let made = offers(&s, attributes, 2, 11);
    assert_eq!(made.text, "attribute");
    assert_eq!(rtf_text(&made).as_deref(), Some("attribute"));
}

// ---- refusals ----------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_range_past_the_text_a_shape_that_is_not_there_and_a_group_are_refused_in_words() {
    let (mut s, id) = shape_with("Hello");
    let past = copy_offers(doc(&s), 1, id, None, 0, 9).unwrap_err();
    assert!(past.message.contains("the range 0 to 9 is not within the text, which has 5 characters"), "{}", past.message);
    assert!(copy_offers(doc(&s), 1, id, None, 3, 2).is_err(), "start past end");
    assert!(copy_offers(doc(&s), 1, 999, None, 0, 0).is_err(), "no such shape");
    assert!(copy_offers(doc(&s), 77, id, None, 0, 0).is_err(), "no such page");
    let other = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let group = run(&mut s, "shape.group", json!({"ids": [id, other]}))["id"].as_u64().unwrap();
    let refused = copy_offers(doc(&s), 1, u32::try_from(group).unwrap(), None, 0, 0).unwrap_err();
    assert!(refused.message.contains("a group holds no characters of its own"), "{}", refused.message);
}

// ---- the command --------------------------------------------------------------------------------------------------------------------------

#[test]
fn text_copy_is_a_query_that_copies_the_whole_text_when_no_range_is_given() {
    let (mut s, id) = shape_with("Hello");
    let before = snapshot(&s);
    let answer = run(&mut s, "text.copy", json!({"id": id}));
    let made = offers(&s, id, 0, 5);
    assert_eq!(answer, json!({"page": 1, "id": id, "start": 0, "end": 5, "text": "Hello", "rtf": made.rtf, "html": made.html, "notes": []}));
    assert_eq!(snapshot(&s), before, "a query changes nothing");
    let part = run(&mut s, "text.copy", json!({"id": id, "page": 1, "start": 1, "end": 3}));
    assert_eq!(part["text"], "el");
    let point = run(&mut s, "text.copy", json!({"id": id, "start": 2, "end": 2}));
    assert_eq!((point["text"].as_str(), point["rtf"].is_null(), point["html"].is_null()), (Some(""), true, true));
    let spec = diacraft_engine::find_command("text.copy").unwrap();
    assert!(!spec.journal);
    assert_eq!((spec.label, spec.menu, spec.shortcut), ("Copy Text", &["Home", "Clipboard"][..], None));
    let refused = s.execute("text.copy", &json!({"id": id, "start": 0, "end": 99})).unwrap_err();
    assert!(bad_params_msg(&refused).contains("is not within the text"), "{refused}");
    let one_bound = s.execute("text.copy", &json!({"id": id, "start": 0})).unwrap_err();
    assert!(bad_params_msg(&one_bound).contains("`start` and `end`"), "{one_bound}");
    assert!(s.execute("text.copy", &json!({})).is_err(), "the shape is named");
}

// ---- any text, any range --------------------------------------------------------------------------------------------------------------------

/// Characters the writers have to take care of, among any others.
fn any_character() -> impl Strategy<Value = char> {
    prop_oneof![
        4 => any::<char>(),
        1 => prop::sample::select(vec!['\\', '{', '}', ';', '\n', '\t', '\r', '\0', '\u{2028}', '\u{2029}', '<', '>', '&', '"', '\'', ' ']),
    ]
}

/// The characters a copy keeps of `text`: no control character but a line feed and a tab, and not the paragraph separator, which draws nothing.
fn kept(text: &str) -> String {
    text.chars().filter(|c| matches!(c, '\n' | '\t') || !(c.is_control() || *c == '\u{2029}')).collect()
}

#[test]
fn any_text_and_any_range_give_balanced_braces_and_a_valid_header() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let mut runner = proptest::test_runner::TestRunner::new(ProptestConfig { cases: 256, failure_persistence: None, ..ProptestConfig::default() });
    let cases = (prop::collection::vec(any_character(), 0..48), any::<prop::sample::Index>(), any::<prop::sample::Index>());
    runner
        .run(&cases, |(chars, a, b)| {
            let typed: String = chars.iter().collect();
            let (a, b) = (a.index(chars.len() + 1), b.index(chars.len() + 1));
            let (start, end) = (a.min(b), a.max(b));
            let made = copy_offers(doc(&s), 1, id, Some((0, 0, &typed)), start, end).map_err(|p| TestCaseError::fail(p.message))?;
            let expected = kept(&chars.get(start..end).unwrap_or_default().iter().collect::<String>());
            prop_assert_eq!(&made.text, &expected);
            prop_assert_eq!(made.rtf.is_some(), !expected.is_empty());
            prop_assert_eq!(made.html.is_some(), !expected.is_empty());
            if let Some(rtf) = &made.rtf {
                prop_assert!(rtf.is_ascii(), "{}", rtf);
                prop_assert!(rtf.starts_with(r"{\rtf1\ansi\ansicpg1252\deff0\uc1{\fonttbl{\f0"), "{}", rtf);
                prop_assert!(balanced(rtf), "{}", rtf);
                // The paste reader leaves out the byte order mark and the two noncharacters, and reads a break inside a paragraph as a line feed.
                let read: String = expected
                    .chars()
                    .filter(|c| !matches!(c, '\u{feff}' | '\u{fffe}' | '\u{ffff}'))
                    .map(|c| if c == '\u{2028}' { '\n' } else { c })
                    .collect();
                let back = read_back(Kind::Rtf, rtf.as_bytes());
                prop_assert_eq!(back.unwrap_or_default(), if read.trim().is_empty() { String::new() } else { read });
            }
            if let Some(html) = &made.html {
                prop_assert!(!html.contains("<script"), "{}", html);
            }
            Ok(())
        })
        .unwrap();
}
