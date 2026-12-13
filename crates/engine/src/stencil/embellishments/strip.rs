//! Silt Chain's functional border keeps its page-local Height and H1 X as the two editable results of a grip adjustment.
//! Ordinary resizing keeps the guarded height. A typed X-only edit changes the run independently.

use super::super::{MasterSpec, MemberSpec, OwnedPath, length, put};
use super::{Frame, Ink, WHOLE, apply, filled, member, stroked};
use diacraft_doc::{Cell, Shape};
use std::sync::Arc;

fn stop() -> Vec<OwnedPath> {
    vec![Frame::new(1.0, 4.0).disk((0.5, 2.0), 0.24)]
}
fn chain() -> Vec<OwnedPath> {
    let f = Frame::new(15.0, 1.0);
    let mut marks = Vec::new();
    for i in 0..15 {
        let x = f64::from(i);
        marks.extend(f.run(&[(x, 0.5), (x + 0.5, 0.70), (x + 1.0, 0.5), (x + 0.5, 0.30), (x, 0.5)]));
    }
    vec![super::path(false, super::Flag::Off, marks)]
}
pub(super) static MEMBERS: [MemberSpec; 3] = [member("Left stop", WHOLE, stop), member("Chain", WHOLE, chain), member("Right stop", WHOLE, stop)];

pub(super) fn paint(spec: &MasterSpec, shape: &mut Shape) {
    // Every member spans the frame vertically. A terminal's own width is a quarter of the border height, bounded to a fifth of its width.
    let end = "MIN(Sheet.5!Height*0.25,Sheet.5!Width*0.2)";
    let extent = format!("(Sheet.5!Width-2*{end})*MAX(0.1,MIN(1,Sheet.5!Controls.Length.X/(Sheet.5!Width*0.131)))");
    for (index, (width, pin)) in
        [(end.to_owned(), format!("{end}/2")), (extent.clone(), format!("{end}+({extent})/2")), (end.to_owned(), format!("1.5*{end}+{extent}"))]
            .into_iter()
            .enumerate()
    {
        let Some(member) = shape.children.get_mut(index) else {
            continue;
        };
        let member = Arc::make_mut(member);
        apply(if index == 1 { stroked(Ink::Teal, 2.0) } else { filled(Ink::Black) }, member);
        let cells = &mut Arc::make_mut(&mut member.sheet).cells;
        if index == 1 {
            put(cells, "LineWeight", length(2.0 * spec.width / 300.0));
        }
        for (name, expr) in [("PinX", pin), ("Width", width)] {
            put(cells, name, Cell::with_formula(&format!("GUARD({expr})"), None));
        }
    }
}
