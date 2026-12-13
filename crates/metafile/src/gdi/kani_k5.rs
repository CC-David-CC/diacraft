//! Kani proofs of group K5 of the 0.2.6-code Kani survey (task), beside the functions of the parent module; written by that group.
//!
//! The object table and the saved states of the GDI interpreter: the indices a hostile EMF or WMF names are untrusted, and a
//! wrong slot would be a silently wrong pen. Each harness builds a `Gdi` of its own and forgets it at the end (its `Rc`s are never dropped,
//! so no drop glue runs). The saved states and the state of the moment are told apart by their `map_mode`, which none of the functions proved
//! here reads; the objects in the table by their address (`Rc::ptr_eq`).
//!
//! **Bounds.** `create_next` and `select` are proved over tables of up to four slots, `restore` over two saved states (its first form, up to
//! three saved states of a drawn number, ran CBMC out of memory). `create_next` is proved from any table that keeps the law of the search's
//! start (no free slot below it), which it keeps in turn (the harness checks it after). `create` and `delete` are out of Kani's reach here:
//! their harnesses, over four slots and then over three, ran CBMC out of memory both times.

use std::rc::Rc;

use super::{BLACK, Brush, Dc, FontObj, Gdi, Obj, Pen, PenStyle, Surface, default_font, default_pen};

/// The saved states of the harness of `restore`, a fixed number.
const SAVED: usize = 2;
/// The most slots of a table a harness draws.
const SLOTS: usize = 4;
/// The mark of the state of the moment; saved state `i` is marked `i`.
const MOMENT: u32 = 100;
/// The colour of the pens and brushes a table holds, which no stock object has.
const MARK: [u8; 4] = [1, 2, 3, 255];

/// A `Gdi` with `depth` saved states, the table `objects` and its search start, and `handles` slots.
fn gdi(depth: usize, objects: Vec<Option<Obj>>, first_free: usize, handles: usize) -> Gdi {
    let base = Dc::start();
    let mut stack = Vec::with_capacity(SAVED);
    for i in 0..depth {
        let mut state = base.clone();
        state.map_mode = i as u32;
        stack.push(state);
    }
    let mut dc = base;
    dc.map_mode = MOMENT;
    Gdi { dc, stack, objects, first_free, handles, surface: Surface::Wmf { frame: [1.0, 1.0] }, building: None, built: None, dpi_y: 96.0 }
}

/// A slot of any kind: empty, or an object that is not drawn with, or (when `drawn`) a pen, a brush or a font of its own.
fn any_slot(drawn: bool) -> Option<Obj> {
    match kani::any::<u8>() {
        0 => None,
        1 if drawn => Some(Obj::Pen(Rc::new(Pen { color: MARK, ..(*default_pen()).clone() }))),
        2 if drawn => Some(Obj::Brush(Rc::new(Brush::Solid(MARK)))),
        3 if drawn => Some(Obj::Font(Rc::new(FontObj { weight: 700, ..(*default_font()).clone() }))),
        _ => Some(Obj::Other),
    }
}

/// A table of up to `most` slots of any kinds (`most` is at most [`SLOTS`]).
fn any_table(drawn: bool, most: usize) -> Vec<Option<Obj>> {
    let len: usize = kani::any_where(|n| *n <= most);
    let mut table = Vec::with_capacity(SLOTS + 2);
    for _ in 0..len {
        table.push(any_slot(drawn));
    }
    table
}

/// The stock pen of the start: one black pixel, solid.
fn is_default_pen(p: &Pen) -> bool {
    !p.null && p.cosmetic && p.width == 1.0 && p.color == BLACK && matches!(p.dash, PenStyle::Solid) && !p.inside
}

/// The stock font of the start: no family, the default size, normal weight.
fn is_default_font(f: &FontObj) -> bool {
    f.family.is_empty() && f.height == 0.0 && f.weight == 400 && !f.italic
}

/// `restore` (`EMR_RESTOREDC`) for **any** count, over two saved states: a count of −1 or −2 makes the latest saved state or the
/// one below it the state of the moment and keeps exactly the ones below it; any other count, −3, `i32::MIN`, 0 and every positive count
/// included, changes nothing. (The smaller form: the same law over up to three saved states, their number drawn, ran CBMC out of memory.)
#[kani::proof]
#[kani::unwind(4)]
fn restoring_two_saved_states_pops_exactly_the_ones_a_negative_count_asks_for() {
    let n: i32 = kani::any();
    let mut g = gdi(SAVED, Vec::new(), 0, 0);
    g.restore(n);
    let k = if n < 0 { n.unsigned_abs() as usize } else { 0 };
    if (1..=SAVED).contains(&k) {
        assert!(g.stack.len() == SAVED - k);
        assert!(g.dc.map_mode == (SAVED - k) as u32);
    } else {
        assert!(g.stack.len() == SAVED);
        assert!(g.dc.map_mode == MOMENT);
    }
    for (i, state) in g.stack.iter().enumerate() {
        assert!(state.map_mode == i as u32);
    }
    std::mem::forget(g);
    kani::cover!(k == SAVED, "both saved states popped");
    kani::cover!(k == 1, "the latest popped");
    kani::cover!(k == SAVED + 1, "one deeper than the states saved");
    kani::cover!(n == i32::MIN, "the least count");
    kani::cover!(n > 0, "a positive count");
}

/// `create_next` (WMF objects) from **any** table of up to four slots, empty or taken, and any search start that has no free slot below
/// it: the object goes into the first free slot, or a new one at the end when none is free; no other slot changes; and the search starts just
/// past it after, so the table keeps the law of the search's start.
#[kani::proof]
#[kani::unwind(6)]
fn a_wmf_object_takes_the_first_free_slot_and_the_search_starts_past_it() {
    let objects = any_table(false, SLOTS);
    let len = objects.len();
    let before: Vec<bool> = objects.iter().map(Option::is_some).collect();
    let first_free: usize = kani::any_where(|f| *f <= len);
    kani::assume(before.iter().take(first_free).all(|taken| *taken));
    let free = before.iter().position(|taken| !taken).unwrap_or(len);
    let mut g = gdi(0, objects, first_free, 0);
    let pen = default_pen();
    g.create_next(Obj::Pen(Rc::clone(&pen)));
    assert!(g.objects.len() == len.max(free + 1));
    assert!(matches!(g.objects.get(free), Some(Some(Obj::Pen(p))) if Rc::ptr_eq(p, &pen)));
    for (i, slot) in g.objects.iter().enumerate() {
        if i != free {
            assert!(slot.is_some() == before.get(i).is_some_and(|was| *was));
        }
    }
    assert!(g.first_free == free + 1);
    assert!(g.objects.iter().take(g.first_free).all(Option::is_some));
    std::mem::forget(g);
    kani::cover!((len == SLOTS) & (free == SLOTS), "a full table grows by one");
    kani::cover!((first_free < free) & (free < len), "taken slots passed over, then a free one");
    kani::cover!((first_free == free) & (free < len), "the search's start is free");
}

/// `select` (`EMR_SELECTOBJECT`) of **any** index, over a table of up to four slots of any kinds: an index with the high bit set
/// names a stock object, which becomes the current one of its kind (brushes 0 to 5, pens 6 to 8, fonts 10 to 17), and any other stock number
/// changes nothing; an index without it makes the very object of its slot the current one of its kind; an empty slot, an index past the table
/// and an object that is not drawn with change nothing. The other kinds never change.
#[kani::proof]
#[kani::unwind(6)]
fn selecting_an_index_makes_current_exactly_the_object_it_names() {
    let objects = any_table(true, SLOTS);
    let mut g = gdi(0, objects, 0, SLOTS + 1);
    let (pen, brush, font) = (Rc::clone(&g.dc.pen), Rc::clone(&g.dc.brush), Rc::clone(&g.dc.font));
    let index: u32 = kani::any();
    let named = if index & 0x8000_0000 == 0 { g.objects.get(index as usize).cloned().flatten() } else { None };
    g.select(index);
    let pen_moved = !Rc::ptr_eq(&g.dc.pen, &pen);
    let brush_moved = !Rc::ptr_eq(&g.dc.brush, &brush);
    let font_moved = !Rc::ptr_eq(&g.dc.font, &font);
    let stock = index & 0x7FFF_FFFF;
    if index & 0x8000_0000 != 0 {
        assert!(brush_moved == (stock <= 5));
        assert!(pen_moved == (6..=8).contains(&stock));
        assert!(font_moved == (0x0A..=0x11).contains(&stock));
        if stock == 4 {
            assert!(matches!(*g.dc.brush, Brush::Solid(c) if c == BLACK));
        }
        if stock == 5 {
            assert!(matches!(*g.dc.brush, Brush::Null));
        }
        if stock == 7 {
            assert!(is_default_pen(&g.dc.pen));
        }
        if stock == 8 {
            assert!(g.dc.pen.null);
        }
        if font_moved {
            assert!(is_default_font(&g.dc.font));
        }
    } else {
        match &named {
            Some(Obj::Pen(p)) => {
                assert!(Rc::ptr_eq(&g.dc.pen, p) && !brush_moved && !font_moved);
            }
            Some(Obj::Brush(b)) => {
                assert!(Rc::ptr_eq(&g.dc.brush, b) && !pen_moved && !font_moved);
            }
            Some(Obj::Font(f)) => {
                assert!(Rc::ptr_eq(&g.dc.font, f) && !pen_moved && !brush_moved);
            }
            Some(Obj::Other) | None => {
                assert!(!pen_moved && !brush_moved && !font_moved);
            }
        }
    }
    std::mem::forget(g);
    let high = index & 0x8000_0000 != 0;
    kani::cover!(matches!(named, Some(Obj::Pen(_))), "a pen of the table");
    kani::cover!(matches!(named, Some(Obj::Font(_))), "a font of the table");
    kani::cover!(matches!(named, Some(Obj::Other)), "an object not drawn with");
    kani::cover!(high & (stock == 8), "the stock null pen");
    kani::cover!(high & (stock == 9), "a stock number that names nothing drawn with");
    kani::cover!(high & (stock == 0x11), "the last stock font");
}
