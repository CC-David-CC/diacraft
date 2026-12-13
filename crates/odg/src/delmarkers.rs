//! Deleted-member markers in an `.odg`. A marker is a shape with `Del` ([`Shape::del`]): no shape of the drawing, kept for the save only.
//!
//! **The writer gives a marker no element.** It takes the markers out of the drawing before anything is made of it ([`take`]), so that the element index, the high-water mark, the names of a
//! group's members and the stamps over them, the box of a group's members and the splice into a file never meet one, and puts them in DiaCraft's data beside their parent's link to its master: the
//! `group` entry of a marker's group and the `page` entry of a marker at a page's top level (`ext::docfile`), or, for a shape whose members are all markers, the `vsdx` shell of the one element it
//! is written as (`ext::native`). The reader puts each back at its place ([`put_back`]).

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Page, Shape, ShapeList};
use diacraft_sort::SharedSort as _;

/// A marker, and how many of its parent's member shapes (no marker counted) come before it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Marker {
    pub at: u32,
    pub shape: Arc<Shape>,
}

/// The markers of a drawing, by the page's `ID` and the `ID` of the shape that holds them (`None` for the page's top level), each list in the order of the siblings.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Markers {
    held: HashMap<(u32, Option<u32>), Vec<Marker>>,
}

impl Markers {
    /// The markers the shape `parent` of the page `page` holds (the page's top level for `None`).
    pub(crate) fn of(&self, page: u32, parent: Option<u32>) -> &[Marker] {
        self.held.get(&(page, parent)).map_or(&[], Vec::as_slice)
    }
}

/// `doc` without its markers, and the markers; `None` when it holds none, which costs a look at each shape and makes nothing. **Masters are left whole**: their shapes go into DiaCraft's document
/// file as they are, markers and all (R28 item 7).
pub(crate) fn take(doc: &Document) -> Option<(Document, Markers)> {
    if !doc.pages.iter().any(|page| holds(&page.shapes)) {
        return None;
    }
    let mut out = doc.clone();
    let mut markers = Markers::default();
    for at in 0..doc.pages.len() {
        let Some(page) = doc.pages.get(at) else { continue };
        let Some(shapes) = strip(&page.shapes, (page.id, None), 1, &mut markers) else { continue };
        if let Some(slot) = out.pages.get_mut(at) {
            Arc::make_mut(slot).shapes = shapes;
        }
    }
    Some((out, markers))
}

/// [`take`] for one page.
pub(crate) fn take_page(page: &Page) -> Option<(Page, Markers)> {
    if !holds(&page.shapes) {
        return None;
    }
    let mut markers = Markers::default();
    let shapes = strip(&page.shapes, (page.id, None), 1, &mut markers)?;
    let mut copy = page.clone();
    copy.shapes = shapes;
    Some((copy, markers))
}

/// Whether a list of shapes holds a marker at any depth.
fn holds(list: &ShapeList) -> bool {
    let mut stack: Vec<&Arc<Shape>> = list.iter().collect();
    while let Some(shape) = stack.pop() {
        if shape.del {
            return true;
        }
        stack.extend(shape.children.iter());
    }
    false
}

/// `list` without its markers at any depth, with the markers put in `markers`; `None` when it holds none. The depth is the model's own cap: the recursion goes no deeper, and a list past it is left
/// as it is.
fn strip(list: &ShapeList, (page, parent): (u32, Option<u32>), depth: usize, markers: &mut Markers) -> Option<ShapeList> {
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(list.len());
    let mut changed = false;
    for shape in list.iter() {
        if shape.del {
            let at = u32::try_from(out.len()).unwrap_or(u32::MAX);
            markers.held.entry((page, parent)).or_default().push(Marker { at, shape: Arc::clone(shape) });
            changed = true;
            continue;
        }
        let inner = (depth < MAX_SHAPE_DEPTH && !shape.children.is_empty())
            .then(|| strip(&shape.children, (page, Some(shape.id)), depth.saturating_add(1), markers))
            .flatten();
        match inner {
            Some(children) => {
                let mut copy = Shape::clone(shape);
                copy.children = children;
                out.push(Arc::new(copy));
                changed = true;
            }
            None => out.push(Arc::clone(shape)),
        }
    }
    changed.then(|| ShapeList::from_vec(out))
}

/// Puts `markers`, each with how many member shapes come before it, back among `shapes` (R28 item 4): each goes after the first `at` shapes that are no marker (after the last when there are fewer),
/// and those that come to one place keep the order given. **A marker that an element of the file already gave** (a file an earlier build wrote, R28 item 7) **is not put again.**
pub(crate) fn put_back(shapes: &mut Vec<Arc<Shape>>, mut markers: Vec<(u32, Arc<Shape>)>) {
    if markers.is_empty() {
        return;
    }
    let mut given: HashMap<(u32, Option<u32>), usize> = HashMap::new();
    for shape in shapes.iter().filter(|s| s.del) {
        let n = given.entry((shape.id, shape.master_shape)).or_insert(0);
        *n = n.saturating_add(1);
    }
    markers.retain(|(_, marker)| match given.get_mut(&(marker.id, marker.master_shape)) {
        Some(n) if *n > 0 => {
            *n = n.saturating_sub(1);
            false
        }
        _ => true,
    });
    // A place past the members is the end, where it joins the markers that come to the end by their own place and keeps its order among them; then a stable sort.
    let members = u32::try_from(shapes.iter().filter(|s| !s.del).count()).unwrap_or(u32::MAX);
    for (at, _) in &mut markers {
        *at = (*at).min(members);
    }
    markers.shared_sort_by_key(|(at, _)| *at);
    let mut queue = markers.into_iter().peekable();
    let mut out: Vec<Arc<Shape>> = Vec::with_capacity(shapes.len().saturating_add(queue.len()));
    let mut before = 0u32;
    for shape in shapes.drain(..) {
        if !shape.del {
            while let Some((_, marker)) = queue.next_if(|(at, _)| *at <= before) {
                out.push(marker);
            }
            before = before.saturating_add(1);
        }
        out.push(shape);
    }
    out.extend(queue.map(|(_, marker)| marker));
    *shapes = out;
}

/// Whether `marker` and the shapes under it are no deeper than the model holds shapes, beside `above` groups already round it. A marker is read from a file of any hand.
pub(crate) fn fits(marker: &Shape, above: usize) -> bool {
    let mut stack: Vec<(&Shape, usize)> = vec![(marker, above.saturating_add(1))];
    while let Some((shape, depth)) = stack.pop() {
        if depth > MAX_SHAPE_DEPTH {
            return false;
        }
        stack.extend(shape.children.iter().map(|c| (&**c, depth.saturating_add(1))));
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn marker(ms: u32) -> Arc<Shape> {
        let mut s = Shape::new(u32::MAX);
        s.del = true;
        s.master_shape = Some(ms);
        Arc::new(s)
    }

    fn member(id: u32) -> Arc<Shape> {
        Arc::new(Shape::new(id))
    }

    fn kinds(shapes: &[Arc<Shape>]) -> Vec<(bool, u32)> {
        shapes.iter().map(|s| (s.del, s.master_shape.unwrap_or(s.id))).collect()
    }

    #[test]
    fn taking_the_markers_out_says_how_many_members_come_before_each_and_putting_them_back_gives_the_list_again() {
        let list = ShapeList::from_vec(vec![marker(1), member(11), marker(2), marker(3), member(12), marker(4)]);
        let mut markers = Markers::default();
        let stripped = strip(&list, (1, Some(10)), 1, &mut markers).unwrap();
        assert_eq!(stripped.iter().map(|s| s.id).collect::<Vec<_>>(), [11, 12]);
        let ats: Vec<(u32, u32)> = markers.of(1, Some(10)).iter().map(|m| (m.at, m.shape.master_shape.unwrap())).collect();
        assert_eq!(ats, [(0, 1), (1, 2), (1, 3), (2, 4)]);
        let mut back: Vec<Arc<Shape>> = stripped.iter().cloned().collect();
        put_back(&mut back, markers.of(1, Some(10)).iter().map(|m| (m.at, Arc::clone(&m.shape))).collect());
        assert_eq!(kinds(&back), kinds(&list.iter().cloned().collect::<Vec<_>>()));
    }

    #[test]
    fn a_place_past_the_members_is_the_end_and_an_element_gives_its_marker_once() {
        let mut shapes = vec![member(11)];
        put_back(&mut shapes, vec![(9, marker(7)), (1, marker(8))]);
        assert_eq!(kinds(&shapes), [(false, 11), (true, 7), (true, 8)], "both come to the end, in the order given");
        let mut old = vec![member(11), marker(7), member(12)];
        put_back(&mut old, vec![(1, marker(7)), (2, marker(7))]);
        assert_eq!(kinds(&old), [(false, 11), (true, 7), (false, 12), (true, 7)], "one marker is the element's, the other the entry's");
    }

    #[test]
    fn a_list_with_no_marker_is_left_as_it_is() {
        let list = ShapeList::from_vec(vec![member(1), member(2)]);
        let mut markers = Markers::default();
        assert!(strip(&list, (1, None), 1, &mut markers).is_none() && !holds(&list));
        assert_eq!(markers, Markers::default());
    }
}
