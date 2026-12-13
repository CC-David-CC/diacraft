//! The Organization Chart: the commands behind the Org Chart tab and the template's behaviour. The rules are named in
//! `draw/relayout/org.rs` and `draw/relayout/org_picture.rs`, and in `docs/editing-commands.md` ("The Organization Chart").
//!
//! A *position* is a shape dropped from the Organization Chart Shapes (`stencil.list`, `orgchart`); the hierarchy is the glue between positions (a connector from a manager to a report).
//! Every length is in **paper inches**. A page is named by `page`; left out, it is the first page that holds the shape named, else the first page that holds a position.

use serde_json::{Value, json};

use super::params::{optional_number, optional_whole};
use super::{CommandSpec, always, has_document, required_text, required_u32};
use crate::Session;
use crate::draw::relayout::org::{self, ARRANGEMENTS, ChartLayout, ChartRequest, LAYOUTS, Laid};
use crate::draw::relayout::{org_family, org_group, org_picture, org_style};
use crate::draw::{self, pictures, units_per_inch};
use crate::error::{EngineError, Result, bad, failed};
use crate::file::{FileFormat, OpenFile};
use crate::stencil::hooks::Look;
use crate::stencil::orgchart::families::{FAMILIES, SlotKind};
use crate::undo_label;

/// The most shapes the window's question about the drawing reads before it says it did not look at them all.
const SUMMARY_SHAPES: usize = 500_000;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "orgchart.import",
            "Import Employee Data",
            ["Org Chart", "Organization Data"],
            None,
            "path: employee file, CSV, TSV or XLSX; format: csv, tsv or xlsx (optional for matching extensions); choice: zero-based worksheet or named range, default 0; headers: use first row as headings, default true; fingerprint: optional file fingerprint from the selection step to reject changed input; mapping: column indices identifier, reports_to, name, optional title and properties (array); disconnected: reject (default), yes to place rooted branches, no or cancel to leave the drawing alone; page: optional foreground page. An occupied page is kept and new pages are added. Returns positions, links, page ids and zero-based data row to shape mappings. At most 512 employees, 32 selected properties and 64 executive pages.",
            has_document,
            crate::org_import::import
        ),
        cmd!(
            query "orgchart.info",
            "Organization Chart",
            ["Org Chart"],
            None,
            "page: whole number, optional, the id of the page (default: the first page that holds a position); ids: array of whole numbers, optional, shapes to say more of (the selection); quick: true or false, optional, stop looking for positions at the first page that holds one (the answer's pages and document_positions are then that page's, and complete is false). \
             The answer is {page, positions, links, in_loops, roots, layout, spacing, pages, document_positions, complete, style, family, chosen, selected}: how many positions the page has, how many connectors link two of them, how many \
             positions are in a reporting loop, the first positions nothing reports to, the page's layout (one of the six of orgchart.layout, or null), the spaces in paper inches, how many positions each page holds, \
             how many the drawing holds (and whether every shape was looked at), the style family the page's positions wear (style: an id of orgchart.styles, default when none, or mixed), \
             the chart's family (family: an id of orgchart.change_family, the family a position dropped on the page takes: the page's choice, else the family its positions of the ten families share, else outline), \
             whether the page holds a choice (chosen: true once orgchart.change_family ran on it), and for each shape named whether it is a position or a member of one (position_id: the position), its kind, its manager, how many reports it has, how its reports are arranged, what its picture is and its style",
            has_document,
            info
        ),
        cmd!(
            "orgchart.layout",
            "Org Chart Layout",
            ["Org Chart", "Layout"],
            None,
            "layout: text, one of top_to_bottom, bottom_to_top, left_to_right, right_to_left (each manager's reports side by side under it) or hanging_right, hanging_left (each manager's reports in a column to one side): \
             the layout of the whole chart, which also clears each manager's own arrangement; spacing: number, optional, more than 0, paper inches, the space between positions both ways (default: the page's); \
             page: whole number, optional, the id of the page. The positions move (their sizes are kept), the connectors are glued at the points that face each other and routed again, and the choice is written into the \
             page's PlaceStyle, in one undo step. A chart of more than 20000 positions is refused in words, and so is one whose every position is on a locked layer",
            has_org_chart,
            layout
        ),
        cmd!(
            "orgchart.relayout",
            "Re-Layout Org Chart",
            ["Org Chart", "Layout"],
            None,
            "spacing: number, optional, more than 0, paper inches (default: the page's); page: whole number, optional, the id of the page. Lays the chart out again keeping the layout options already applied: the page's \
             layout and each manager's own arrangement. A call whose every position is on a locked layer and that changes nothing fails",
            has_org_chart,
            relayout
        ),
        cmd!(
            query "orgchart.styles",
            "Org Chart Styles",
            ["Org Chart", "Shapes"],
            None,
            "none",
            always,
            styles
        ),
        cmd!(
            "orgchart.change_style",
            "Change Style",
            ["Org Chart", "Shapes"],
            None,
            "style: text, an id of orgchart.styles, or default to take the family off and give the positions back what they had. Every position of the page and every connector that links two of them is styled, in one undo step \
             (none when nothing changes). Text, Shape Data, picture, links and places are kept, and a family with no photo slot holds a picture and does not show it. A tall family makes a card as wide as it is high or wider into one \
             four wide to five high (its height times 1.25, its width the old height) with the pin kept, and the next family gives the size back unless it was resized. Refused whole, with nothing changed, for a position or connector on a \
             locked layer, with LockFormat or holding a GUARD formula in a cell the style writes (LockWidth, LockHeight and LockAspect stop a tall family), and for a chart of more than 5000 positions. The answer is {page, style, positions, \
             connectors, made_tall, pictures_not_shown}, and orgchart.styles lists the families, each {id, name, board, row, column, inks, tall, photo}; \
             page: whole number, optional, the id of the page (default: the first page that holds a position)",
            has_org_chart,
            change_style
        ),
        cmd!(
            "orgchart.change_family",
            "Change Family",
            ["Org Chart", "Shapes"],
            None,
            "family: text, one of outline, shaded, round, tab, stack, raised, spacious, side-bar, underline, split or compact (an org chart stencil's id is taken too). The page keeps the family as its choice \
             (its user row DiaCraftOrgFamily, saved with the drawing), so a position dropped on it later takes that family, and a page with no position takes the choice alone. Every position of the page moves to the \
             master of the same kind in that family's stencil, keeping its Shape Data, text, picture and reporting lines, and takes the new master's size round its pin, so its centre stays, in one undo step, \
             Apply Style (none when nothing changes). The kind is the position's marker: a family with no master of that kind takes its Staff card, and the next change gives the kind back. A style of \
             orgchart.styles the page wears is put on again over the new family. A picture moves to the new frame: on a Vacancy, whose frame has no size, it is kept and not drawn (pictures_held), and a Compact card, which has no frame, keeps none (pictures_dropped). \
             The answer is {page, family, positions, changed, stood_in, style, pictures_held, pictures_dropped, layout, steps, layout_refused}: steps names the undo steps made, in order, and layout_refused \
             says why the chart refused the layout, the family change done (null when it did not); \
             layout: true or false, optional, default true (Change Style's Apply Automatic Layouts to Shape Styles): true lays the chart out again after the change, as a second undo step, Layout, \
             when a position changed and the layout moves one, and false leaves every position where it is; \
             page: whole number, optional, the id of the page (default: the first page that holds a position)",
            has_document,
            change_family
        ),
        cmd!(
            "orgchart.arrange",
            "Arrange Subordinates",
            ["Org Chart", "Layout"],
            None,
            "id: whole number, the shape that is the manager (a position, or any member of one); arrangement: text, one of horizontal (its reports side by side under it), vertical_right, vertical_left (its reports in a column to the right or the left of its middle line, or for a chart that flows across the page below or above it) or inherit (the page's layout again); page: whole number, optional, the id of the page. The choice is written into the position's ShapePlaceStyle \
             and the chart is laid out again, in one undo step",
            has_document,
            arrange
        ),
        cmd!(
            "orgchart.link",
            "Link Position to Manager",
            ["Org Chart", "Layout"],
            None,
            "id: whole number, the shape that is to report (a position, or any member of one); manager: whole number, the position it reports to (or any member of it); page: whole number, optional, the id of the page. A connector is made from the manager to the position, the \
             connector that linked it to another manager is taken away, and the chart is laid out again, in one undo step (shape.drop of a position onto another does this). A manager that reports to the position, directly or \
             through others, is refused in words: it would close a loop",
            has_document,
            link
        ),
        cmd!(
            "orgchart.picture_set",
            "Insert Picture on Position",
            ["Org Chart", "Picture"],
            None,
            "id: whole number, the shape (a position, or any member of a position that is a group); path: text, the picture file (PNG, JPEG, BMP, EMF or WMF is drawn, GIF and TIFF are kept and drawn as a placeholder, and the budgets are those of insert.picture); page: whole number, optional, \
             the id of the page. The picture goes in a square at the left of a position that is one shape, its proportions kept, and the text moves to the right of it. On a position that is a group it goes in the group's picture frame member, its proportions kept, and the text stays where it is: a frame of no size keeps it undrawn (the answer's note says so), and a group with no frame is refused. A picture the position has is replaced (Change Picture) and shown. The answer's id is the position's, and its held is true when the picture is kept undrawn on a frame of no size",
            has_document,
            picture_set
        ),
        cmd!(
            "orgchart.picture_delete",
            "Delete Picture from Position",
            ["Org Chart", "Picture"],
            None,
            "id: whole number, the shape (a position, or any member of a position that is a group); page: whole number, optional, the id of the page. Takes the picture away and gives the text the whole position again",
            has_document,
            picture_delete
        ),
        cmd!(
            "orgchart.picture_hide",
            "Hide Picture on Position",
            ["Org Chart", "Picture"],
            None,
            "id: whole number, the shape (a position, or any member of a position that is a group); hidden: true or false, optional (default true), hides the picture and keeps it, or shows it again; page: whole number, optional, the id of the page",
            has_document,
            picture_hide
        ),
    ]
}

/// Whether some page of the drawing has a position: what the commands of the tab work on.
fn has_org_chart(s: &Session) -> std::result::Result<(), String> {
    let doc = s.document().ok_or_else(|| "no document open".to_owned())?;
    let (_, total, _) = org::summary(doc, SUMMARY_SHAPES, true);
    if total > 0 { Ok(()) } else { Err("the drawing has no org chart: drop a position from the Organization Chart Shapes".to_owned()) }
}

/// The page a call works on: the one named; else, for a call that names a shape, the page that holds it; else the first page with a position.
fn target_page(s: &Session, p: &Value, shape: Option<u32>, cmd: &str) -> Result<u32> {
    let doc = s.document().ok_or_else(|| failed(cmd, "no document open"))?;
    if let Some(id) = optional_whole(p, "page", cmd)? {
        return if doc.page(id).is_some() { Ok(id) } else { Err(bad(cmd, format!("there is no page {id}"))) };
    }
    if let Some(id) = shape {
        return draw::page_holding(doc, None, &[id]).ok_or_else(|| bad(cmd, format!("no page holds shape {id}")));
    }
    let (pages, _, _) = org::summary(doc, SUMMARY_SHAPES, true);
    pages.first().map(|(id, _)| *id).or_else(|| doc.first_foreground_page().map(|p| p.id)).ok_or_else(|| bad(cmd, "the document has no pages"))
}

/// A space in paper inches, more than 0 and within what the page may hold: in drawing units.
fn spacing_units(p: &Value, cmd: &str, k: f64) -> Result<Option<(f64, f64)>> {
    match optional_number(p, "spacing", cmd)? {
        None => Ok(None),
        Some(v) if v > 0.0 && v * k <= draw::MAX_COORD => Ok(Some((v * k, v * k))),
        Some(_) => Err(bad(cmd, format!("`spacing` must be a number of inches more than 0 and within {} drawing units", draw::MAX_COORD))),
    }
}

fn into(cmd: &str) -> impl Fn(draw::Problem) -> EngineError + '_ {
    move |p| p.into_engine(cmd)
}

/// The `ID` of the position the shape `id` is or belongs to: a member's `ID`, at any depth, names its position; a shape that is no position, and none of
/// whose groups is, is refused in words.
fn position_id(doc: &diacraft_doc::Document, page: u32, id: u32, cmd: &str) -> Result<u32> {
    org_group::position_of(doc, page, id).map(|p| p.id).map_err(into(cmd))
}

/// What laying out said, as JSON (the numbers of the layout's own account).
fn laid_json(doc: &diacraft_doc::Document, page: u32, laid: &Laid) -> Value {
    let k = units_per_inch(doc, page);
    let now = draw::relayout::current(doc, page).ok();
    json!({
        "page": page,
        "positions": laid.positions,
        "layout": now.and_then(|n| ChartLayout::of_style(n.style)).map(ChartLayout::name),
        "spacing": now.map(|n| json!({ "x": n.avenue.0 / k, "y": n.avenue.1 / k })),
        "moved": laid.done.moved,
        "joins": laid.done.joins,
        "routed": laid.done.routed,
        "not_reglued": laid.done.not_reglued,
        "locked": laid.done.locked,
        "followers": laid.done.followers,
        "enlarged": laid.done.enlarged,
    })
}

/// A shape's account for `orgchart.info`: of the position the shape is or belongs to (a member's `ID` names its position, `position_id`).
fn shape_json(doc: &diacraft_doc::Document, page: u32, chart: &org::Chart, id: u32) -> Value {
    let Some(position) = org_group::position_of(doc, page, id).ok().and_then(|found| chart.position(found.id)) else {
        return json!({ "id": id, "position": false });
    };
    let (manager, reports) = chart.manager_and_reports(position.id);
    let picture = org_picture::state(doc, &position.at);
    json!({
        "id": id,
        "position": true,
        "position_id": position.id,
        "style": org_style::style_of(doc, &position.at).unwrap_or_else(|| org_style::DEFAULT.to_owned()),
        "kind": position.kind,
        "manager": manager,
        "reports": reports,
        "arrangement": org::arrangement_of(doc, &position.at).name(),
        "picture": { "has": picture.has, "hidden": picture.hidden },
    })
}

/// → see the command's parameters. Reads only.
fn info(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.info";
    let ids: Vec<u32> = match p.get("ids") {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(list)) => list
            .iter()
            .take(1_024)
            .map(|v| v.as_u64().and_then(|n| u32::try_from(n).ok()).ok_or_else(|| bad(ID, "`ids` must hold whole numbers")))
            .collect::<Result<Vec<u32>>>()?,
        Some(_) => return Err(bad(ID, "`ids` must be an array of whole numbers")),
    };
    let page = target_page(s, p, ids.first().copied(), ID)?;
    let doc = s.document().ok_or_else(|| failed(ID, "no document open"))?;
    let quick = matches!(p.get("quick"), Some(Value::Bool(true)));
    let (pages, total, complete) = org::summary(doc, SUMMARY_SHAPES, quick);
    let chart = org::chart(doc, page).map_err(into(ID))?;
    let now = draw::relayout::current(doc, page).map_err(into(ID))?;
    let k = units_per_inch(doc, page);
    let roots = chart.roots(64);
    // The family a drop on the page takes.
    let (family, chosen) = org_family::family_of_chart(doc, page, &chart.positions);
    Ok(json!({
        "page": page,
        "positions": chart.positions.len(),
        "links": chart.links.len(),
        "in_loops": chart.in_loops(),
        "roots": roots,
        "layout": if now.place_style == 0 { None } else { ChartLayout::of_style(now.style).map(ChartLayout::name) },
        "layouts": LAYOUTS.iter().map(|l| l.name()).collect::<Vec<_>>(),
        "arrangements": ARRANGEMENTS.iter().map(|a| a.name()).collect::<Vec<_>>(),
        "spacing": { "x": now.avenue.0 / k, "y": now.avenue.1 / k },
        "pages": pages.iter().map(|(id, n)| json!({ "page": id, "positions": n })).collect::<Vec<_>>(),
        "document_positions": total,
        "complete": complete,
        "style": org_style::page_style(doc, &chart.positions),
        "family": family.word(),
        "chosen": chosen,
        "selected": ids.iter().map(|id| shape_json(doc, page, &chart, *id)).collect::<Vec<_>>(),
    }))
}

/// Runs a layout of the chart as one edit → the layout's account.
fn lay_out(
    s: &mut Session,
    label: &str,
    cmd: &str,
    page: u32,
    make: impl FnOnce(&mut diacraft_doc::Document, f64) -> Result<ChartRequest>,
) -> Result<Value> {
    s.edit_if(label, |doc| {
        let before = doc.clone();
        let k = units_per_inch(doc, page);
        let req = make(doc, k)?;
        let laid = org::lay_out(doc, page, &req).map_err(into(cmd))?;
        // Every position is on a locked layer and no setting of the layout changed: the layout fails.
        if laid.done.nodes == 0 && !laid.done.locked.is_empty() && !super::relayout::settings_changed(&before, doc, page) {
            return Err(super::relayout::layer_refusal(cmd, &laid.done.locked, "laid out"));
        }
        Ok((laid_json(doc, page, &laid), laid.changed))
    })
}

fn layout(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.layout";
    let word = required_text(p, "layout", ID)?;
    let chosen = ChartLayout::parse(word)
        .ok_or_else(|| bad(ID, format!("`layout` must be one of {}", LAYOUTS.iter().map(|l| l.name()).collect::<Vec<_>>().join(", "))))?;
    let page = target_page(s, p, None, ID)?;
    lay_out(s, "Org Chart Layout", ID, page, |_, k| Ok(ChartRequest { layout: Some(chosen), spacing: spacing_units(p, ID, k)? }))
}

fn relayout(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.relayout";
    let page = target_page(s, p, None, ID)?;
    lay_out(s, "Re-Layout Org Chart", ID, page, |_, k| Ok(ChartRequest { layout: None, spacing: spacing_units(p, ID, k)? }))
}

/// → the twelve style families. The list does not depend on the document.
fn styles(_: &mut Session, _: &Value) -> Result<Value> {
    let list: Vec<Value> = FAMILIES
        .iter()
        .map(|f| {
            json!({
                "id": f.id,
                "name": f.name,
                "board": "families",
                "row": f.row,
                "column": f.column,
                "inks": f.inks.iter().map(|ink| ink.hex()).collect::<Vec<_>>(),
                "tall": f.tall,
                "photo": f.slot.map(|slot| SlotKind::word(slot.kind)),
            })
        })
        .collect();
    Ok(json!({ "styles": list }))
}

fn change_style(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.change_style";
    let word = required_text(p, "style", ID)?;
    let chosen = if word == org_style::DEFAULT {
        None
    } else {
        let ids: Vec<&str> = FAMILIES.iter().map(|f| f.id).collect();
        Some(
            crate::stencil::orgchart::families::family(word)
                .ok_or_else(|| bad(ID, format!("`style` must be default or one of {}", ids.join(", "))))?,
        )
    };
    let page = target_page(s, p, None, ID)?;
    let into_odg = s.source().and_then(OpenFile::format) == Some(FileFormat::Odg);
    s.edit_if(undo_label::CHANGE_ORG_CHART_STYLE, |doc| {
        let done = org_style::change(doc, page, chosen, into_odg).map_err(into(ID))?;
        let out = json!({
            "page": page,
            "style": word,
            "positions": done.positions,
            "connectors": done.connectors,
            "made_tall": done.made_tall,
            "pictures_not_shown": done.pictures_not_shown,
        });
        Ok((out, done.changed))
    })
}

/// The names of a change of family's two undo steps (census): the reference's.
const APPLY_STYLE: &str = "Apply Style";
const LAYOUT: &str = "Layout";

/// A parameter that is true or false, if given.
fn optional_bool(p: &Value, key: &str, cmd: &str) -> Result<Option<bool>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Bool(b)) => Ok(Some(*b)),
        Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
    }
}

/// Census: the family change, one undo step, "Apply Style", every position keeping its centre; with `layout` (Change Style's Apply Automatic
/// Layouts to Shape Styles, true by default) the chart is then laid out again as a second step, "Layout". The layout runs only when a position changed, and makes a step only when it
/// moves one. A layout the chart refuses leaves the family change done, and the answer says why.
fn change_family(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.change_family";
    let word = required_text(p, "family", ID)?;
    let look = Look::parse(word).ok_or_else(|| {
        // The gallery offers ten, but the command still takes Compact (ours), so the refusal lists every family it accepts.
        let ids: Vec<&str> = Look::ALL.iter().map(|l| l.word()).collect();
        bad(ID, format!("`family` must be one of {}", ids.join(", ")))
    })?;
    let layout = optional_bool(p, "layout", ID)?.unwrap_or(true);
    let page = target_page(s, p, None, ID)?;
    let into_odg = s.source().and_then(OpenFile::format) == Some(FileFormat::Odg);
    let mut steps: Vec<&str> = Vec::with_capacity(2);
    // A step was made when the session's revision moved: `edit_if` keeps no edit that left the drawing as it was.
    let revision = s.revision();
    // The members a new master makes take `ID`s above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    let (mut out, changed, highest) = s.edit_if(APPLY_STYLE, |doc| {
        let done = org_family::change_family(doc, page, look, into_odg, above).map_err(into(ID))?;
        let out = json!({
            "page": page,
            "family": look.word(),
            "positions": done.positions,
            "changed": done.changed,
            "stood_in": done.stood_in,
            "style": done.style,
            "pictures_held": done.pictures_held,
            "pictures_dropped": done.pictures_dropped,
        });
        Ok(((out, done.changed, done.highest_id), done.changed > 0 || done.chose))
    })?;
    if highest > 0 {
        s.note_id(page, highest);
    }
    if s.revision() != revision {
        steps.push(APPLY_STYLE);
    }
    let mut refused: Option<String> = None;
    if layout && changed > 0 && !steps.is_empty() {
        let revision = s.revision();
        match s.edit_if(LAYOUT, |doc| Ok(((), org_family::lay_out_again(doc, page).map_err(into(ID))?))) {
            Ok(()) if s.revision() != revision => steps.push(LAYOUT),
            Ok(()) => {}
            Err(e) => refused = Some(e.to_string()),
        }
    }
    if let Some(map) = out.as_object_mut() {
        map.insert("layout".into(), json!(layout));
        map.insert("steps".into(), json!(steps));
        map.insert("layout_refused".into(), json!(refused));
    }
    Ok(out)
}

fn arrange(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.arrange";
    let id = required_u32(p, "id", ID)?;
    let word = required_text(p, "arrangement", ID)?;
    let how = org::Arrangement::parse(word)
        .ok_or_else(|| bad(ID, format!("`arrangement` must be one of {}", ARRANGEMENTS.iter().map(|a| a.name()).collect::<Vec<_>>().join(", "))))?;
    let page = target_page(s, p, Some(id), ID)?;
    s.edit_if("Arrange Subordinates", |doc| {
        let id = position_id(doc, page, id, ID)?;
        org::arrange(doc, page, id, how).map_err(into(ID))?;
        let laid = org::lay_out(doc, page, &ChartRequest::default()).map_err(into(ID))?;
        let mut out = laid_json(doc, page, &laid);
        if let Some(map) = out.as_object_mut() {
            map.insert("id".into(), json!(id));
            map.insert("arrangement".into(), json!(how.name()));
        }
        Ok((out, laid.changed))
    })
}

fn link(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.link";
    let (id, manager) = (required_u32(p, "id", ID)?, required_u32(p, "manager", ID)?);
    let page = target_page(s, p, Some(id), ID)?;
    let above = s.id_floor(page);
    let out = s.edit_if("Link Position to Manager", |doc| {
        let (id, manager) = (position_id(doc, page, id, ID)?, position_id(doc, page, manager, ID)?);
        let linked = org::link(doc, page, id, manager, above).map_err(into(ID))?;
        let laid = org::lay_out(doc, page, &ChartRequest::default()).map_err(into(ID))?;
        let mut out = laid_json(doc, page, &laid);
        if let Some(map) = out.as_object_mut() {
            map.insert("id".into(), json!(id));
            map.insert("manager".into(), json!(manager));
            map.insert("connector".into(), json!(linked.connector));
            map.insert("replaced".into(), json!(linked.replaced));
        }
        Ok((out, linked.changed || laid.changed))
    })?;
    if let Some(connector) = out.get("connector").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok()) {
        s.note_id(page, connector);
    }
    Ok(out)
}

/// The refusal for a file that was not read.
fn file_problem(cmd: &str, error: crate::file::FileError) -> EngineError {
    match error {
        crate::file::FileError::NotFound | crate::file::FileError::NotAFile => bad(cmd, error.to_string()),
        other => failed(cmd, other.to_string()),
    }
}

fn picture_set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.picture_set";
    let id = required_u32(p, "id", ID)?;
    let path = required_text(p, "path", ID)?;
    if path.is_empty() {
        return Err(bad(ID, "`path` must name the picture file"));
    }
    let page = target_page(s, p, Some(id), ID)?;
    // The size is looked at before a byte is read: a file past the most a picture may be is refused by its length.
    let path = std::path::Path::new(path);
    let len = crate::file::file_len(path).map_err(|e| file_problem(ID, e))?;
    if len > pictures::MAX_PICTURE_BYTES {
        return Err(bad(
            ID,
            format!(
                "the picture's file is {} MiB, and a picture may be at most {} MiB",
                len.div_ceil(1024 * 1024),
                pictures::MAX_PICTURE_BYTES / (1024 * 1024)
            ),
        ));
    }
    let bytes = crate::file::read_file(path, pictures::MAX_PICTURE_BYTES).map_err(|e| file_problem(ID, e))?;
    let info = pictures::inspect(&bytes).map_err(into(ID))?;
    let shared: std::sync::Arc<[u8]> = std::sync::Arc::from(bytes);
    let size = shared.len();
    s.edit_if(undo_label::INSERT_PICTURE, |doc| {
        let id = position_id(doc, page, id, ID)?;
        let done = org_picture::set_picture(doc, page, id, &info, shared).map_err(into(ID))?;
        let mut out = json!({
            "page": page,
            "id": id,
            "format": info.format.word(),
            "drawn": info.format.drawn(),
            "shared": done.shared,
            "replaced": done.replaced,
            "bytes": size,
            "held": done.held,
        });
        let mut notes = Vec::new();
        if !info.format.drawn() {
            notes.push(format!(
                "a {} is kept in the drawing as it is and shown as a placeholder: DiaCraft does not decode that format yet",
                info.format.word().to_ascii_uppercase()
            ));
        }
        if done.held {
            // The Vacancy's frame is 0 by 0.
            notes.push(format!("the picture frame of position {id} has no size: the picture is kept and nothing of it is drawn"));
        }
        if let (false, Some(map)) = (notes.is_empty(), out.as_object_mut()) {
            map.insert("note".to_owned(), json!(notes.join("; ")));
        }
        Ok((out, true))
    })
}

fn picture_delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.picture_delete";
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, Some(id), ID)?;
    s.edit_if(undo_label::DELETE_PICTURE, |doc| {
        let id = position_id(doc, page, id, ID)?;
        let had = org_picture::delete_picture(doc, page, id).map_err(into(ID))?;
        Ok((json!({ "page": page, "id": id, "deleted": had }), had))
    })
}

fn picture_hide(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "orgchart.picture_hide";
    let id = required_u32(p, "id", ID)?;
    let hidden = match p.get("hidden") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(b)) => *b,
        Some(_) => return Err(bad(ID, "`hidden` must be true or false")),
    };
    let page = target_page(s, p, Some(id), ID)?;
    s.edit_if(if hidden { undo_label::HIDE_PICTURE } else { undo_label::SHOW_PICTURE }, |doc| {
        let id = position_id(doc, page, id, ID)?;
        let changed = org_picture::hide_picture(doc, page, id, hidden).map_err(into(ID))?;
        Ok((json!({ "page": page, "id": id, "hidden": hidden }), changed))
    })
}
