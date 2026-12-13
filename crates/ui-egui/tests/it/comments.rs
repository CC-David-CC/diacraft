//! The Comments pane, New Comment, the markers on the page, Show Markup, Previous and Next, and the Comments button, given to the window as a person's pointer and keys
//! would be. What is checked is the document they changed through commands, and the Comments group's menu and the pane's Filter by list.

use diacraft_engine::Session;
use egui::accesskit::{Role, Toggled};
use egui::{Key, Modifiers, Rect, Shape, vec2};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value, json};

use crate::editing::{at, drag_tile_to, edit_window, edit_window_on, key, shape_ids, type_text};
use crate::saving::ctrl;
use crate::support::{Rest, TempDir, Window, click, elements_named, run_command};

fn rect_of(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn click_on(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

fn window_with_a_shape() -> (Window, u32) {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    run_command(&mut w, "comment.author", json!({"name": "Ada Lovelace", "initials": "AL"}));
    (w, id)
}

fn comments(w: &Window) -> Vec<(u32, Option<u32>, Option<u32>, String)> {
    w.state().session().document().unwrap().comments.iter().map(|c| (c.id, c.parent, c.shape, c.text.to_string())).collect()
}

fn panes(w: &Window) -> Value {
    w.state().window_state()["panes"].clone()
}

/// Types into the box that has the keyboard.
fn write(w: &mut Window, text: &str) {
    type_text(w, text);
    w.rest();
}

#[test]
fn new_comment_opens_the_pane_with_a_box_and_post_adds_a_comment_on_the_shape_selected() {
    let (mut w, shape) = window_with_a_shape();
    run_command(&mut w, "window.newComment", json!({}));
    assert!(panes(&w).to_string().contains("comments"), "the pane is open: {}", panes(&w));
    assert!(drawn(&w, "comments.compose"), "the box a comment is typed in");
    write(&mut w, "Check this size");
    click_on(&mut w, "comments.post");
    let all = comments(&w);
    assert_eq!(all.len(), 1);
    assert_eq!((all[0].2, all[0].3.as_str()), (Some(shape), "Check this size"));
    // The card is in the pane, with its reply button.
    assert!(drawn(&w, "comments.card.1") && drawn(&w, "comments.reply.1"));
}

#[test]
fn with_nothing_selected_a_comment_is_the_pages_and_post_stays_quiet_until_there_is_text() {
    let (mut w, _) = window_with_a_shape();
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(w.state().selection().is_empty());
    run_command(&mut w, "window.newComment", json!({}));
    assert!(!w.state().element("comments.post").unwrap().enabled, "no text, no Post");
    write(&mut w, "About the page");
    click_on(&mut w, "comments.post");
    assert_eq!(comments(&w).iter().map(|c| c.2).collect::<Vec<_>>(), vec![None]);
}

#[test]
fn ctrl_enter_posts_and_cancel_takes_the_box_away() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "window.newComment", json!({}));
    write(&mut w, "keyboard");
    key(&mut w, Key::Enter, ctrl());
    assert_eq!(comments(&w).len(), 1);
    run_command(&mut w, "window.newComment", json!({}));
    write(&mut w, "never posted");
    click_on(&mut w, "comments.cancel");
    assert_eq!(comments(&w).len(), 1);
    assert!(!drawn(&w, "comments.compose"), "the box is gone");
}

/// Ctrl+Enter posts and a press with Alt held too (AltGr is Ctrl and Alt) does not.
#[test]
fn ctrl_alt_enter_does_not_post_a_comment() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "window.newComment", json!({}));
    write(&mut w, "not yet");
    key(&mut w, Key::Enter, Modifiers { alt: true, ..ctrl() });
    assert!(comments(&w).is_empty(), "Ctrl+Alt+Enter posts nothing");
    key(&mut w, Key::Enter, ctrl());
    assert_eq!(comments(&w).len(), 1, "Ctrl+Enter posts");
}

#[test]
fn a_reply_an_edit_and_a_delete_are_commands_of_the_pane_and_one_undo_step_each() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "comment.add", json!({"text": "question"}));
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
    click_on(&mut w, "comments.reply.1");
    write(&mut w, "answer");
    click_on(&mut w, "comments.reply_post");
    assert_eq!(comments(&w).len(), 2);
    assert_eq!(comments(&w)[1].1, Some(1), "the reply answers the first comment");
    click_on(&mut w, "comments.edit.1");
    key(&mut w, Key::A, ctrl());
    write(&mut w, "question, edited");
    click_on(&mut w, "comments.save");
    assert_eq!(comments(&w)[0].3, "question, edited");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(comments(&w)[0].3, "question", "the edit was one undo step");
    click_on(&mut w, "comments.delete.1");
    assert!(comments(&w).is_empty(), "the comment and its reply are gone");
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(comments(&w).len(), 2);
}

/// Opens the menu under the arrow of the Review tab's Comments Pane split button.
fn open_comments_menu(w: &mut Window) {
    click_on(w, "ribbon.Review.CommentsPaneSplitButton.menu");
}

/// The Comments group has no Ink, and the split button's menu holds two items, Comments Pane and then Reveal Tags.
#[test]
fn the_comments_split_menu_holds_comments_pane_and_reveal_tags_and_ink_is_gone() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    for name in ["ribbon.Review.ReviewNewComment", "ribbon.Review.CommentsPaneSplitButton"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name} works");
    }
    assert!(!drawn(&w, "ribbon.Review.InkTool"), "Ink is not in the Comments group");
    open_comments_menu(&mut w);
    assert_eq!(top_to_bottom(&w, "menu."), ["menu.CommentingPane", "menu.ShowTags"], "the two items of the menu");
    for name in ["menu.CommentingPane", "menu.ShowTags"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name} is live");
    }
}

/// The menu's Comments Pane shows and hides the pane, as the split's own part does.
#[test]
fn comments_pane_in_the_menu_shows_the_pane_and_chosen_again_hides_it() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    assert!(!panes(&w).to_string().contains("comments"), "the pane starts shut");
    open_comments_menu(&mut w);
    click_on(&mut w, "menu.CommentingPane");
    assert!(panes(&w).to_string().contains("comments"), "the pane is shown: {}", panes(&w));
    assert!(!drawn(&w, "menu.CommentingPane"), "choosing a row closes the menu");
    open_comments_menu(&mut w);
    click_on(&mut w, "menu.CommentingPane");
    assert!(!panes(&w).to_string().contains("comments"), "and hidden: {}", panes(&w));
}

/// Whether the frame holds a marker's bubble over the screen point `anchor` (the corner of the shape it is on).
fn marker_painted(w: &Window, anchor: egui::Pos2) -> bool {
    let bubble = Rect::from_center_size(anchor + vec2(10.0, -10.0), vec2(20.0, 16.0));
    fn look(shape: &Shape, bubble: Rect) -> bool {
        match shape {
            Shape::Vec(shapes) => shapes.iter().any(|s| look(s, bubble)),
            Shape::Rect(r) => (r.rect.center() - bubble.center()).length() < 1.0 && (r.rect.size() - bubble.size()).length() < 1.0,
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| look(&clipped.shape, bubble))
}

/// Reveal Tags is ticked while the markers show, takes the marker off the page, and the saved drawing's comments part says `ShowCommentTags` 0.
#[test]
fn reveal_tags_hides_the_marker_and_a_save_writes_show_comment_tags_0() {
    let (mut w, shape) = window_with_a_shape();
    run_command(&mut w, "comment.add", json!({"id": shape, "text": "on the shape"}));
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    let list = w.state_mut().execute("comment.list", &json!({"details": true})).unwrap();
    let (x, y) = (list["comments"][0]["anchor"]["x"].as_f64().unwrap(), list["comments"][0]["anchor"]["y"].as_f64().unwrap());
    let corner = at(&w, x, y);
    assert!(marker_painted(&w, corner), "the comment's marker is drawn");
    open_comments_menu(&mut w);
    assert_eq!(
        w.get_by_role_and_label(Role::CheckBox, "Reveal Tags").accesskit_node().toggled(),
        Some(Toggled::True),
        "ticked while the markers show"
    );
    click_on(&mut w, "menu.ShowTags");
    assert!(!marker_painted(&w, at(&w, x, y)), "the marker is gone");
    assert_eq!(w.state().session().document().unwrap().comments.show_tags, Some(false));
    open_comments_menu(&mut w);
    assert_eq!(
        w.get_by_role_and_label(Role::CheckBox, "Reveal Tags").accesskit_node().toggled(),
        Some(Toggled::False),
        "not ticked while they do not"
    );
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    let dir = TempDir::new("reveal-tags");
    let path = dir.file("tags.vsdx");
    run_command(&mut w, "file.save_as", json!({"path": path.to_str().unwrap()}));
    let package = diacraft_opc::Package::read(&std::fs::read(&path).unwrap(), &diacraft_opc::Limits::default()).unwrap();
    let name = package.parts().find(|name| name.ends_with("/comments.xml")).expect("the comments part").to_owned();
    let part = String::from_utf8(package.part(&name).unwrap().to_vec()).unwrap();
    assert!(part.contains(r#"ShowCommentTags="0""#), "{part}");
}

/// The choice the pane's Filter by list shows, as assistive technology reads it.
fn filter_shows(w: &Window) -> Option<String> {
    w.get_by_role_and_label(Role::ComboBox, "Filter by").value()
}

/// Opens the Filter by list and takes the entry `entry` from it.
fn choose_filter(w: &mut Window, entry: &str) {
    click_on(w, "comments.filter");
    click_on(w, &format!("comments.filter.{entry}"));
}

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The names that start with `prefix`, top to bottom.
fn top_to_bottom(w: &Window, prefix: &str) -> Vec<String> {
    let mut found = elements_named(w, prefix);
    found.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    found.into_iter().map(|(name, ..)| name).collect()
}

/// The texts of the comments and replies the pane lists, top to bottom (each has its delete button).
fn listed(w: &Window) -> Vec<String> {
    let all = comments(w);
    top_to_bottom(w, "comments.delete.")
        .iter()
        .filter_map(|name| name.strip_prefix("comments.delete.")?.parse::<u32>().ok())
        .filter_map(|id| all.iter().find(|c| c.0 == id).map(|c| c.3.clone()))
        .collect()
}

/// The clock the session of [`two_pages_of_comments`] stands at while Thread A, the page's comment and the replies are written: 2027-01-15 08:00:59 UTC, one second
/// before a minute ends — the second in which a run on the machine's clock fails, because the replies, at least a whole second after Thread A, fall into the next minute.
const FIRST_SECOND: i64 = 1_800_000_059;

/// The clock it stands at while Thread C is written: the next minute, 58 seconds after the second reply, so Thread C is the newest by its date.
const THREAD_C_SECOND: i64 = FIRST_SECOND + 60;

/// Drops the built-in rectangle on `page` of `session` at (`x`, `y`) and answers its `ID`.
fn drop_rectangle(session: &mut Session, page: u32, x: f64, y: f64) -> u32 {
    let answer = session.execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

/// Written in this order: "Thread A" on a rectangle of Page-1, the page's own "Page comment B", the two replies to Thread A, then "Thread C" on a rectangle of Page-2.
/// The session's clock is pinned for the whole run ([`FIRST_SECOND`], then [`THREAD_C_SECOND`]), so every date is fixed and Thread C is the newest; without the pins a run
/// in which the first comment falls on the last second of a minute would find a reply on Page-1 newer than Thread C. Page-1 is on view and the pane is open.
fn two_pages_of_comments() -> Window {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page_one = session.document().unwrap().pages.get(0).unwrap().id;
    session.pin_clock(Some(FIRST_SECOND));
    session.execute("comment.author", &json!({"name": "Ada Lovelace", "initials": "AL"})).unwrap();
    let first = drop_rectangle(&mut session, page_one, 4.0, 5.0);
    session.execute("comment.add", &json!({"id": first, "page": page_one, "text": "Thread A"})).unwrap();
    session.execute("comment.add", &json!({"page": page_one, "text": "Page comment B"})).unwrap();
    session.execute("comment.reply", &json!({"comment": 1, "text": "Reply one"})).unwrap();
    session.execute("comment.reply", &json!({"comment": 1, "text": "Reply two"})).unwrap();
    session.execute("page.add", &json!({})).unwrap();
    let page_two = session.document().unwrap().pages.get(1).unwrap().id;
    let second = drop_rectangle(&mut session, page_two, 4.0, 5.0);
    session.pin_clock(Some(THREAD_C_SECOND));
    session.execute("comment.add", &json!({"id": second, "page": page_two, "text": "Thread C"})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    run_command(&mut w, "page.select", json!({"id": page_one}));
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
    w
}

/// What the pane lists of [`two_pages_of_comments`] when it lists everything: page by page, a page's own comment before the comments on its shapes, replies under their comment.
const EVERY_COMMENT: [&str; 5] = ["Page comment B", "Thread A", "Reply one", "Reply two", "Thread C"];

/// The order of the list.
#[test]
fn the_pane_lists_a_pages_own_comment_before_the_comments_on_its_shapes_page_by_page() {
    let w = two_pages_of_comments();
    assert_eq!(filter_shows(&w).as_deref(), Some("All"));
    assert_eq!(listed(&w), EVERY_COMMENT);
}

/// Recent: the drawing goes to the page of the newest comment, and the list holds every comment and reply. The session's clock is pinned to the last second
/// of a minute, so the replies fall into the next minute and Thread C, a minute and a bit later, is still the newest: the run does not depend on the wall clock.
#[test]
fn recent_shows_the_page_of_the_newest_comment_and_lists_every_comment() {
    let mut w = two_pages_of_comments();
    let steps = undo_steps(&w);
    assert_eq!(w.state_mut().current_page(), Some(1));
    choose_filter(&mut w, "recent");
    assert_eq!(filter_shows(&w).as_deref(), Some("Recent"));
    assert_eq!(w.state_mut().current_page(), Some(2), "the page of Thread C, the newest");
    assert_eq!(listed(&w), EVERY_COMMENT);
    assert_eq!(undo_steps(&w), steps, "no undo step");
}

/// The pinned clock gives every comment and reply of [`two_pages_of_comments`] a fixed, known date: Thread A and the page's comment on the last second of 08:00, the replies
/// one and two seconds on in the next minute, and Thread C at 08:01:59. A run on the machine's clock cannot say this, and the newest would be a reply on Page-1 when the first
/// comment falls on that last second.
#[test]
fn the_comments_of_two_pages_are_dated_by_the_pinned_clock() {
    let w = two_pages_of_comments();
    let dates: Vec<String> = w.state().session().document().unwrap().comments.iter().map(|c| c.date.to_string()).collect();
    assert_eq!(
        dates,
        ["2027-01-15T08:00:59Z", "2027-01-15T08:00:59Z", "2027-01-15T08:01:00Z", "2027-01-15T08:01:01Z", "2027-01-15T08:01:59Z"],
        "the dates stand still, and Thread C's is the newest"
    );
}

/// Expanded and Collapsed: no comment can be collapsed yet, so Expanded lists every one and Collapsed none, and neither moves the drawing.
#[test]
fn expanded_lists_every_comment_and_collapsed_lists_none() {
    let mut w = two_pages_of_comments();
    choose_filter(&mut w, "expanded");
    assert_eq!(filter_shows(&w).as_deref(), Some("Expanded"));
    assert_eq!(listed(&w), EVERY_COMMENT);
    choose_filter(&mut w, "collapsed");
    assert_eq!(filter_shows(&w).as_deref(), Some("Collapsed"));
    assert!(listed(&w).is_empty(), "no comment is collapsed: {:?}", listed(&w));
    assert!(w.query_by_label("No comments are collapsed.").is_some(), "the pane says why it lists none");
    assert_eq!(w.state_mut().current_page(), Some(1), "the drawing stays");
}

/// Page: the comments of the page on view, in the same order; the choice stays when the page changes.
#[test]
fn page_lists_the_comments_of_the_page_on_view_and_stays_chosen() {
    let mut w = two_pages_of_comments();
    run_command(&mut w, "page.select", json!({"id": 2}));
    choose_filter(&mut w, "page");
    assert_eq!(listed(&w), ["Thread C"]);
    run_command(&mut w, "page.select", json!({"id": 1}));
    assert_eq!(filter_shows(&w).as_deref(), Some("Page"), "the choice stays");
    assert_eq!(listed(&w), ["Page comment B", "Thread A", "Reply one", "Reply two"]);
}

/// Written in this order: Ada's comment on the page, Grace's reply to it, a comment of Grace's, then another of Ada's. The pane is open.
fn comments_of_two_authors() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "comment.author", json!({"name": "Ada Lovelace"}));
    run_command(&mut w, "comment.add", json!({"page": 1, "text": "Ada asks"}));
    run_command(&mut w, "comment.author", json!({"name": "Grace Hopper"}));
    run_command(&mut w, "comment.reply", json!({"comment": 1, "text": "Grace answers"}));
    run_command(&mut w, "comment.add", json!({"page": 1, "text": "Grace notes"}));
    run_command(&mut w, "comment.author", json!({"name": "Ada Lovelace"}));
    run_command(&mut w, "comment.add", json!({"page": 1, "text": "Ada adds"}));
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
    w
}

/// The authors' entries: after the five, one for each author in the order they first wrote. An entry lists the comments and replies that author wrote.
#[test]
fn filter_by_ends_with_an_entry_for_each_author_that_lists_what_they_wrote() {
    let mut w = comments_of_two_authors();
    click_on(&mut w, "comments.filter");
    let entries = ["all", "page", "recent", "collapsed", "expanded", "author.1", "author.2"].map(|key| format!("comments.filter.{key}"));
    assert_eq!(top_to_bottom(&w, "comments.filter."), entries, "the entries of the list, top to bottom");
    click_on(&mut w, "comments.filter.author.2");
    assert_eq!(filter_shows(&w).as_deref(), Some("Grace Hopper"));
    assert_eq!(listed(&w), ["Grace answers", "Grace notes"], "her reply in Ada's thread, and her own comment");
    choose_filter(&mut w, "author.1");
    assert_eq!(filter_shows(&w).as_deref(), Some("Ada Lovelace"));
    assert_eq!(listed(&w), ["Ada asks", "Ada adds"]);
    // An author with nothing left has no entry, so the choice goes back to All.
    for id in [4, 1] {
        run_command(&mut w, "comment.delete", json!({"comment": id}));
    }
    assert_eq!(filter_shows(&w).as_deref(), Some("All"));
    assert_eq!(listed(&w), ["Grace notes"]);
}

/// The card that is chosen has Expand Comment and its comment in a box to type in. Expand Comment shows the comment as text, in full, and is then named
/// Collapse Comment, which is the way back. The replies stay.
#[test]
fn the_chosen_card_has_expand_comment_and_then_collapse_comment() {
    let mut w = two_pages_of_comments();
    run_command(&mut w, "page.select", json!({"id": 2}));
    assert!(elements_named(&w, "comments.expand.").is_empty(), "no card is chosen yet");
    click_on(&mut w, "comments.head.1");
    assert_eq!(w.state_mut().current_page(), Some(1), "choosing the card shows its page");
    assert_eq!(elements_named(&w, "comments.expand.").len(), 1, "the chosen card only");
    assert!(w.query_by_role_and_label(Role::Button, "Expand Comment").is_some());
    assert!(drawn(&w, "comments.textbox.1"), "the comment is in a box");
    click_on(&mut w, "comments.expand.1");
    assert!(w.query_by_role_and_label(Role::Button, "Collapse Comment").is_some());
    assert!(!drawn(&w, "comments.textbox.1"), "the comment is text");
    assert!(w.query_by_label("Thread A").is_some(), "shown in full");
    assert_eq!(listed(&w), EVERY_COMMENT, "the replies stay");
    click_on(&mut w, "comments.expand.1");
    assert!(w.query_by_role_and_label(Role::Button, "Expand Comment").is_some());
    assert!(drawn(&w, "comments.textbox.1"), "the box again");
}

/// The card is less tall with its comment shown as text than with its comment in the box, a comment of many lines too, and Collapse Comment gives the
/// height back.
#[test]
fn the_card_does_not_grow_when_its_comment_is_expanded() {
    for text in ["Short", "A comment of six lines.\nTwo.\nThree.\nFour.\nFive.\nSix."] {
        let mut w = edit_window([1280.0, 900.0]);
        run_command(&mut w, "comment.add", json!({"page": 1, "text": text}));
        run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
        click_on(&mut w, "comments.head.1");
        let boxed = rect_of(&w, "comments.card.1").height();
        click_on(&mut w, "comments.expand.1");
        let expanded = rect_of(&w, "comments.card.1").height();
        assert!(expanded < boxed, "{text:?}: {expanded} points expanded, {boxed} with the box");
        click_on(&mut w, "comments.expand.1");
        let again = rect_of(&w, "comments.card.1").height();
        assert!((again - boxed).abs() < 0.5, "{text:?}: {again} points after Collapse Comment, {boxed} before");
    }
}

/// What is typed into the chosen card's box is an edit of the comment once it is saved, and none when it is cancelled.
#[test]
fn what_is_typed_into_the_chosen_cards_box_is_saved_as_an_edit_or_dropped() {
    let mut w = two_pages_of_comments();
    click_on(&mut w, "comments.head.1");
    let steps = undo_steps(&w);
    click_on(&mut w, "comments.textbox.1");
    key(&mut w, Key::A, ctrl());
    write(&mut w, "never kept");
    click_on(&mut w, "comments.cancel_edit");
    assert_eq!((comments(&w)[0].3.as_str(), undo_steps(&w)), ("Thread A", steps), "Cancel changes nothing");
    click_on(&mut w, "comments.textbox.1");
    key(&mut w, Key::A, ctrl());
    write(&mut w, "Thread A, changed");
    click_on(&mut w, "comments.save");
    assert_eq!((comments(&w)[0].3.as_str(), undo_steps(&w)), ("Thread A, changed", steps + 1), "Save is one undo step");
}

/// Whether the menu's row `name` has its tick.
fn tick(w: &Window, name: &'static str) -> Option<Toggled> {
    w.get_by_role_and_label(Role::CheckBox, name).accesskit_node().toggled()
}

/// Comments Pane has a tick while the pane is open, and Reveal Tags while the markers show.
#[test]
fn the_menus_comments_pane_has_a_tick_while_the_pane_is_open() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "window.tab", json!({"tab": "Review"}));
    open_comments_menu(&mut w);
    assert_eq!(tick(&w, "Comments Pane"), Some(Toggled::False), "the pane is shut");
    assert_eq!(tick(&w, "Reveal Tags"), Some(Toggled::True));
    click_on(&mut w, "menu.CommentingPane");
    open_comments_menu(&mut w);
    assert_eq!(tick(&w, "Comments Pane"), Some(Toggled::True), "the pane is open");
    assert_eq!(tick(&w, "Reveal Tags"), Some(Toggled::True));
}

/// Filter by is a list that shows the chosen entry, All at first, holding All, Page, Recent, Collapsed, Expanded and the authors. Page lists the threads
/// of the page on view and follows it. The choice is the window's: no undo step and no unsaved mark.
#[test]
fn filter_by_is_a_list_that_shows_its_choice_and_page_follows_the_page_on_view() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "comment.add", json!({"text": "on page one", "page": 1}));
    run_command(&mut w, "page.add", json!({}));
    run_command(&mut w, "comment.add", json!({"text": "on page two", "page": 2}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
    let dir = TempDir::new("comments-filter");
    run_command(&mut w, "file.save_as", json!({"path": dir.file("two.vsdx").to_str().unwrap()}));
    let steps = undo_steps(&w);
    assert_eq!(filter_shows(&w).as_deref(), Some("All"), "All is chosen at first");
    assert!(drawn(&w, "comments.card.1") && drawn(&w, "comments.card.2"), "both threads");
    click_on(&mut w, "comments.filter");
    let entries = ["all", "page", "recent", "collapsed", "expanded", "author.1"].map(|key| format!("comments.filter.{key}"));
    assert_eq!(top_to_bottom(&w, "comments.filter."), entries, "the entries of the list, top to bottom");
    click_on(&mut w, "comments.filter.page");
    assert_eq!(filter_shows(&w).as_deref(), Some("Page"));
    assert!(drawn(&w, "comments.card.1") && !drawn(&w, "comments.card.2"), "page one's thread only");
    run_command(&mut w, "page.select", json!({"id": 2}));
    assert!(!drawn(&w, "comments.card.1") && drawn(&w, "comments.card.2"), "the list follows the page on view");
    choose_filter(&mut w, "all");
    assert_eq!(filter_shows(&w).as_deref(), Some("All"));
    assert!(drawn(&w, "comments.card.1") && drawn(&w, "comments.card.2"), "both again");
    assert_eq!(undo_steps(&w), steps, "no undo step");
    assert!(!w.state().is_dirty(), "no unsaved mark");
}

#[test]
fn a_marker_is_painted_for_a_comment_on_the_page_and_a_click_on_it_opens_the_comment() {
    let (mut w, shape) = window_with_a_shape();
    run_command(&mut w, "comment.add", json!({"id": shape, "text": "on the shape"}));
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": false}));
    // The marker is where the engine says: the shape's top right corner.
    let list = w.state_mut().execute("comment.list", &json!({"details": true})).unwrap();
    let anchor = &list["comments"][0]["anchor"];
    let (x, y) = (anchor["x"].as_f64().unwrap(), anchor["y"].as_f64().unwrap());
    // The marker's centre is a little right of and above the corner; a click there opens the comment and the pane.
    let corner = at(&w, x, y);
    click(&mut w, corner + egui::vec2(10.0, -10.0));
    w.rest();
    assert!(panes(&w).to_string().contains("comments"), "the click opened the pane: {}", panes(&w));
    assert!(drawn(&w, "comments.card.1"));
    assert_eq!(w.state().selection(), &[shape], "the shape is selected");
}

#[test]
fn show_markup_off_hides_the_markers_and_adding_a_comment_turns_it_on() {
    let (mut w, shape) = window_with_a_shape();
    run_command(&mut w, "comment.add", json!({"id": shape, "text": "t"}));
    run_command(&mut w, "comment.markers", json!({"show": false}));
    assert_eq!(w.state().session().document().unwrap().comments.show_tags, Some(false));
    run_command(&mut w, "comment.add", json!({"text": "again"}));
    assert_eq!(w.state().session().document().unwrap().comments.show_tags, Some(true));
}

#[test]
fn previous_and_next_go_to_the_comment_and_select_its_shape() {
    let (mut w, a) = window_with_a_shape();
    drag_tile_to(&mut w, "Rectangle", 7.0, 5.0);
    let b = shape_ids(&w)[1];
    run_command(&mut w, "comment.add", json!({"id": a, "text": "on a"}));
    run_command(&mut w, "comment.add", json!({"id": b, "text": "on b"}));
    run_command(&mut w, "window.stepComment", json!({"forward": true}));
    assert_eq!(w.state().selection(), &[a]);
    run_command(&mut w, "window.stepComment", json!({"forward": true}));
    assert_eq!(w.state().selection(), &[b]);
    run_command(&mut w, "window.stepComment", json!({"forward": false}));
    assert_eq!(w.state().selection(), &[a]);
}

#[test]
fn the_comments_button_of_the_title_bar_opens_and_closes_the_pane() {
    let (mut w, _) = window_with_a_shape();
    assert!(drawn(&w, "titlebar.comments"));
    click_on(&mut w, "titlebar.comments");
    assert!(panes(&w).to_string().contains("comments"));
    click_on(&mut w, "titlebar.comments");
    assert!(!panes(&w).to_string().contains("comments"));
}

#[test]
fn escape_cancels_a_comment_being_typed_and_leaves_the_selection_alone() {
    let (mut w, _shape) = window_with_a_shape();
    assert_eq!(w.state().selection().len(), 1, "the shape is selected");
    run_command(&mut w, "window.newComment", json!({}));
    write(&mut w, "half a thought");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!drawn(&w, "comments.compose"), "the box is gone");
    assert!(comments(&w).is_empty(), "nothing was posted");
    assert_eq!(w.state().selection().len(), 1, "the Escape was the box's: the selection is as it was");
}

#[test]
fn escape_cancels_a_reply_and_an_edit_being_typed() {
    let (mut w, _) = window_with_a_shape();
    run_command(&mut w, "comment.add", json!({"text": "first"}));
    run_command(&mut w, "window.pane", json!({"pane": "comments", "shown": true}));
    click_on(&mut w, "comments.reply.1");
    assert!(drawn(&w, "comments.replybox.1"));
    write(&mut w, "an answer that is not sent");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!drawn(&w, "comments.replybox.1"), "the reply box is gone");
    assert_eq!(comments(&w).len(), 1, "no reply was posted");
    assert_eq!(w.state().selection().len(), 1);
    // The edit box.
    click_on(&mut w, "comments.edit.1");
    assert!(drawn(&w, "comments.editbox.1"));
    write(&mut w, " and more");
    key(&mut w, Key::Escape, Modifiers::NONE);
    w.rest();
    assert!(!drawn(&w, "comments.editbox.1"), "the edit box is gone");
    assert_eq!(comments(&w)[0].3, "first", "the text is as it was");
}
