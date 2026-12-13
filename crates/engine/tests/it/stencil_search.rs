//! `stencil.search`, the shape search of the Shapes window.
//!
//! The words are whole words, in any case, of a master's name and its search words (`ShapeKeywords`), never of its stencil's name; every word must be found (AND, the default) or any
//! one of them (OR, `mode: "any"`). A master of a stencil DiaCraft ships is searched by its stencil's subject words too. The stencils searched are the built-in ones, open or not, and the stencil files that are open, and the answer lists them in the order of their
//! names, each one's masters in the order of theirs (to -4). Every stencil package is built in code.

use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::stencil_open::{CT_STENCIL, Dir, box_cells, ids, open};
use crate::{blank_session, check_session, run, snapshot};

/// A master of a stencil file: a box, with `keywords` in its page sheet's `ShapeKeywords` cell when given (as a `V`, or as the element's text).
fn master(id: u32, name: &str, keywords: Option<&str>, as_text: bool) -> MasterSpec {
    let mut spec = MasterSpec::new(id, name).attrs(&ids(id, id + 1_000_000)).shapes(&shape(5, &box_cells(1.0, 1.0)));
    if let Some(words) = keywords {
        spec.sheet =
            Some(if as_text { format!(r#"<Cell N="ShapeKeywords">{words}</Cell>"#) } else { format!(r#"<Cell N="ShapeKeywords" V="{words}"/>"#) });
    }
    spec
}

/// A stencil file holding the masters; opened in `s`, its id is returned.
fn stencil_with(s: &mut diacraft_engine::Session, dir: &Dir, file: &str, masters: Vec<MasterSpec>) -> String {
    let mut builder = VsdxBuilder::new().document_type(CT_STENCIL);
    for m in masters {
        builder = builder.master(m);
    }
    let path = dir.write(file, &builder.build());
    open(s, &path)["id"].as_str().unwrap().to_owned()
}

/// The names of the masters a search found, with the stencil each is under, in the order the answer gives them.
fn found(answer: &Value) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for group in answer["results"].as_array().unwrap() {
        for m in group["masters"].as_array().unwrap() {
            out.push((group["name"].as_str().unwrap().to_owned(), m["name"].as_str().unwrap().to_owned()));
        }
    }
    out
}

fn names(answer: &Value) -> Vec<String> {
    found(answer).into_iter().map(|(_, m)| m).collect()
}

/// Whether a group is a stencil file a test opened (`file-1`, ...): a built-in stencil says `builtin`, and a bundled one is named by its own id.
fn is_opened_file(group: &Value) -> bool {
    group["id"].as_str().is_some_and(|id| id.starts_with("file-"))
}

/// The masters found in the stencil files a test opened, in order: the built-in stencils hold masters of the same words (Air conditioner, House plant, Storage unit;  Calendar Shapes' Travel-air; House event and House of Quality; the LDAP and EPC Organizational units, and B05;  the engineering masters Air compressor, Chilling evaporator and Centrifugal pump).
fn file_names(answer: &Value) -> Vec<String> {
    answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|group| is_opened_file(group))
        .flat_map(|group| group["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()))
        .collect()
}

fn refusal(s: &mut diacraft_engine::Session, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute("stencil.search", &params).unwrap_err().to_string();
    assert_eq!(snapshot(s), before, "a refusal changes nothing");
    e
}

/// "Air Cond" with AND does not find "Air Conditioner"; with OR it is found along with "Air Vent" through "Air".
#[test]
fn all_of_the_words_is_the_default_and_a_word_is_a_whole_word() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "air.vssx", vec![master(1, "Air Conditioner", None, false), master(2, "Air Vent", None, false)]);
    let and = run(&mut s, "stencil.search", json!({"text": "Air Cond"}));
    assert_eq!(and["mode"], "all");
    assert_eq!(and["matches"], 0, "{and}");
    assert!(names(&and).is_empty());
    let explicit = run(&mut s, "stencil.search", json!({"text": "Air Cond", "mode": "all"}));
    assert_eq!(explicit["matches"], 0);
    let or = run(&mut s, "stencil.search", json!({"text": "Air Cond", "mode": "any"}));
    assert_eq!(or["mode"], "any");
    assert_eq!(file_names(&or), ["Air Conditioner", "Air Vent"], "{or}");
    // A whole word is found in the name, and every word of an AND must be there.
    let both = run(&mut s, "stencil.search", json!({"text": "conditioner air"}));
    assert_eq!(file_names(&both), ["Air Conditioner"], "the order of the words does not matter");
    let one = run(&mut s, "stencil.search", json!({"text": "Vent"}));
    assert_eq!(file_names(&one), ["Air Vent"]);
}

#[test]
fn the_search_ignores_case_and_punctuation_and_the_results_are_grouped_by_stencil() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "a.vssx", vec![master(1, "Pump-House", None, false), master(2, "Valve", None, false)]);
    stencil_with(&mut s, &dir, "b.vssx", vec![master(1, "HOUSE of Cards", None, false)]);
    let v = run(&mut s, "stencil.search", json!({"text": "house"}));
    // The built-in stencils' house plants stand among them in the order of the stencils' names: the files `a` and `b` are named so as to come in that order.
    let files: Vec<(String, String)> = found(&v).into_iter().filter(|(stencil, _)| ["a", "b"].contains(&stencil.as_str())).collect();
    assert_eq!(files, [("a".to_owned(), "Pump-House".to_owned()), ("b".to_owned(), "HOUSE of Cards".to_owned())], "{v}");
    let groups: Vec<&Value> = v["results"].as_array().unwrap().iter().filter(|g| is_opened_file(g)).collect();
    assert_eq!((groups[0]["id"].as_str(), groups[0]["builtin"].as_bool(), groups[0]["open"].as_bool()), (Some("file-1"), Some(false), Some(true)));
    // The rest are the built-in stencils' shapes and those of the bundled ones that are closed (the electrical clipart is about the `house`).
    let shipped =
        v["results"].as_array().unwrap().iter().filter(|g| !is_opened_file(g)).map(|g| g["masters"].as_array().unwrap().len()).sum::<usize>();
    assert_eq!(v["matches"], 2 + shipped);
    assert_eq!(v["listed"], 2 + shipped);
    assert_eq!(v["complete"], true);
    // A master is the entry `stencil.list` gives, so a drop takes its `id`.
    let m = &groups[0]["masters"][0];
    assert!(m["id"].is_string() && m["width"].is_number() && m["height"].is_number(), "{m}");
}

#[test]
fn a_master_is_found_by_its_search_words_in_either_form_of_the_cell() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(
        &mut s,
        &dir,
        "k.vssx",
        vec![
            master(1, "Unit One", Some("chiller cooling"), false),
            master(2, "Unit Two", Some("boiler; heating"), true),
            master(3, "Unit Three", None, false),
        ],
    );
    assert_eq!(file_names(&run(&mut s, "stencil.search", json!({"text": "chiller"}))), ["Unit One"]);
    assert_eq!(
        names(&run(&mut s, "stencil.search", json!({"text": "Heating boiler"}))),
        ["Unit Two"],
        "the element's text is read too, and `;` parts words"
    );
    // A word of the name and a word of the search words together, for the AND.
    assert_eq!(names(&run(&mut s, "stencil.search", json!({"text": "two heating"}))), ["Unit Two"]);
    // Blocks' Box is a "unit" by its search words, and Blocks comes before the file `k` by name.
    let unit = run(&mut s, "stencil.search", json!({"text": "unit"}));
    assert_eq!(names(&unit).first().map(String::as_str), Some("Box"));
    assert_eq!(file_names(&unit), ["Unit One", "Unit Three", "Unit Two"], "in the order of the names");
    assert!(file_names(&run(&mut s, "stencil.search", json!({"text": "cooling heating"}))).is_empty(), "no master of the file has both");
    assert_eq!(file_names(&run(&mut s, "stencil.search", json!({"text": "cooling heating", "mode": "any"}))), ["Unit One", "Unit Two"]);
}

#[test]
fn a_hidden_master_is_not_found() {
    let dir = Dir::new();
    let mut s = blank_session();
    let hidden = MasterSpec::new(2, "Secret Pump").attrs(&format!(r#"{} Hidden="1""#, ids(2, 3))).shapes(&shape(5, &box_cells(1.0, 1.0)));
    stencil_with(&mut s, &dir, "h.vssx", vec![master(1, "Open Pump", None, false), hidden]);
    assert_eq!(file_names(&run(&mut s, "stencil.search", json!({"text": "pump"}))), ["Open Pump"]);
}

#[test]
fn the_built_in_stencils_are_searched_by_name_and_by_their_words_open_or_not() {
    let mut s = blank_session();
    // By name: the whole word, and not a part of one.
    let v = run(&mut s, "stencil.search", json!({"text": "diamond"}));
    let all = found(&v);
    assert!(all.contains(&("Basic Shapes".to_owned(), "Diamond".to_owned())), "{all:?}");
    // "Rect" is a whole word of Furniture's "Rect. table": the part of a word is one no master holds whole.
    assert_eq!(names(&run(&mut s, "stencil.search", json!({"text": "rectang"}))), Vec::<String>::new(), "a part of a word is not a word");
    assert!(names(&run(&mut s, "stencil.search", json!({"text": "rectangle"}))).contains(&"Rectangle".to_owned()));
    // By the words the stencil gives its master: a rhombus is a diamond, a branch is a decision.
    let rhombus = run(&mut s, "stencil.search", json!({"text": "Rhombus"}));
    assert!(found(&rhombus).contains(&("Basic Shapes".to_owned(), "Diamond".to_owned())), "{rhombus}");
    let branch = run(&mut s, "stencil.search", json!({"text": "branch"}));
    assert!(found(&branch).contains(&("Basic Flowchart".to_owned(), "Decision".to_owned())), "{branch}");
    // A built-in stencil that a template left closed is searched too, and the answer says it is not open.
    run(&mut s, "file.new", json!({ "template": "c4_diagram" }));
    let process = run(&mut s, "stencil.search", json!({"text": "process"}));
    let groups: Vec<(String, bool)> =
        process["results"].as_array().unwrap().iter().map(|g| (g["name"].as_str().unwrap().to_owned(), g["open"].as_bool().unwrap())).collect();
    assert!(groups.contains(&("Basic Flowchart".to_owned(), false)), "{groups:?}");
    let rect = run(&mut s, "stencil.search", json!({"text": "rectangle"}));
    assert!(rect["results"].as_array().unwrap().iter().any(|g| g["name"] == "Basic Shapes" && g["open"] == true), "{rect}");
}

#[test]
fn a_stencil_that_is_closed_is_not_searched() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = stencil_with(&mut s, &dir, "c.vssx", vec![master(1, "Quartz Crystal", None, false)]);
    assert_eq!(names(&run(&mut s, "stencil.search", json!({"text": "quartz"}))), ["Quartz Crystal"]);
    run(&mut s, "stencil.close", json!({ "id": id }));
    assert_eq!(run(&mut s, "stencil.search", json!({"text": "quartz"}))["matches"], 0);
}

#[test]
fn a_search_is_no_edit_and_runs_without_a_document() {
    let mut s = diacraft_engine::Session::isolated();
    let v = run(&mut s, "stencil.search", json!({"text": "arrow"}));
    assert!(v["matches"].as_u64().unwrap() >= 4, "{v}");
    let mut s = blank_session();
    let before = snapshot(&s);
    run(&mut s, "stencil.search", json!({"text": "arrow"}));
    assert_eq!(snapshot(&s), before);
    assert!(!s.is_dirty());
    assert_eq!(s.history().unwrap().undo_len(), 0, "a query is no undo step");
    check_session(&s).unwrap();
}

#[test]
fn what_is_not_a_search_is_refused_in_words_and_nothing_changes() {
    let mut s = blank_session();
    for (params, words) in [
        (json!({}), "missing `text`"),
        (json!({"text": 12}), "`text` must be text"),
        (json!({"text": "   "}), "no words"),
        (json!({"text": "!!! ???"}), "no words"),
        (json!({"text": "a", "mode": "some"}), "`mode` must be `all` or `any`"),
        (json!({"text": "a", "mode": 3}), "`mode` must be text"),
        (json!({"text": (0..40).map(|i| format!("w{i}")).collect::<Vec<_>>().join(" ")}), "at most 16 different words"),
        (json!({"text": ["a"]}), "`text` must be text"),
        (json!({"text": "x".repeat(65)}), "at most 64 characters"),
        (json!({"text": "word ".repeat(60)}), "at most 256 characters"),
    ] {
        let e = refusal(&mut s, params.clone());
        assert!(e.contains(words), "{params}: {e}");
    }
    // The same word again is one word, and sixteen different words are the most.
    let sixteen: Vec<String> = (0..16).map(|i| format!("w{i}")).collect();
    run(&mut s, "stencil.search", json!({"text": sixteen.join(" ")}));
    let seventeen: Vec<String> = (0..17).map(|i| format!("w{i}")).collect();
    assert!(refusal(&mut s, json!({"text": seventeen.join(" ")})).contains("at most 16 different words"));
    run(&mut s, "stencil.search", json!({"text": "same same same same same same same same same same same same same same same same same same"}));
}

/// More than the most listed: `matches` says how many there are, `listed` how many are in the answer, and the answer says so in words.
#[test]
fn a_search_lists_so_many_and_counts_them_all() {
    let dir = Dir::new();
    let mut s = blank_session();
    let masters: Vec<MasterSpec> = (1..=700).map(|i| master(i, &format!("Zorp {i}"), None, false)).collect();
    stencil_with(&mut s, &dir, "many.vssx", masters);
    let v = run(&mut s, "stencil.search", json!({"text": "zorp"}));
    assert_eq!((v["matches"].as_u64(), v["listed"].as_u64()), (Some(700), Some(500)), "{}", v["matches"]);
    assert_eq!(names(&v).len(), 500);
    assert_eq!(v["truncated"], true);
    let notes = v["notes"].as_array().unwrap();
    assert!(notes.iter().any(|n| n.as_str().unwrap().contains("700 masters match") && n.as_str().unwrap().contains("first 500")), "{notes:?}");
    // The listed ones are the first in the order of the names (`Zorp 10` before `Zorp 2`), and each drops by its `id`.
    assert_eq!((names(&v)[0].as_str(), names(&v)[1].as_str(), names(&v)[499].as_str()), ("Zorp 1", "Zorp 10", "Zorp 549"));
    // A word that one master has is found past the listed part.
    let one = run(&mut s, "stencil.search", json!({"text": "699"}));
    assert_eq!(names(&one), ["Zorp 699"]);
}

// ------------------------------------------------------------------------------------------------------------------------- which words find, and the order of the answer

/// The groups of an answer: the stencil's name and the masters' names.
fn groups(answer: &Value) -> Vec<(String, Vec<String>)> {
    answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .map(|g| {
            let masters = g["masters"].as_array().unwrap().iter().map(|m| m["name"].as_str().unwrap().to_owned()).collect();
            (g["name"].as_str().unwrap().to_owned(), masters)
        })
        .collect()
}

/// A stencil's name is not searched: a shape is found by its own name and search words only, and a word of the stencil's name does not add to them.
#[test]
fn a_stencils_name_finds_none_of_its_shapes() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "quokka.vssx", vec![master(1, "Widget", None, false), master(2, "Quokka Cage", None, false)]);
    let v = run(&mut s, "stencil.search", json!({"text": "quokka"}));
    assert_eq!(groups(&v), [("quokka".to_owned(), vec!["Quokka Cage".to_owned()])], "{v}");
    assert_eq!(v["matches"], 1);
    let both = run(&mut s, "stencil.search", json!({"text": "quokka widget"}));
    assert_eq!(both["matches"], 0, "{both}");
    assert!(!v.to_string().contains("by_stencil_name"), "{v}");
}

/// A shape of a stencil that is not open is found by its own search words, through the stencil index, and listed under its stencil (public issue #40): Plumbing's Pump is a
/// `circulator` by its search words, not by its name.
#[test]
fn a_shape_of_a_closed_stencil_is_found_by_its_own_search_words() {
    let mut s = blank_session();
    let v = run(&mut s, "stencil.search", json!({"text": "Circulator"}));
    assert_eq!(
        groups(&v),
        [
            ("Plumbing".to_owned(), vec!["Pump".to_owned()]),
            ("VHF-UHF-SHF".to_owned(), vec!["Circulator fixed".to_owned(), "Circulator reversible".to_owned()]),
        ],
        "{v}"
    );
    let plumbing = &v["results"][0];
    assert_eq!((plumbing["id"].as_str(), plumbing["builtin"].as_bool(), plumbing["open"].as_bool()), (Some("plumbing"), Some(true), Some(false)));
}

/// Each stencil has one group, and a built-in stencil comes before a stencil file of the same name. A hidden master is not found.
#[test]
fn each_stencil_has_one_group_and_a_built_in_one_comes_before_a_file_of_its_name() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "parts.vssx", vec![master(1, "Box Wrench", None, false), master(2, "Hammer", None, false)]);
    let hidden = MasterSpec::new(3, "Box Spare").attrs(&format!(r#"{} Hidden="1""#, ids(3, 1_000_003))).shapes(&shape(5, &box_cells(1.0, 1.0)));
    stencil_with(&mut s, &dir, "blocks.vssx", vec![master(1, "Box Trap", None, false), master(2, "Elbow", None, false), hidden]);
    let v = run(&mut s, "stencil.search", json!({"text": "box"}));
    let all = v["results"].as_array().unwrap();
    let built_in = all.iter().position(|g| g["name"] == "Blocks" && g["builtin"] == true).unwrap_or_else(|| panic!("{v}"));
    let file = &all[built_in + 1];
    assert_eq!((file["name"].as_str(), file["builtin"].as_bool()), (Some("blocks"), Some(false)), "right after the built-in one: {v}");
    let files: Vec<(String, Vec<String>)> = groups(&v).into_iter().filter(|(stencil, _)| stencil == "blocks" || stencil == "parts").collect();
    assert_eq!(files, [("blocks".to_owned(), vec!["Box Trap".to_owned()]), ("parts".to_owned(), vec!["Box Wrench".to_owned()])]);
    let mut seen: Vec<&str> = all.iter().map(|g| g["id"].as_str().unwrap()).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), all.len(), "one group for each stencil");
}

/// The engine's half: the groups stand in the order of the stencils' names, whether or not a stencil is open and in whatever order the files were opened. Two stencil
/// files of one name stay in the order they were opened in.
#[test]
fn the_groups_stand_in_the_order_of_the_stencils_names() {
    let (first, second) = (Dir::new(), Dir::new());
    let mut s = blank_session();
    stencil_with(&mut s, &first, "zeta.vssx", vec![master(1, "Arrow One", None, false)]);
    stencil_with(&mut s, &first, "alpha.vssx", vec![master(1, "Arrow Two", None, false)]);
    stencil_with(&mut s, &first, "twin.vssx", vec![master(1, "Arrow Early", None, false)]);
    stencil_with(&mut s, &second, "twin.vssx", vec![master(1, "Arrow Late", None, false)]);
    let v = run(&mut s, "stencil.search", json!({"text": "arrow"}));
    let headings: Vec<String> = groups(&v).into_iter().map(|(stencil, _)| stencil).collect();
    // The folder that tells two built-in stencils of one name apart is no part of the name they are ordered by.
    let names: Vec<String> = headings.iter().map(|h| h.split(" (").next().unwrap().to_lowercase()).collect();
    assert!(names.windows(2).all(|pair| pair[0] <= pair[1]), "{headings:?}");
    let at = |name: &str| headings.iter().position(|h| h == name).unwrap_or_else(|| panic!("no {name} in {headings:?}"));
    assert!(at("alpha") < at("zeta"), "the files by name, not as they were opened");
    assert!(at("Annotations") < at("Basic Shapes"), "a closed stencil comes before an open one that sorts after it");
    let twins: Vec<String> = groups(&v).into_iter().filter(|(stencil, _)| stencil == "twin").flat_map(|(_, masters)| masters).collect();
    assert_eq!(twins, ["Arrow Early", "Arrow Late"], "two files of one name keep the order they were opened in");
}

/// Under a heading the shapes stand in the order of their names, compared in lower case, character by character; two of one name keep the stencil's order.
#[test]
fn the_masters_of_a_group_stand_in_the_order_of_their_names() {
    let dir = Dir::new();
    let mut s = blank_session();
    let in_file_order = ["Zed Arrow", "Left arrow", "Left / right arrow", "1-D arrow", "Bath arrow", "Bath(side) arrow", "Twin arrow", "Twin arrow"];
    let masters: Vec<MasterSpec> = in_file_order.iter().zip(1..).map(|(name, id)| master(id, name, None, false)).collect();
    stencil_with(&mut s, &dir, "order.vssx", masters);
    let v = run(&mut s, "stencil.search", json!({"text": "arrow"}));
    let own: Vec<(String, String)> = v["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["builtin"] == false)
        .flat_map(|g| g["masters"].as_array().unwrap())
        .map(|m| (m["name"].as_str().unwrap().to_owned(), m["id"].as_str().unwrap().to_owned()))
        .collect();
    let names: Vec<&str> = own.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(names, ["1-D arrow", "Bath arrow", "Bath(side) arrow", "Left / right arrow", "Left arrow", "Twin arrow", "Twin arrow", "Zed Arrow"]);
    assert_eq!((own[5].1.as_str(), own[6].1.as_str()), ("7", "8"), "two of one name keep the stencil's order");
}

/// The 500 places go to the groups in their order, and to each group's masters in theirs.
#[test]
fn a_full_list_holds_the_first_five_hundred_in_the_order_of_the_answer() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "zoo.vssx", (1..=600).map(|i| master(i, &format!("Quokka {i}"), None, false)).collect());
    stencil_with(&mut s, &dir, "ant.vssx", (1..=3).map(|i| master(i, &format!("Quokka {i}"), None, false)).collect());
    let v = run(&mut s, "stencil.search", json!({"text": "quokka"}));
    assert_eq!((v["matches"].as_u64(), v["listed"].as_u64(), v["truncated"].as_bool()), (Some(603), Some(500), Some(true)));
    let all = found(&v);
    assert_eq!(all.len(), 500);
    assert_eq!(all[0], ("ant".to_owned(), "Quokka 1".to_owned()), "`ant` sorts before `zoo`, though it was opened after it");
    assert_eq!(all[2], ("ant".to_owned(), "Quokka 3".to_owned()));
    assert_eq!(all[3], ("zoo".to_owned(), "Quokka 1".to_owned()));
    assert_eq!(all[4], ("zoo".to_owned(), "Quokka 10".to_owned()));
    assert_eq!(all[499], ("zoo".to_owned(), "Quokka 546".to_owned()));
    assert!(v["notes"][0].as_str().unwrap().contains("603 masters match and the first 500 are listed"), "{v}");
}

// ------------------------------------------------------------------------------------------------------------------------- the subject words of the stencils DiaCraft ships

/// The names of the shapes the stencil `id` (built in or bundled) lists, in the order of the names, as a search puts them.
fn shapes_of(id: &str) -> Vec<String> {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({ "id": id }));
    let list = run(&mut s, "stencil.list", json!({}));
    let stencil = list["stencils"].as_array().unwrap().iter().find(|e| e["id"] == id).unwrap_or_else(|| panic!("{id} is open: {list}"));
    let mut names: Vec<String> =
        stencil["masters"].as_array().unwrap().iter().filter(|m| m["hidden"] != true).map(|m| m["name"].as_str().unwrap().to_owned()).collect();
    assert!(!names.is_empty(), "{id} lists shapes");
    names.sort_by_key(|name| name.to_lowercase());
    names
}

/// The field `field` of the masters a search lists under the stencil `id`, in the answer's order.
fn under_by(answer: &Value, id: &str, field: &str) -> Vec<String> {
    answer["results"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|g| g["id"] == id)
        .flat_map(|g| g["masters"].as_array().unwrap().iter().map(|m| m[field].as_str().unwrap().to_owned()))
        .collect()
}

/// The names of the shapes a search lists under the stencil `id`.
fn under(answer: &Value, id: &str) -> Vec<String> {
    under_by(answer, id, "name")
}

/// Public issue #40: `plumbing` finds every shape of Plumbing, none of which says the word in its name, under one heading and no other.
#[test]
fn a_stencils_subject_word_finds_every_one_of_its_shapes() {
    let mut s = blank_session();
    let v = run(&mut s, "stencil.search", json!({"text": "plumbing"}));
    assert_eq!(v["matches"], 22, "{v}");
    let found = groups(&v);
    assert_eq!(found, [("Plumbing".to_owned(), shapes_of("plumbing"))], "{v}");
    assert_eq!(&found[0].1[..4], ["Basin", "Basin(side)", "Bath", "Bath (side)"]);
}

/// A subject word counts together with a shape's own name and search words.
#[test]
fn a_subject_word_counts_with_the_shapes_own_name_and_words() {
    let mut s = blank_session();
    for text in ["plumbing boiler", "BOILER Plumbing"] {
        let v = run(&mut s, "stencil.search", json!({ "text": text }));
        assert_eq!(groups(&v), [("Plumbing".to_owned(), vec!["Boiler".to_owned()])], "{text}: {v}");
    }
    // The Pump's own search word and its stencil's together.
    let v = run(&mut s, "stencil.search", json!({"text": "plumbing circulator"}));
    assert_eq!(groups(&v), [("Plumbing".to_owned(), vec!["Pump".to_owned()])], "{v}");
    // A subject word is a whole word, as any search word is.
    assert_eq!(run(&mut s, "stencil.search", json!({"text": "plumb"}))["matches"], 0);
    // With any of the words, a word that no shape has adds none and takes none away.
    let any = run(&mut s, "stencil.search", json!({"text": "plumbing zzzz", "mode": "any"}));
    assert_eq!(any["matches"], 22, "{any}");
    assert_eq!(under(&any, "plumbing"), shapes_of("plumbing"));
}

/// Census: Arrow Shapes gives its shapes no subject words. `arrow` finds the shapes whose own name or words hold it, and not the line shapes
/// whose names do not: Straight Line, Dotted Line, Multi-Line and 2D Multi-Line stay unlisted, while Bent Arrow and Block Single Arrow are listed.
#[test]
fn arrow_shapes_gives_its_shapes_no_subject_words() {
    let mut s = blank_session();
    let v = run(&mut s, "stencil.search", json!({"text": "arrow"}));
    let listed = under(&v, "arrows");
    for name in ["Straight Line", "Dotted Line", "Multi-Line", "2D Multi-Line"] {
        assert!(!listed.iter().any(|found| found == name), "{name} is listed: {v}");
    }
    for name in ["Bent Arrow", "Block Single Arrow"] {
        assert!(listed.iter().any(|found| found == name), "{name} is not listed: {v}");
    }
}

/// A stencil file a person opened has no subject words, whatever it is named: the `Elbow` of a file named `plumbing` is not found by that word.
#[test]
fn a_stencil_file_a_person_opened_has_no_subject_words() {
    let dir = Dir::new();
    let mut s = blank_session();
    stencil_with(&mut s, &dir, "parts.vssx", vec![master(1, "Plumbing Wrench", None, false), master(2, "Hammer", None, false)]);
    let spare = MasterSpec::new(3, "Spare").attrs(&format!(r#"{} Hidden="1""#, ids(3, 1_000_003))).shapes(&shape(5, &box_cells(1.0, 1.0)));
    stencil_with(&mut s, &dir, "plumbing.vssx", vec![master(1, "Plumbing Trap", None, false), master(2, "Elbow", None, false), spare]);
    let v = run(&mut s, "stencil.search", json!({"text": "plumbing"}));
    assert_eq!(v["matches"], 24, "{v}");
    assert_eq!(
        groups(&v),
        [
            ("parts".to_owned(), vec!["Plumbing Wrench".to_owned()]),
            ("Plumbing".to_owned(), shapes_of("plumbing")),
            ("plumbing".to_owned(), vec!["Plumbing Trap".to_owned()]),
        ],
        "{v}"
    );
}

/// A copy of a stencil DiaCraft ships, opened by a person from a folder of their own, is a file like any other and has no subject words.
#[test]
fn a_copy_of_a_bundled_stencil_opened_as_a_file_has_no_subject_words() {
    let dir = Dir::new();
    let mut s = blank_session();
    let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/stencils/crops-field-fibre.diacraft-stencil")).unwrap();
    let id = open(&mut s, &dir.write("mine.diacraft-stencil", &bytes))["id"].as_str().unwrap().to_owned();
    let v = run(&mut s, "stencil.search", json!({"text": "farm"}));
    assert!(under(&v, &id).is_empty(), "{v}");
}

/// A bundled stencil has its subject words whether it is closed or open.
#[test]
fn a_bundled_stencil_has_its_subject_words_closed_or_open() {
    let mut s = blank_session();
    let cases =
        [("flower", "crops-flowers"), ("garden", "crops-flowers"), ("farm", "crops-field-fibre"), ("clipart", "residential-electrical-clipart")];
    for (text, id) in cases {
        let v = run(&mut s, "stencil.search", json!({ "text": text }));
        assert_eq!(under(&v, id), shapes_of(id), "closed, {text}: {v}");
    }
    for id in ["crops-flowers", "crops-field-fibre", "residential-electrical-clipart"] {
        run(&mut s, "stencil.open", json!({ "id": id }));
    }
    for (text, id) in cases {
        let v = run(&mut s, "stencil.search", json!({ "text": text }));
        assert_eq!(under(&v, id), shapes_of(id), "open, {text}: {v}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------- the bundled stencils while they are closed

/// The bundled stencils: the five crop files and the electrical clipart.
const BUNDLED: [&str; 6] =
    ["crops-flowers", "crops-field-fibre", "crops-kitchen-garden", "crops-vegetables", "crops-fruit", "residential-electrical-clipart"];

/// The group of the stencil `id` in a search answer.
fn group_of<'a>(answer: &'a Value, id: &str) -> &'a Value {
    answer["results"].as_array().unwrap().iter().find(|g| g["id"] == id).unwrap_or_else(|| panic!("no group of {id}: {answer}"))
}

/// The ids `stencil.list` gives under `key` (`stencils`, the open ones, or `available`).
fn listed_ids(s: &mut diacraft_engine::Session, key: &str) -> Vec<String> {
    run(s, "stencil.list", json!({}))[key].as_array().unwrap().iter().map(|e| e["id"].as_str().unwrap().to_owned()).collect()
}

/// The `ID` of the one master of the bundled stencil `stencil` that `text` finds.
fn found_in(s: &mut diacraft_engine::Session, text: &str, stencil: &str) -> String {
    let v = run(s, "stencil.search", json!({ "text": text }));
    let ids = under_by(&v, stencil, "id");
    assert_eq!(ids.len(), 1, "{text}: {v}");
    ids[0].clone()
}

/// How many shapes the drawing's first page holds.
fn shapes_on_the_page(s: &diacraft_engine::Session) -> usize {
    s.document().unwrap().pages.get(0).unwrap().shapes.len()
}

/// `flower` lists the shapes of Flowers before the stencil is opened, under its own heading. No file is read for it and nothing opens.
#[test]
fn flower_lists_the_flowers_shapes_while_the_stencil_is_closed() {
    let mut s = blank_session();
    let read = diacraft_engine::stencil::models_parsed();
    let v = run(&mut s, "stencil.search", json!({"text": "flower"}));
    assert_eq!(diacraft_engine::stencil::models_parsed(), read, "a search reads no file");
    let group = group_of(&v, "crops-flowers");
    assert_eq!((group["name"].as_str(), &group["builtin"], &group["open"]), (Some("Flowers"), &json!(false), &json!(false)), "{group}");
    assert!(listed_ids(&mut s, "available").iter().any(|id| id == "crops-flowers"), "a search opens nothing");
    assert_eq!(under(&v, "crops-flowers"), shapes_of("crops-flowers"), "{v}");
}

/// A crop file's shape and a Residential Electrical Clipart shape are found by their own names, closed.
#[test]
fn a_shape_of_a_closed_bundled_stencil_is_found_by_its_own_name() {
    let mut s = blank_session();
    for (text, stencil, name) in [
        ("borage", "crops-flowers", "Borage"),
        ("SUGAR cane", "crops-field-fibre", "Sugar Cane"),
        ("dwelling distribution board", "residential-electrical-clipart", "Dwelling distribution board"),
    ] {
        let v = run(&mut s, "stencil.search", json!({ "text": text }));
        assert_eq!(under(&v, stencil), [name], "{text}: {v}");
    }
}

/// What a closed bundled stencil's shape says of itself is what the open stencil says: its size, its connection points, its picture (the stencil index holds what opening the file lists).
#[test]
fn a_closed_bundled_stencil_lists_each_shape_as_the_open_one_does() {
    let mut s = blank_session();
    let words = |id: &str| if id == "residential-electrical-clipart" { "clipart" } else { "crops" };
    let closed: Vec<Value> = BUNDLED.iter().map(|id| group_of(&run(&mut s, "stencil.search", json!({ "text": words(id) })), id).clone()).collect();
    for id in BUNDLED {
        run(&mut s, "stencil.open", json!({ "id": id }));
    }
    for (id, before) in BUNDLED.iter().zip(closed) {
        let after = run(&mut s, "stencil.search", json!({ "text": words(id) }));
        assert_eq!(group_of(&after, id)["masters"], before["masters"], "{id}");
        assert_eq!((&before["open"], &group_of(&after, id)["open"]), (&json!(false), &json!(true)), "{id}");
        // The pictures in the clipart file are ICO, those in the crop files PNG.
        let format = if *id == "residential-electrical-clipart" { "ico" } else { "png" };
        assert!(before["masters"].as_array().unwrap().iter().all(|m| m["icon"]["format"] == format), "{id}: each shape has its picture");
    }
}

/// A shape found in a closed stencil drops by its `stencil` and `id`, as any file's does: the file is read once, the stencil stays closed, and opening it later reads nothing more.
#[test]
fn a_shape_found_in_a_closed_bundled_stencil_drops_and_the_stencil_stays_closed() {
    let mut s = blank_session();
    let borage = found_in(&mut s, "borage", "crops-flowers");
    let read = diacraft_engine::stencil::models_parsed();
    let at = |x: f64| json!({"stencil": "crops-flowers", "master": borage, "page": 1, "x": x, "y": 4});
    let first = run(&mut s, "shape.drop", at(2.0));
    assert_eq!(first["stencil"], "crops-flowers", "{first}");
    assert!(first["name"].as_str().unwrap().starts_with("Borage"), "{first}");
    run(&mut s, "shape.drop", at(4.0));
    assert_eq!(shapes_on_the_page(&s), 2);
    assert_eq!(diacraft_engine::stencil::models_parsed(), read + 1, "the file is read once");
    assert!(listed_ids(&mut s, "stencils").iter().all(|id| id != "crops-flowers"), "the drop opened the stencil");
    assert!(listed_ids(&mut s, "available").iter().any(|id| id == "crops-flowers"));
    let v = run(&mut s, "stencil.search", json!({"text": "borage"}));
    assert_eq!((under(&v, "crops-flowers"), &group_of(&v, "crops-flowers")["open"]), (vec!["Borage".to_owned()], &json!(false)), "{v}");
    assert_eq!(run(&mut s, "stencil.open", json!({"id": "crops-flowers"}))["already_open"], false);
    assert_eq!(diacraft_engine::stencil::models_parsed(), read + 1, "opening it reads nothing more");
    assert!(listed_ids(&mut s, "stencils").iter().any(|id| id == "crops-flowers"));
    run(&mut s, "shape.drop", at(6.0));
    assert_eq!(shapes_on_the_page(&s), 3);
}

/// The other commands that take a master take one of a closed bundled stencil: Copy of a master, Change Shape, AutoConnect, its icon and Add to Quick Shapes. None opens the stencil.
#[test]
fn the_other_commands_that_take_a_master_take_one_of_a_closed_bundled_stencil() {
    let mut s = blank_session();
    let borage = found_in(&mut s, "borage", "crops-flowers");
    let board = found_in(&mut s, "dwelling distribution board", "residential-electrical-clipart");
    let copied = run(&mut s, "stencil.copy", json!({"masters": [{"stencil": "crops-flowers", "master": borage}]}));
    assert_eq!(copied["copied"], 1, "{copied}");
    run(&mut s, "edit.paste", json!({}));
    assert_eq!(shapes_on_the_page(&s), 1);
    let shape = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 6, "y": 4}))["id"].as_u64().unwrap();
    let joined = run(&mut s, "connector.autoconnect", json!({"from": shape, "direction": "right", "stencil": "crops-flowers", "master": borage}));
    assert_eq!(joined["created"], true, "{joined}");
    let changed = run(&mut s, "shape.change", json!({"ids": [shape], "stencil": "residential-electrical-clipart", "master": board}));
    assert_eq!(changed["changed"].as_array().map(Vec::len), Some(1), "{changed}");
    let icon = run(&mut s, "stencil.icon", json!({"stencil": "crops-flowers", "master": borage}));
    assert_eq!(icon["format"], "png", "{icon}");
    let quick = run(&mut s, "stencil.add_quick", json!({"stencil": "crops-flowers", "master": borage}));
    assert_eq!(quick["changed"], true, "{quick}");
    assert!(listed_ids(&mut s, "stencils").iter().all(|id| !BUNDLED.contains(&id.as_str())), "none of them opens a stencil");
}

/// A bundled stencil stands among the headings by its title, closed as open, and a stencil file of the same name comes after it.
#[test]
fn a_closed_bundled_stencil_stands_by_its_title_before_a_file_of_the_same_name() {
    let dir = Dir::new();
    let mut s = blank_session();
    let file = stencil_with(&mut s, &dir, "Flowers.vssx", vec![master(1, "Flower Pot", None, false)]);
    let order = |v: &Value| -> Vec<String> {
        v["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["id"].as_str().unwrap().to_owned())
            .filter(|id| *id == file || id == "crops-flowers")
            .collect()
    };
    let closed = run(&mut s, "stencil.search", json!({"text": "flower"}));
    assert_eq!(order(&closed), ["crops-flowers", file.as_str()], "{closed}");
    run(&mut s, "stencil.open", json!({"id": "crops-flowers"}));
    let open = run(&mut s, "stencil.search", json!({"text": "flower"}));
    assert_eq!(order(&open), ["crops-flowers", file.as_str()], "{open}");
}

/// An id that no stencil has is refused as before, whatever the command, and nothing is read.
#[test]
fn a_stencil_id_that_is_none_is_still_refused_and_nothing_is_read() {
    let mut s = blank_session();
    let read = diacraft_engine::stencil::models_parsed();
    for stencil in ["crops-nothing", "file-9", &"x".repeat(10_000)] {
        let before = snapshot(&s);
        let e = s.execute("shape.drop", &json!({"stencil": stencil, "master": "1", "page": 1, "x": 1, "y": 1})).unwrap_err().to_string();
        assert!(e.contains("no stencil `"), "{e}");
        assert_eq!(snapshot(&s), before);
    }
    assert_eq!(diacraft_engine::stencil::models_parsed(), read);
}

/// `valve` lists every shape of each stencil of valves, and `valves pipes` every shape of the four Pipes and Valves stencils and no other.
#[test]
fn the_stencils_of_pipes_and_valves_are_found_whole_by_their_words() {
    let mut s = blank_session();
    let valve = run(&mut s, "stencil.search", json!({"text": "valve"}));
    for id in ["valves-1", "valves-2", "pe-valves-fittings", "me-fluid-power-valves"] {
        assert_eq!(under(&valve, id), shapes_of(id), "{id}");
    }
    let both = run(&mut s, "stencil.search", json!({"text": "VALVES pipes"}));
    let four = ["pipes-1", "pipes-2", "valves-1", "valves-2"];
    for id in four {
        assert_eq!(under(&both, id), shapes_of(id), "{id}");
    }
    let mut headed: Vec<&str> = both["results"].as_array().unwrap().iter().map(|g| g["id"].as_str().unwrap()).collect();
    headed.sort_unstable();
    assert_eq!(headed, four, "{both}");
}

/// A subject word written with a mark is parted into words as a query is, so `Crow's foot` and `P&ID` are found as they are typed.
#[test]
fn a_subject_word_with_a_mark_in_it_is_found_as_it_is_typed() {
    let mut s = blank_session();
    for (text, id) in [("Crow's foot", "crows-foot"), ("P&ID valve", "pe-valves-fittings")] {
        let v = run(&mut s, "stencil.search", json!({ "text": text }));
        assert_eq!(under(&v, id), shapes_of(id), "{text}: {v}");
    }
}

/// A word of a title that names no subject is no subject word: `3d`, `classic` and `shapes` find no shape by what its stencil is called.
#[test]
fn the_words_of_a_title_that_name_no_subject_find_nothing() {
    let mut s = blank_session();
    for (text, stencils) in [
        ("3d", ["workflow-departments-3d", "workflow-objects-3d", "workflow-steps-3d"]),
        ("classic", ["workflow-actions-classic", "workflow-conditions-classic", "workflow-terminators-classic"]),
        ("shapes", ["basic", "arrows", "decorative"]),
    ] {
        let v = run(&mut s, "stencil.search", json!({ "text": text }));
        for id in stencils {
            assert!(under(&v, id).is_empty(), "{text} finds shapes of {id}: {v}");
        }
    }
}

/// A master two stencils list has, under each, the words of that stencil alone: Connectors' Mid-arrow is a connector under Connectors, and not under Blocks.
#[test]
fn a_master_two_stencils_list_has_the_words_of_the_one_it_is_found_under() {
    let mut s = blank_session();
    let mid = "connectors.mid-arrow".to_owned();
    let own = run(&mut s, "stencil.search", json!({"text": "mid arrow"}));
    assert!(
        under_by(&own, "connectors", "id").contains(&mid) && under_by(&own, "blocks", "id").contains(&mid),
        "its own words find it under both: {own}"
    );
    let v = run(&mut s, "stencil.search", json!({"text": "connector"}));
    assert!(under_by(&v, "connectors", "id").contains(&mid), "{v}");
    assert!(!under_by(&v, "blocks", "id").contains(&mid), "the words of Blocks do not say connector: {v}");
}

/// `breaker box` (the words of public issue #40) finds the panel parts of Residential Equipment, and `garden` every shape of the stencils of the garden.
#[test]
fn breaker_box_finds_the_panel_parts_and_garden_the_stencils_of_the_garden() {
    let mut s = blank_session();
    let panel = run(&mut s, "stencil.search", json!({"text": "breaker box"}));
    assert_eq!(panel["matches"], 11, "{panel}");
    assert_eq!(under(&panel, "residential-equipment"), shapes_of("residential-equipment"));
    let garden = run(&mut s, "stencil.search", json!({"text": "garden"}));
    for id in ["garden-planning", "planting", "garden-accessories", "irrigation", "planting-classic", "garden-accessories-classic"] {
        assert_eq!(under(&garden, id), shapes_of(id), "{id}");
    }
}

/// The subject words are for the search alone: a drawing with a Boiler on it is saved with no search words, in each of the three formats.
#[test]
fn a_drawing_is_not_written_with_the_subject_words() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "plumbing.boiler", "page": 1, "x": 3.0, "y": 3.0}));
    for file in ["boiler.vsdx", "boiler.odg", "boiler.diacraft"] {
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let bytes = std::fs::read(&path).unwrap();
        let mut archive = diacraft_container::zip::Archive::read(&bytes, &diacraft_container::Limits::default()).unwrap();
        let count = archive.entries().len();
        assert!(count > 0, "{file}");
        for k in 0..count {
            let name = archive.entries()[k].written_name().to_owned();
            let part = archive.inflate(k, &mut diacraft_container::Work::default()).unwrap();
            assert!(!String::from_utf8_lossy(&part).contains("ShapeKeywords"), "{file}: {name} holds search words");
        }
    }
}

/// The owner's ruling on the 500 places (2026-12-10): `cloud` is a subject word of the cloud stencils, whose shapes alone are more than a list holds. The shapes that have the word
/// of their own are listed all the same, Network and Peripherals' Cloud among them, and the list still stops at 500.
#[test]
fn cloud_lists_the_network_cloud_and_stops_at_five_hundred() {
    let mut s = blank_session();
    let v = run(&mut s, "stencil.search", json!({"text": "cloud"}));
    assert!(v["matches"].as_u64().unwrap() > 500, "{}", v["matches"]);
    assert_eq!((v["listed"].as_u64(), v["truncated"].as_bool()), (Some(500), Some(true)));
    assert_eq!(found(&v).len(), 500);
    assert!(under_by(&v, "network", "id").contains(&"network.cloud".to_owned()), "{:?}", under(&v, "network"));
}

/// The places go to a shape's own name and search words first, wherever its stencil stands: a stencil file whose name is last of all keeps both of its matches beside the hundreds
/// that stencils' subject words find. What is listed stands as it always does, the headings and the shapes under them in the order of their names.
#[test]
fn a_shapes_own_word_takes_a_place_before_a_stencils_word() {
    let dir = Dir::new();
    let mut s = blank_session();
    let last = stencil_with(&mut s, &dir, "zzz.vssx", vec![master(1, "Rain cloud", None, false), master(2, "Pet", Some("cloud"), false)]);
    let v = run(&mut s, "stencil.search", json!({"text": "cloud"}));
    assert_eq!(under(&v, &last), ["Pet", "Rain cloud"], "{}", v["matches"]);
    assert_eq!(v["listed"], 500);
    let listed = groups(&v);
    assert_eq!(listed.last().unwrap().0, "zzz");
    assert!(listed.is_sorted_by_key(|(stencil, _)| stencil.to_lowercase()), "{:?}", listed.iter().map(|g| &g.0).collect::<Vec<_>>());
    for (stencil, shapes) in &listed {
        assert!(shapes.is_sorted_by_key(|name| name.to_lowercase()), "{stencil}: {shapes:?}");
    }
}
