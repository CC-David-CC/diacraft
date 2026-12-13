//! The Print view of a drawing whose header or footer tells the date or the time, as the clock moves.

use std::sync::Arc;

use diacraft_engine::Session;
use egui::{Context, TextureId};
use egui_kittest::Harness;
use serde_json::{Value, json};

use super::PageRange;
use crate::app::DiacraftApp;
use crate::print_preview::Preview;

/// 09:05:00 UTC on 2026-12-12, in seconds since 1970: no zone is within a minute of midnight then.
const MOMENT: i64 = 1_797_066_300;

/// The Print view of a new drawing with `header` at the left of its header, at rest at [`MOMENT`]. Sheets are drawn inside the frame that asks for them and
/// taken in by the next.
fn print_view(header: &str) -> Harness<'static, DiacraftApp> {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session.execute("file.set_print_header_footer", &json!({"header_left": header})).unwrap();
    session.pin_clock(Some(MOMENT));
    let mut w = Harness::builder().with_size([1280.0, 800.0]).with_step_dt(1.0 / 60.0).build_eframe(|_| {
        DiacraftApp::new(session, None).with_inline_pictures(crate::render_worker::bundled_drawer()).with_clock(crate::clock::Clock::manual())
    });
    w.run();
    w.state_mut().execute("window.backstage", &json!({"page": "Print"})).unwrap();
    w.run_steps(4);
    w
}

fn preview(w: &Harness<'static, DiacraftApp>) -> Value {
    w.state().window_state()["print"]["preview"].clone()
}

/// A sheet that takes longer than a second to draw: the clock has moved on by a second in every frame, so each finds the picture it asked for a second old. The
/// sheet stays on view, a second behind, and each second is asked for once.
#[test]
fn a_sheet_that_tells_the_time_stays_on_view_while_the_clock_moves() {
    let mut w = print_view("Printed &t");
    let before = preview(&w);
    assert_eq!(before["drawn"], true, "{before}");
    let asked = before["requested"].as_u64().unwrap();
    for second in 1..=5 {
        w.state_mut().session.pin_clock(Some(MOMENT + second));
        w.step();
        let now = preview(&w);
        assert_eq!(now["drawn"], true, "{second} seconds on: {now}");
        assert_eq!(now["requested"].as_u64(), Some(asked + second.unsigned_abs()), "the new time is asked for: {now}");
    }
    // The clock stands still: the last one asked for arrives and nothing more is asked.
    w.run_steps(3);
    let last = preview(&w);
    assert_eq!((last["requested"].as_u64(), last["received"].as_u64()), (Some(asked + 5), Some(asked + 5)), "{last}");
    assert!(!w.state().print_working());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn clock_ticks_keep_the_completed_sheet_visible_and_do_not_restart_a_pending_render() {
    let ctx = Context::default();
    let mut app = DiacraftApp::new(Session::new(), None);
    app.ui.print.preview = Preview::inline_bundled();
    app.execute("file.new", &json!({})).unwrap();
    app.execute("file.set_print_header_footer", &json!({"header_left": "&t"})).unwrap();
    let generation = app.ui.pictures.generation();
    let revision = app.session.revision();
    let doc = app.session.document().unwrap().clone();
    let request = |app: &mut DiacraftApp, second| {
        app.session.pin_clock(Some(second));
        let plan = app.print_plan().unwrap();
        let (_, sheet) = plan.sheet(0).unwrap();
        let p = &mut app.ui.print;
        p.preview.want(&ctx, &doc, (generation, revision, p.scope_serial, p.clock_serial), 0, sheet, (24.0, p.choices.color()));
        p.preview.shown_for(generation, p.scope_serial, 0).map(|s| s.texture.id())
    };

    assert_eq!(request(&mut app, 0), None);
    // The Print view polls before planning. The first picture arrives in a later second.
    app.ui.print.preview.poll(&ctx);
    let first = request(&mut app, 1).expect("show the first sheet while its time refreshes");
    assert_eq!(app.ui.print.preview.requested, 2);
    assert_eq!(request(&mut app, 2), Some(first));
    assert_eq!(app.ui.print.preview.requested, 2, "let the pending picture finish");
    app.ui.print.preview.poll(&ctx);
    let second = request(&mut app, 3).unwrap();
    assert_ne!(second, first);
    assert_eq!(app.ui.print.preview.requested, 3, "one request for the latest time");
    app.ui.print.preview.poll(&ctx);
    assert_ne!(request(&mut app, 3).unwrap(), second);
    assert_eq!(app.ui.print.preview.requested, 3, "the current picture is reused");

    app.ui.print.choices.range = PageRange::Current;
    assert_eq!(request(&mut app, 3), None, "a different print scope cannot reuse the sheet");
}

/// The preview asked frame by frame, as the Print view asks it. A sheet arrives when the test polls, so a slow sheet is one that is not polled yet.
struct Slow {
    ctx: Context,
    app: DiacraftApp,
}

impl Slow {
    /// A new drawing with `header` at the left of its header, no sheet drawn yet.
    fn new(header: &str) -> Slow {
        let mut app = DiacraftApp::new(Session::new(), None);
        app.ui.print.preview = Preview::inline_bundled();
        app.execute("file.new", &json!({})).unwrap();
        let mut slow = Slow { ctx: Context::default(), app };
        slow.header(header);
        slow
    }

    /// One with its first sheet on view, asked for and arrived in second 0: the sheet's picture too.
    fn at_rest(header: &str) -> (Slow, Option<TextureId>) {
        let mut slow = Slow::new(header);
        slow.frame(0, 24.0);
        slow.poll();
        let first = slow.frame(0, 24.0);
        assert!(first.is_some());
        assert_eq!(slow.requested(), 1);
        (slow, first)
    }

    /// An edit of the drawing.
    fn header(&mut self, text: &str) {
        self.app.execute("file.set_print_header_footer", &json!({"header_left": text})).unwrap();
    }

    fn poll(&mut self) {
        self.app.ui.print.preview.poll(&self.ctx);
    }

    /// What a frame in `second` does after its poll, with the sheet at `ppi` pixels to the inch: the picture on view, if there is one.
    fn frame(&mut self, second: i64, ppi: f64) -> Option<TextureId> {
        self.app.session.pin_clock(Some(second));
        let plan = self.app.print_plan().unwrap();
        let (_, sheet) = plan.sheet(0).unwrap();
        let (generation, revision) = (self.app.ui.pictures.generation(), self.app.session.revision());
        let doc = self.app.session.document().unwrap().clone();
        let p = &mut self.app.ui.print;
        p.preview.want(&self.ctx, &doc, (generation, revision, p.scope_serial, p.clock_serial), 0, sheet, (ppi, p.choices.color()));
        p.preview.shown_for(generation, p.scope_serial, 0).map(|shown| shown.texture.id())
    }

    fn requested(&self) -> u64 {
        self.app.ui.print.preview.requested
    }
}

/// The rule `print_preview.rs` tests on `want` alone, with the plan made for each frame.
#[test]
fn a_slow_sheet_is_finished_and_shown_when_the_plan_is_made_for_another_moment() {
    let mut slow = Slow::new("&t");
    assert_eq!(slow.frame(1, 24.0), None);
    assert_eq!((slow.frame(2, 24.0), slow.requested()), (None, 1), "the one on its way is let finish");
    slow.poll();
    let first = slow.frame(2, 24.0);
    assert!(first.is_some(), "and is shown");
    assert_eq!(slow.requested(), 2, "then the new moment is asked for, the old one still on view");
    slow.poll();
    let second = slow.frame(2, 24.0);
    assert!(second.is_some() && second != first);
    assert_eq!(slow.requested(), 2, "nothing more is asked");
}

#[test]
fn an_edit_while_the_clock_stands_still_keeps_the_sheet_on_view() {
    let (mut slow, first) = Slow::at_rest("&t");
    slow.header("Floor 2 &t");
    assert_eq!((slow.frame(0, 24.0), slow.requested()), (first, 2));
}

/// The sheet last drawn stays until the next arrives, whatever made the next one: an edit, the clock or both at once.
#[test]
fn an_edit_in_the_second_the_clock_moves_keeps_the_sheet_on_view() {
    let (mut slow, first) = Slow::at_rest("&t");
    slow.header("Floor 2 &t");
    assert_eq!((slow.frame(1, 24.0), slow.requested()), (first, 2));
}

#[test]
fn an_edit_while_a_slow_sheet_is_drawn_keeps_the_sheet_on_view() {
    let (mut slow, first) = Slow::at_rest("&t");
    assert_eq!((slow.frame(1, 24.0), slow.requested()), (first, 2), "this moment's is on its way");
    slow.header("Floor 2 &t");
    assert_eq!((slow.frame(2, 24.0), slow.requested()), (first, 3), "the edit is asked for at once");
}

#[test]
fn the_first_time_field_of_a_header_keeps_the_sheet_on_view() {
    let (mut slow, first) = Slow::at_rest("Inspection");
    slow.header("Inspection &t");
    assert_eq!((slow.frame(0, 24.0), slow.requested()), (first, 2));
}

/// A zoom stops the sheet being drawn. The one asked for in its place tells the moment of the zoom, so no further one is needed.
#[test]
fn a_zoom_while_a_slow_sheet_is_drawn_asks_once_for_the_latest_time() {
    let (mut slow, _) = Slow::at_rest("&t");
    slow.frame(1, 24.0);
    slow.frame(2, 48.0);
    assert_eq!(slow.requested(), 3, "the zoom is asked for at once");
    slow.poll();
    slow.frame(2, 48.0);
    assert_eq!(slow.requested(), 3, "the sheet of the zoom tells the time already");
}

/// The same in the whole window.
#[test]
fn the_print_view_keeps_its_sheet_when_an_edit_and_the_clock_come_together() {
    let mut w = print_view("Printed &t");
    let before = preview(&w);
    assert_eq!(before["drawn"], true, "{before}");
    w.state_mut().execute("file.set_print_header_footer", &json!({"header_left": "Floor 2, printed &t"})).unwrap();
    w.state_mut().session.pin_clock(Some(MOMENT + 1));
    w.step();
    let now = preview(&w);
    assert_eq!(now["drawn"], true, "{now}");
    assert_eq!(now["requested"].as_u64(), before["requested"].as_u64().map(|n| n + 1), "and asks for the new one: {now}");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The plan the preview draws is made again when what its date and time fields tell has changed, and only then.
#[test]
fn the_plan_is_made_again_when_its_fields_tell_another_moment() {
    const DAY: i64 = 86_400;
    for (header, later, again) in
        [("&t", 1, true), ("&T", 60, true), ("&d", 1, false), ("&D", DAY, true), ("&d", DAY, true), ("&p of &P", DAY, false), ("&&t", DAY, false)]
    {
        let mut w = print_view(header);
        let before = w.state_mut().print_plan().unwrap();
        assert!(Arc::ptr_eq(&before, &w.state_mut().print_plan().unwrap()), "{header}: kept while the clock stands still");
        w.state_mut().session.pin_clock(Some(MOMENT + later));
        let after = w.state_mut().print_plan().unwrap();
        assert_eq!(!Arc::ptr_eq(&before, &after), again, "{header}, {later} seconds on");
        assert_eq!(before != after, again, "{header}, {later} seconds on: what the sheets print");
    }
}
