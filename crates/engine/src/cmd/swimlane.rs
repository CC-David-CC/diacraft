//! Swimlanes: `swimlane.create`, `swimlane.insert`, `swimlane.insert_phase`, `swimlane.move`, `swimlane.resize`, `swimlane.orientation`, `swimlane.direction`,
//! `swimlane.rotate_label`, `swimlane.style` and the query `swimlane.info`: the Cross-Functional Flowchart's lanes and phases. The rules are in `draw/container/swimlane.rs`,
//! `draw/container/lists.rs`, `draw/container/swimlane_direction.rs` and `docs/editing-commands.md` ("Swimlanes").
//! Lengths are paper inches, as every command's are.

use serde_json::{Value, json};

use super::params::{optional_number, optional_whole, page_for, required_ids, units_per_inch};
use super::{CommandSpec, has_document, optional_text, required_u32};
use crate::Session;
use crate::draw::container::swimlane::{self, Create, DEFAULT_THICKNESS_INCHES, Inserted, MAX_NEW, POOL_LANE_LABEL, Place, PoolCreate, Sizes};
use crate::draw::container::swimlane_direction;
use crate::draw::container::swimlane_style::{self, FlowchartStyle, find_flowchart_style};
use crate::draw::container::{Dir, MIN_INCHES};
use crate::draw::{self, Problem};
use crate::error::{Result, bad, failed};
use crate::stencil::swimlane::{LANE_LABEL, PHASE_LABEL};
use crate::stencil::{MasterSpec, xfunc};
use crate::undo_label;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "swimlane.info",
            "Swimlane Properties",
            ["Cross-Functional Flowchart"],
            None,
            "ids: array of whole numbers, optional, the shapes to tell the part of (each that is the frame, a list, a lane or a phase of a structure is listed in `selected` with its role); \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes, else the first page that is not a background). Each structure tells its `style`, \
             the id of the Style gallery's look its frame names, or null for one that names none (a pool, another program's), its `margin`, the frame's \
             margin in inches as the Margins menu marks it, and its `direction`, left_to_right or right_to_left",
            has_document,
            info
        ),
        cmd!(
            "swimlane.create",
            "Add Swimlanes",
            ["Cross-Functional Flowchart"],
            None,
            "orientation: text, optional, horizontal (lanes one under the next, the default) or vertical (side by side); lanes: whole number, optional, 1 to 256 (default 3); \
             phases: whole number, optional, 0 to 256 (default 0, no list of phases); x: number, optional, the left edge of the first lane in inches from the page's left edge (default 0.5); \
             y: number, optional, the top edge of the first lane in inches from the page's bottom edge (default 0.5 inch below the page's top); length: number, optional, how long every lane is in inches \
             (default the page's width less 1 inch for horizontal lanes, its height less 1 for vertical ones); thickness: number, optional, how thick each lane is in inches (default 1.25); \
             label: text, optional, the lane label (default Function); labels: array of texts, optional, each lane's own title, the first lane first, at most as many as the lanes \
             (the others take `label`, and with no `lanes` there are as many lanes as titles); thicknesses: array of numbers, optional, each lane's own thickness in inches, at least 0.4, the \
             first lane first, at most as many as the lanes (the others take `thickness`, and with no `lanes` and no `labels` there are as many lanes as thicknesses); phase_label: text, \
             optional, the phase label (default Phase); style: text, optional, one of the Style gallery's eight looks \
             (`swimlane.style`, default no-fill-1, Style No Fill 1); margin: number, optional, the margin round the frame's lists and round what each lane holds, in inches, for the new \
             frame and every new lane (default a new structure's: 0.25 in a US-units drawing, 7.5 mm in a metric one); phase_band: number, optional, how thick the band of the phases' titles is, in inches from 0.1 to 4 \
             (default 0.35, and the structure keeps it); page: whole number, optional, the id of the page \
             (default: the first page that is not a background). A frame that holds a list of lanes and, for phases, a list of phases is made at the back of the page, and it takes no shape that lies under it",
            has_document,
            create
        ),
        cmd!(
            "swimlane.insert",
            "Insert Swimlane",
            ["Cross-Functional Flowchart", "Insert", "Swimlane"],
            None,
            "lane: whole number, optional, a lane (the new lane goes before or after it) or another part of the structure (it goes at the end), and left out it is the page's first structure, at the end; \
             where: text, optional, before or after (default after); label: text, optional, the label (default Function); page: whole number, optional, the id of the page \
             (default: the page that has the shape named). The new lane is as thick as the lane next to it, and the lanes after it, with what they hold, make room",
            has_document,
            insert
        ),
        cmd!(
            "swimlane.insert_phase",
            "Insert Separator",
            ["Cross-Functional Flowchart", "Insert", "Separator"],
            None,
            "phase: whole number, optional, the phase to split (default the last of the structure that the shape named belongs to, or of the page's first); where: text, optional, before or after (default after): the new phase is the \
             first or the second part; at: number, optional, where to split, in inches from the page's left edge (horizontal lanes) or bottom edge (vertical lanes) (default the middle of the phase); \
             label: text, optional, the new phase's label (default Phase); page: whole number, optional, the id of the page. A structure with no phases is given a list of two. The length of the lanes is not changed",
            has_document,
            insert_phase
        ),
        cmd!(
            "swimlane.move",
            "Move Swimlane",
            ["Cross-Functional Flowchart", "Arrange"],
            None,
            "lane: whole number, a lane or a phase; to: whole number, its place in its list, from 0: it takes what it holds, and the others make room (dragging a lane by its header does the same); \
             page: whole number, optional, the id of the page (default: the page that has the shape)",
            has_document,
            move_lane
        ),
        cmd!(
            "swimlane.resize",
            "Resize Swimlane",
            ["Cross-Functional Flowchart", "Arrange"],
            None,
            "id: whole number, the shape: a lane, a phase, the list of lanes or the frame; size: number, optional, a lane's thickness or a phase's width in inches, at least 0.4 (a phase made wider takes the room \
             from the next one, and the length of the lanes does not change); length: number, optional, how long the lanes are in inches, all of them, and the last phase takes the difference; \
             page: whole number, optional, the id of the page (default: the page that has the shape)",
            has_document,
            resize
        ),
        cmd!(
            "swimlane.orientation",
            "Swimlane Orientation",
            ["Cross-Functional Flowchart", "Arrange"],
            None,
            "orientation: text, horizontal (lanes one under the next) or vertical (side by side); id: whole number, optional, any shape that is a part of the structure (default the page's first): it is turned over its \
             diagonal about its top left corner, the k-th lane staying the k-th, and what a lane holds staying in it; page: whole number, optional, the id of the page",
            has_document,
            orientation
        ),
        cmd!(
            "swimlane.direction",
            "Swimlane Direction",
            ["Cross-Functional Flowchart", "Arrange", "Direction"],
            None,
            "direction: text, left_to_right or right_to_left; id: whole number, optional, any shape that is a part of the structure (default the page's first); page: whole number, optional, the id \
             of the page. Right to Left is the structure seen in a mirror: the lanes' labels go to their right end, the phases swap their order and keep their widths, what the lanes hold goes to \
             the mirrored place, standing lanes run from the right with their phase labels at the right, and the frame keeps its box unless its title is down a side (a Side Title style's bar, a pool's \
             name strip): that title goes to the other side and the box moves by its width (the page grows for it when its Auto Size is on). The page's routing flows the same way where its style takes a direction and the lanes lie across \
             the page, and standing lanes leave it. A pool turns as any other structure. One undo step, and none for the direction it has already. A structure another program drew is refused",
            has_document,
            direction
        ),
        cmd!(
            "swimlane.rotate_label",
            "Rotate Lane Label",
            ["Cross-Functional Flowchart", "Design"],
            None,
            "ids: array of whole numbers, lanes (a frame or a list names all its lanes): the label's strip goes from the left of the lane to its top, or back, and the text turns with it and stays; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            rotate_label
        ),
        cmd!(
            "swimlane.style",
            "Apply Style",
            ["Cross-Functional Flowchart", "Design", "Style"],
            None,
            "style: text, one of the Style gallery's twelve tiles: no-fill-1, no-fill-2, no-fill-3, fill-1, fill-2, fill-3 (the title bar across the top), side-no-fill-1, side-no-fill-2, \
             side-no-fill-3, side-fill-1, side-fill-2, side-fill-3 (down the left); id: whole number, optional, any shape that is a part of the structure (default the page's first); page: whole \
             number, optional, the id of the page. The frame fills its title bar and, but for an ordinary 2, an edge band beside it, and grows outside its lists for them. The lists take the \
             inside's fill (none for No Fill, #7098AA for with Fill), and each lane fills its label strip. Every style draws a #0C445E line on every edge of the frame and the lanes, and a 3 \
             is its 1 with lane title bands a fifth wider (12 mm). One undo step, and none for the style the structure has. A pool is refused",
            has_document,
            style
        ),
    ]
}

/// The list of texts `key` names, if it names one: at most [`MAX_NEW`], each a text.
fn text_list<'a>(p: &'a Value, key: &str, cmd: &str) -> Result<Vec<&'a str>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            if items.len() > MAX_NEW {
                return Err(bad(cmd, format!("`{key}` holds at most {MAX_NEW} titles, one for each lane")));
            }
            items.iter().map(|v| v.as_str().ok_or_else(|| bad(cmd, format!("`{key}` is a list of texts")))).collect()
        }
        Some(_) => Err(bad(cmd, format!("`{key}` is a list of texts, one for each lane"))),
    }
}

/// The list of numbers `key` names, if it names one: at most [`MAX_NEW`], each a finite number (paper inches).
fn number_list(p: &Value, key: &str, cmd: &str) -> Result<Vec<f64>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(items)) => {
            if items.len() > MAX_NEW {
                return Err(bad(cmd, format!("`{key}` holds at most {MAX_NEW} numbers, one for each lane")));
            }
            items
                .iter()
                .map(|v| v.as_f64().filter(|n| n.is_finite()).ok_or_else(|| bad(cmd, format!("`{key}` is a list of numbers in inches"))))
                .collect()
        }
        Some(_) => Err(bad(cmd, format!("`{key}` is a list of numbers, one for each lane"))),
    }
}

/// The `style` named, if one is: one of the table's.
fn optional_style(p: &Value, cmd: &str) -> Result<Option<&'static FlowchartStyle>> {
    match optional_text(p, "style", cmd)? {
        None => Ok(None),
        Some(word) => find_flowchart_style(word.trim()).map(Some).ok_or_else(|| bad(cmd, swimlane_style::unknown_words(word))),
    }
}

/// Puts a style on a structure → `{page, style, changed}`; the style it has already changes nothing and is no undo step.
fn style(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.style";
    let style =
        optional_style(p, ID)?.ok_or_else(|| bad(ID, "missing `style`: one of the Style gallery's looks, such as no-fill-1 or side-fill-2"))?;
    let named = optional_id(p, "id", ID)?;
    let ids: Vec<u32> = named.into_iter().collect();
    let page = page_of(s, p, &ids, ID)?;
    // The style the structure has already changes nothing and is no undo step (applying the start style "changed nothing and made no undo step").
    let has = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        swimlane_style::style_of_structure(doc, page, named).map_err(|e| e.into_engine(ID))?
    };
    if has.is_some_and(|h| h.id == style.id) {
        return Ok(json!({ "page": page, "style": style.id, "changed": false }));
    }
    s.edit_if("Apply Style", |doc| {
        let before = doc.clone();
        swimlane_style::apply(doc, page, named, style).map_err(|e| e.into_engine(ID))?;
        let changed = *doc != before;
        if changed {
            // The frame grew for its bars: the page grows to take it in when its Auto Size is on (a part named stands for its structure, `grow_for_structure`).
            let part = match named {
                Some(id) => Some(id),
                None => swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?.first().map(|st| st.lane_list),
            };
            grow_for_structure(doc, page, &part.into_iter().collect::<Vec<u32>>()).map_err(|e| e.into_engine(ID))?;
        }
        Ok((json!({ "page": page, "style": style.id, "changed": changed }), changed))
    })
}

/// The page the command works on: the one named, else the first page holding all `ids`, else the first page that is not a background.
fn page_of(s: &Session, p: &Value, ids: &[u32], cmd: &str) -> Result<u32> {
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    match (named, ids.is_empty()) {
        (Some(page), _) => Ok(page),
        (None, false) => page_for(doc, None, ids, cmd),
        (None, true) => doc.first_foreground_page().map(|pg| pg.id).ok_or_else(|| bad(cmd, "the document has no pages")),
    }
}

fn optional_id(p: &Value, key: &str, cmd: &str) -> Result<Option<u32>> {
    optional_whole(p, key, cmd)
}

fn place_of(p: &Value, cmd: &str) -> Result<Place> {
    match optional_text(p, "where", cmd)? {
        None | Some("after") => Ok(Place::After),
        Some("before") => Ok(Place::Before),
        Some(other) => Err(bad(cmd, format!("`where` is before or after, not `{}`", crate::error::shown(other)))),
    }
}

fn dir_of(word: &str, cmd: &str) -> Result<Dir> {
    match word {
        "horizontal" => Ok(Dir::Down),
        "vertical" => Ok(Dir::Across),
        other => Err(bad(cmd, format!("`orientation` is horizontal or vertical, not `{}`", crate::error::shown(other)))),
    }
}

fn dir_word(dir: Dir) -> &'static str {
    match dir {
        Dir::Down => "horizontal",
        Dir::Across => "vertical",
    }
}

/// The word of the way a flowchart runs.
fn flow_word(right_to_left: bool) -> &'static str {
    if right_to_left { "right_to_left" } else { "left_to_right" }
}

/// A new part follows the page's theme (unless Apply Theme to New Shapes, `follow`, is off) and joins the active layers, and the page grows to take it in when its Auto Size is on, all in
/// the command's own undo step. **The page grows for the whole structure the part is in** ([`grow_for_structure`]), since a lane put in the list makes the lanes after it move.
fn settle_new(doc: &mut diacraft_doc::Document, page: u32, ids: &[u32], follow: bool) -> std::result::Result<(), Problem> {
    for id in ids {
        crate::theme::new_shapes(doc, page, &[*id], follow)?;
        draw::layers::join_active(doc, page, *id)?;
    }
    grow_for_structure(doc, page, ids)
}

/// Asks Auto Size (`draw::fit_page`: whole sheets of the printer paper) to take in the shapes `ids` **and the frame and the lists of the structure each is a part of**
/// (ours, issue 4 of the demo video). Looks at the shapes a command named or made, and no others; a lane inserted before another, a lane made
/// thicker and a structure turned over its diagonal put the lanes after it where there was none, and the lane that is pushed past the edge is not the one that was made. A list is the box of its
/// lanes and the frame the box of its lists, so these two take in the lane that lies furthest. With Auto Size off nothing grows, as for any other shape (the page is the person's to size).
fn grow_for_structure(doc: &mut diacraft_doc::Document, page: u32, ids: &[u32]) -> std::result::Result<(), Problem> {
    let mut look: Vec<u32> = ids.to_vec();
    if !ids.is_empty() {
        // The structures are looked up to take in more than the parts made. A page whose structures cannot all be read (a hostile file's list of more members than are laid out) is grown for the parts
        // made alone, as a growth that cannot be made is dropped and the command goes on (`draw::fit_page`).
        for st in swimlane::describe(doc, page).unwrap_or_default() {
            let part_of = |id: &u32| {
                st.frame == Some(*id)
                    || st.lane_list == *id
                    || st.phase_list == Some(*id)
                    || st.lanes.iter().chain(st.phases.iter()).any(|part| part.id == *id)
            };
            if ids.iter().any(part_of) {
                look.extend(st.frame.into_iter().chain([st.lane_list]).chain(st.phase_list));
            }
        }
    }
    look.sort_unstable();
    look.dedup();
    draw::fit_page(doc, page, &look).map(|_| ())
}

fn whole_in(p: &Value, key: &str, cmd: &str, default: usize, most: usize) -> Result<usize> {
    match optional_whole(p, key, cmd)? {
        None => Ok(default),
        Some(n) => {
            let n = usize::try_from(n).map_err(|_| bad(cmd, format!("`{key}` is too large")))?;
            if n > most {
                return Err(bad(cmd, format!("`{key}` must be at most {most}")));
            }
            Ok(n)
        }
    }
}

fn part_json(parts: &[swimlane::PartInfo], size_key: &str) -> Vec<Value> {
    parts.iter().map(|p| json!({ "id": p.id, size_key: p.size, "heading": p.heading.word(), "text": p.text, "rect": p.rect })).collect()
}

/// → `{page, structures: [{frame, lane_list, phase_list, orientation, direction, length, margin, rect, lanes: [{id, thickness, heading, text, rect}], phases: [{id, width, heading, text, rect}], style}], selected: [{id, role, lane_list}]}`
/// (a query): the structures of the page, and for the shapes named what part each is (`frame`, `lanes`, `phases`, `lane` or `phase`) and which structure it is in.
fn info(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.info";
    let ids: Vec<u32> = match p.get("ids") {
        None | Some(Value::Null) => Vec::new(),
        // A query: an empty list names no shape.
        Some(Value::Array(items)) if items.is_empty() => Vec::new(),
        Some(_) => required_ids(p, "ids", ID)?,
    };
    let page = page_of(s, p, &ids, ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let found = swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?;
    let selected = swimlane::roles_of(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
    let structures: Vec<Value> = found
        .iter()
        .map(|st| {
            json!({
                "frame": st.frame,
                "lane_list": st.lane_list,
                "phase_list": st.phase_list,
                "orientation": dir_word(st.dir),
                "direction": flow_word(st.right_to_left),
                "length": st.length,
                "margin": st.margin,
                "rect": st.rect,
                "lanes": part_json(&st.lanes, "thickness"),
                "phases": part_json(&st.phases, "width"),
                "style": st.style,
            })
        })
        .collect();
    let selected: Vec<Value> = selected.iter().map(|(id, role, list)| json!({ "id": id, "role": role, "lane_list": list })).collect();
    Ok(json!({ "page": page, "structures": structures, "selected": selected }))
}

/// Makes a structure → `{page, frame, lane_list, lanes, phase_list, phases}`.
fn create(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.create";
    let page = page_of(s, p, &[], ID)?;
    let dir = match optional_text(p, "orientation", ID)? {
        None => Dir::Down,
        Some(word) => dir_of(word, ID)?,
    };
    let labels = text_list(p, "labels", ID)?;
    let thicknesses = number_list(p, "thicknesses", ID)?;
    // With no `lanes`, as many lanes as titles, else as thicknesses, else three.
    let given = labels.len().max(thicknesses.len());
    let lanes = whole_in(p, "lanes", ID, if given > 0 { given } else { 3 }, MAX_NEW)?;
    let phases = whole_in(p, "phases", ID, 0, MAX_NEW)?;
    if lanes == 0 {
        return Err(bad(ID, format!("`lanes` must be from 1 to {MAX_NEW}")));
    }
    if labels.len() > lanes {
        return Err(bad(ID, format!("`labels` holds {} titles, more than the {lanes} lanes", labels.len())));
    }
    if thicknesses.len() > lanes {
        return Err(bad(ID, format!("`thicknesses` holds {} thicknesses, more than the {lanes} lanes", thicknesses.len())));
    }
    let (setup, k) = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        (draw::read_setup(doc, page).map_err(|e| e.into_engine(ID))?, units_per_inch(doc, page))
    };
    let x = optional_number(p, "x", ID)?.unwrap_or(0.5);
    let y = optional_number(p, "y", ID)?.unwrap_or(setup.height - 0.5);
    let room = match dir {
        Dir::Down => setup.width,
        Dir::Across => setup.height,
    };
    let length = optional_number(p, "length", ID)?.unwrap_or((room - 1.0).max(4.0));
    let thickness = optional_number(p, "thickness", ID)?.unwrap_or(DEFAULT_THICKNESS_INCHES);
    let margin = optional_number(p, "margin", ID)?;
    let phase_band = optional_number(p, "phase_band", ID)?;
    let lane_label = optional_text(p, "label", ID)?.unwrap_or(LANE_LABEL);
    let phase_label = optional_text(p, "phase_label", ID)?.unwrap_or(PHASE_LABEL);
    let style = optional_style(p, ID)?;
    let thick: Vec<f64> = thicknesses.iter().map(|t| t * k).collect();
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let made = s.edit("Add swimlanes", |doc| {
        let made = swimlane::create(
            doc,
            page,
            Create {
                dir,
                lanes,
                phases,
                left: x * k,
                top: y * k,
                length: length * k,
                thickness: thickness * k,
                lane_label,
                phase_label,
                lane_labels: &labels,
                thicknesses: &thick,
                margin,
                phase_band,
                above,
            },
        )
        .map_err(|e| e.into_engine(ID))?;
        // A new structure is Style No Fill 1 (`swimlane::create`); another style named is put on it in the same step.
        if let Some(style) = style.filter(|st| st.id != swimlane_style::DEFAULT_FLOWCHART_STYLE) {
            swimlane_style::apply(doc, page, Some(made.frame), style).map_err(|e| e.into_engine(ID))?;
        }
        let mut all = vec![made.frame, made.lane_list];
        all.extend(&made.lanes);
        all.extend(made.phase_list);
        all.extend(&made.phases);
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok(made)
    })?;
    let highest = [made.frame, made.lane_list]
        .into_iter()
        .chain(made.lanes.iter().copied())
        .chain(made.phase_list)
        .chain(made.phases.iter().copied())
        .max()
        .unwrap_or(0);
    s.note_id(page, highest);
    Ok(json!({
        "page": page,
        "frame": made.frame,
        "lane_list": made.lane_list,
        "lanes": made.lanes,
        "phase_list": made.phase_list,
        "phases": made.phases,
        "orientation": dir_word(dir),
    }))
}

fn inserted_json(page: u32, done: &Inserted) -> Value {
    let mut out = json!({ "page": page, "id": done.id, "list": done.list, "index": done.index });
    if let (Some(map), Some(made)) = (out.as_object_mut(), done.made.as_ref()) {
        map.insert("phase_list".into(), json!(made.phase_list));
        map.insert("phases".into(), json!(made.phases));
    }
    out
}

/// Inserts a lane → `{page, id, list, index}`.
fn insert(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.insert";
    let target = optional_id(p, "lane", ID)?;
    let ids: Vec<u32> = target.into_iter().collect();
    let page = page_of(s, p, &ids, ID)?;
    let place = place_of(p, ID)?;
    let label = optional_text(p, "label", ID)?.unwrap_or(LANE_LABEL);
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let done = s.edit(undo_label::INSERT_SWIMLANE, |doc| {
        let done = swimlane::insert_lane(doc, page, target, place, label, above).map_err(|e| e.into_engine(ID))?;
        settle_new(doc, page, &[done.id], follow).map_err(|e| e.into_engine(ID))?;
        Ok(done)
    })?;
    s.note_id(page, done.id);
    Ok(inserted_json(page, &done))
}

/// Inserts a separator → `{page, id, list, index}` (and `phase_list`, `phases` when the structure had no phases).
fn insert_phase(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.insert_phase";
    let target = optional_id(p, "phase", ID)?;
    let ids: Vec<u32> = target.into_iter().collect();
    let page = page_of(s, p, &ids, ID)?;
    let place = place_of(p, ID)?;
    let k = s.document().map_or(1.0, |doc| units_per_inch(doc, page));
    let at = optional_number(p, "at", ID)?.map(|a| a * k);
    let label = optional_text(p, "label", ID)?.unwrap_or(PHASE_LABEL);
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let done = s.edit("Insert separator", |doc| {
        let done = swimlane::insert_phase(doc, page, target, place, at, label, above).map_err(|e| e.into_engine(ID))?;
        let mut all = vec![done.id];
        if let Some(made) = &done.made {
            all.extend(made.phase_list);
            all.extend(&made.phases);
        }
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok((done, all))
    })?;
    s.note_id(page, done.1.iter().copied().max().unwrap_or(0));
    Ok(inserted_json(page, &done.0))
}

/// Moves a lane or a phase → `{page, id, index}`.
fn move_lane(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.move";
    let lane = required_u32(p, "lane", ID)?;
    let to = optional_whole(p, "to", ID)?.ok_or_else(|| bad(ID, "missing `to`"))?;
    let to = usize::try_from(to).map_err(|_| bad(ID, "`to` is too large"))?;
    let page = page_of(s, p, &[lane], ID)?;
    s.edit_if("Move swimlane", |doc| {
        let before = doc.clone();
        let index = swimlane::move_to(doc, page, lane, to).map_err(|e| e.into_engine(ID))?;
        let changed = *doc != before;
        Ok((json!({ "page": page, "id": lane, "index": index }), changed))
    })
}

/// Resizes → `{page, id, changed}`.
fn resize(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.resize";
    let id = required_u32(p, "id", ID)?;
    let page = page_of(s, p, &[id], ID)?;
    let (size, length) = (optional_number(p, "size", ID)?, optional_number(p, "length", ID)?);
    if size.is_none() && length.is_none() {
        return Err(bad(ID, "give `size` (a lane's thickness or a phase's width) or `length` (the lanes' length), in inches"));
    }
    let k = s.document().map_or(1.0, |doc| units_per_inch(doc, page));
    s.edit_if("Resize swimlane", |doc| {
        let changed =
            swimlane::resize(doc, page, id, Sizes { size: size.map(|v| v * k), length: length.map(|v| v * k) }).map_err(|e| e.into_engine(ID))?;
        if changed {
            grow_for_structure(doc, page, &[id]).map_err(|e| e.into_engine(ID))?;
        }
        Ok((json!({ "page": page, "id": id, "changed": changed, "least": MIN_INCHES }), changed))
    })
}

/// Turns the structure → `{page, orientation, changed}`; one that is the way asked for changes nothing and is no undo step.
fn orientation(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.orientation";
    let word = optional_text(p, "orientation", ID)?.ok_or_else(|| bad(ID, "missing `orientation`: horizontal or vertical"))?;
    let want = dir_of(word, ID)?;
    let named = optional_id(p, "id", ID)?;
    let ids: Vec<u32> = named.into_iter().collect();
    let page = page_of(s, p, &ids, ID)?;
    let id = match named {
        Some(id) => id,
        None => {
            let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
            let found = swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?;
            found.first().map(|st| st.lane_list).ok_or_else(|| bad(ID, "the page has no swimlanes: `swimlane.create` makes a structure of lanes"))?
        }
    };
    s.edit_if("Swimlane orientation", |doc| {
        let changed = swimlane::set_orientation(doc, page, id, want).map_err(|e| e.into_engine(ID))?;
        if changed {
            grow_for_structure(doc, page, &[id]).map_err(|e| e.into_engine(ID))?;
        }
        Ok((json!({ "page": page, "orientation": word, "changed": changed }), changed))
    })
}

/// Mirrors the structure → `{page, direction, changed}`; one that runs the way asked for changes nothing and is no undo step.
fn direction(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.direction";
    let word = optional_text(p, "direction", ID)?.ok_or_else(|| bad(ID, "missing `direction`: left_to_right or right_to_left"))?;
    let to_the_left = match word {
        "left_to_right" => false,
        "right_to_left" => true,
        other => return Err(bad(ID, format!("`direction` is left_to_right or right_to_left, not `{}`", crate::error::shown(other)))),
    };
    let named = optional_id(p, "id", ID)?;
    let ids: Vec<u32> = named.into_iter().collect();
    let page = page_of(s, p, &ids, ID)?;
    // The page grows for the structure when its Auto Size is on, as for Orientation: a title moved to the other side puts the frame past the page's edge.
    let id = match named {
        Some(id) => id,
        None => {
            let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
            let found = swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?;
            found.first().map(|st| st.lane_list).ok_or_else(|| bad(ID, "the page has no swimlanes: `swimlane.create` makes a structure of lanes"))?
        }
    };
    s.edit_if("Change Direction", |doc| {
        let changed = swimlane_direction::set_direction(doc, page, named, to_the_left).map_err(|e| e.into_engine(ID))?;
        if changed {
            grow_for_structure(doc, page, &[id]).map_err(|e| e.into_engine(ID))?;
        }
        Ok((json!({ "page": page, "direction": word, "changed": changed }), changed))
    })
}

/// Rotates the labels → `{page, rotated}`.
fn rotate_label(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "swimlane.rotate_label";
    let ids = required_ids(p, "ids", ID)?;
    let page = page_of(s, p, &ids, ID)?;
    s.edit("Rotate lane label", |doc| {
        let rotated = swimlane::rotate_label(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
        Ok(json!({ "page": page, "rotated": rotated }))
    })
}

/// Whether the point is in the second half of the lane whose box is `[x0, y0, x1, y1]`, in the order the lanes of `st` lie: the lower half of lanes across the page, the right half of
/// standing lanes, and the left half where those run from right to left.
fn second_half(st: &swimlane::StructureInfo, (x, y): (f64, f64), [x0, y0, x1, y1]: [f64; 4]) -> bool {
    match st.dir {
        Dir::Down => y < (y0 + y1) / 2.0,
        Dir::Across if st.right_to_left => x < (x0 + x1) / 2.0,
        Dir::Across => x > (x0 + x1) / 2.0,
    }
}

/// Whether the paper-inch point (`x`, `y`) is in the box `r` (left, bottom, right, top).
fn within(r: &Option<[f64; 4]>, x: f64, y: f64) -> bool {
    r.is_some_and(|[x0, y0, x1, y1]| x >= x0 && x <= x1 && y >= y0 && y <= y1)
}

/// A drop of a Swimlane or a Separator (horizontal or vertical) of the Cross-Functional Flowchart stencil at the paper-inch point (`x`, `y`) of page `page` (`shape.drop`): on a
/// page that has a structure of lanes a Swimlane is **inserted** in the list of lanes under the point, before the lane it is dropped on when the point is in its first half and after it when it is in
/// its second (at the end when no lane is under it), and a Separator splits the phase it is dropped across, at the point. **On a page with no lanes** a Swimlane makes a structure centred on the
/// point ([`create_by_drop`]) and a Separator is refused. → `{id, master: null, name, page, width, height}` as a drop answers.
pub(super) fn drop_part(s: &mut Session, spec: &MasterSpec, page: u32, x: f64, y: f64) -> Result<Value> {
    const ID: &str = "shape.drop";
    let found = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?
    };
    let lane = matches!(spec.id, xfunc::SWIMLANE | xfunc::SWIMLANE_VERTICAL);
    // The structure the point is over, else the page's first.
    let at = found.iter().position(|st| within(&st.rect, x, y)).unwrap_or(0);
    let Some(here) = found.get(at) else {
        if lane {
            return create_by_drop(s, spec, page, (x, y));
        }
        return Err(bad(ID, "a separator needs a cross-functional flowchart: drop a Swimlane on the page first"));
    };
    let k = s.document().map_or(1.0, |doc| units_per_inch(doc, page));
    let above = s.id_floor(page);
    if lane {
        let under = here.lanes.iter().find(|l| within(&l.rect, x, y));
        let (target, place) = match under {
            Some(lane) => {
                let [x0, y0, x1, y1] = lane.rect.unwrap_or([0.0; 4]);
                (Some(lane.id), if second_half(here, (x, y), [x0, y0, x1, y1]) { Place::After } else { Place::Before })
            }
            None => (Some(here.lane_list), Place::After),
        };
        // The tile dropped on a lane, or on the structure past its lanes, inserts a lane, as Insert, Swimlane does; the drop that makes a flowchart keeps its own name.
        let follow = s.apply_theme_to_new_shapes();
        let done = s.edit(undo_label::INSERT_SWIMLANE, |doc| {
            let done = swimlane::insert_lane(doc, page, target, place, LANE_LABEL, above).map_err(|e| e.into_engine(ID))?;
            settle_new(doc, page, &[done.id], follow).map_err(|e| e.into_engine(ID))?;
            Ok(done.id)
        })?;
        s.note_id(page, done);
        return Ok(dropped_json(s, page, done, spec.name));
    }
    // The Separator: across the phase it is dropped on, at the point; with the phases out of reach, the last.
    let phase = here.phases.iter().find(|p| within(&p.rect, x, y)).map(|p| p.id);
    let along = match here.dir {
        Dir::Down => x,
        Dir::Across => y,
    };
    let (target, split) = match phase {
        Some(id) => (Some(id), Some(along * k)),
        None => (here.phases.last().map(|p| p.id).or(Some(here.lane_list)), None),
    };
    let follow = s.apply_theme_to_new_shapes();
    let done = s.edit("Drop separator", |doc| {
        let done = swimlane::insert_phase(doc, page, target, Place::After, split, PHASE_LABEL, above).map_err(|e| e.into_engine(ID))?;
        let mut all = vec![done.id];
        if let Some(made) = &done.made {
            all.extend(made.phase_list);
            all.extend(&made.phases);
        }
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok((done.id, all))
    })?;
    s.note_id(page, done.1.iter().copied().max().unwrap_or(0));
    Ok(dropped_json(s, page, done.0, spec.name))
}

/// A Swimlane dropped on a page with no lanes: the frame, the list of lanes with one lane of the master's size, lying across the page or standing as the master says, and the list of phases
/// with one phase, the lane centred on the point. As a pool's, the size is the master's on paper where the page's scale is beyond the range of eight (`draw::drop_scale::built_in_fit`).
fn create_by_drop(s: &mut Session, spec: &MasterSpec, page: u32, (x, y): (f64, f64)) -> Result<Value> {
    const ID: &str = "shape.drop";
    let dir = if spec.id == xfunc::SWIMLANE_VERTICAL { Dir::Across } else { Dir::Down };
    let k = s.document().map_or(1.0, |doc| units_per_inch(doc, page));
    let ((width, height), inch) = draw::drop_scale::built_in_fit(spec.width, spec.height, k);
    let (length, thickness) = match dir {
        Dir::Down => (width, height),
        Dir::Across => (height, width),
    };
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let made = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let request = Create {
            dir,
            lanes: 1,
            phases: 1,
            left: x * k - width / 2.0,
            top: y * k + height / 2.0,
            length,
            thickness,
            lane_label: LANE_LABEL,
            phase_label: PHASE_LABEL,
            lane_labels: &[],
            thicknesses: &[],
            margin: None,
            phase_band: None,
            above,
        };
        let made = swimlane::create_in_unit(doc, page, request, inch).map_err(|e| e.into_engine(ID))?;
        let mut all = vec![made.frame, made.lane_list];
        all.extend(made.phase_list);
        all.extend(made.lanes.iter().chain(&made.phases));
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok(made)
    })?;
    let highest = made.lanes.iter().chain(&made.phases).copied().chain([made.frame, made.lane_list]).chain(made.phase_list).max().unwrap_or(0);
    s.note_id(page, highest);
    let lane = made.lanes.first().copied().ok_or_else(|| failed(ID, "the structure has no lane"))?;
    Ok(dropped_json(s, page, lane, spec.name))
}

/// A drop of BPMN's Pool at the paper-inch point (`x`, `y`) of page `page`, the master being `width` by `height` drawing units, an inch of the master's measure being `inch` drawing units
/// (`shape.drop`, ours: puts a pool on the swimlane structure): **a structure is made**, a frame with the pool's name in a strip on its left and one lane, centred on the
/// point, whatever the page holds. → `{id, master: null, name, page, width, height}` with the frame's `ID`.
pub(super) fn drop_pool(s: &mut Session, page: u32, (x, y): (f64, f64), (width, height): (f64, f64), inch: f64) -> Result<Value> {
    const ID: &str = "shape.drop";
    // The master's size is in drawing units, as every master's is (a drop gives the shape that size): on a page drawn at 2 to 1 the pool is half the paper inches.
    let k = s.document().map_or(1.0, |doc| units_per_inch(doc, page));
    let above = s.id_floor(page);
    let follow = s.apply_theme_to_new_shapes();
    let made = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let made = swimlane::create_pool(
            doc,
            page,
            PoolCreate {
                left: x * k - width / 2.0,
                top: y * k + height / 2.0,
                width,
                height,
                inch,
                name: "Pool",
                lane_label: POOL_LANE_LABEL,
                above,
            },
        )
        .map_err(|e| e.into_engine(ID))?;
        let mut all = vec![made.frame, made.lane_list];
        all.extend(&made.lanes);
        settle_new(doc, page, &all, follow).map_err(|e| e.into_engine(ID))?;
        Ok(made)
    })?;
    let highest = made.lanes.iter().copied().chain([made.frame, made.lane_list]).max().unwrap_or(0);
    s.note_id(page, highest);
    Ok(json!({ "id": made.frame, "master": Value::Null, "name": "Pool", "page": page, "width": width / k, "height": height / k }))
}

/// A drop of BPMN's Lane at the paper-inch point (`x`, `y`): **put into the pool under the point**, as puts a Swimlane into a structure: before the lane it is dropped on when the
/// point is in its first half and after it when it is in its second, a new lane as thick as that one. **Anywhere else it is no part of a structure** (`None`: the caller drops the master, a
/// shape of the lane's outline), and so it is over a cross-functional flowchart that is no pool.
pub(super) fn drop_lane(s: &mut Session, page: u32, x: f64, y: f64) -> Result<Option<Value>> {
    const ID: &str = "shape.drop";
    let found = {
        let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
        swimlane::describe(doc, page).map_err(|e| e.into_engine(ID))?
    };
    let Some(here) = found.iter().find(|st| st.pool && within(&st.rect, x, y)) else { return Ok(None) };
    let above = s.id_floor(page);
    let under = here.lanes.iter().find(|l| within(&l.rect, x, y));
    let (target, place) = match under {
        Some(lane) => {
            let [x0, y0, x1, y1] = lane.rect.unwrap_or([0.0; 4]);
            (Some(lane.id), if second_half(here, (x, y), [x0, y0, x1, y1]) { Place::After } else { Place::Before })
        }
        None => (Some(here.lane_list), Place::After),
    };
    let follow = s.apply_theme_to_new_shapes();
    let done = s.edit("Drop lane", |doc| {
        let done = swimlane::insert_lane(doc, page, target, place, POOL_LANE_LABEL, above).map_err(|e| e.into_engine(ID))?;
        settle_new(doc, page, &[done.id], follow).map_err(|e| e.into_engine(ID))?;
        Ok(done.id)
    })?;
    s.note_id(page, done);
    Ok(Some(dropped_json(s, page, done, "Lane")))
}

/// The answer of a drop that inserted or made the part `id`: its box's size as the drop of a master tells it.
fn dropped_json(s: &Session, page: u32, id: u32, name: &str) -> Value {
    let size = s
        .document()
        .and_then(|doc| swimlane::describe(doc, page).ok())
        .and_then(|found| found.iter().flat_map(|st| st.lanes.iter().chain(st.phases.iter())).find(|p| p.id == id).and_then(|p| p.rect))
        .map_or((0.0, 0.0), |[x0, y0, x1, y1]| (x1 - x0, y1 - y0));
    json!({ "id": id, "master": Value::Null, "name": name, "page": page, "width": size.0, "height": size.1 })
}
