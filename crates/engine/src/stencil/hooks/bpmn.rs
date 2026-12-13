//! What a BPMN menu row does that sets more than one row (M11). The masters are `stencil::bpmn`'s.

use diacraft_doc::{CellAddr, Document, RowKey};

use crate::draw::Problem;
use crate::draw::actions::{Handler, Literal, Local, apply};
use crate::draw::sheet::Write;
use crate::sheetview::Target;

/// Gateway Type's Exclusive Data, Exclusive Data (with Marker) and Exclusive Event: each sets the gateway's type, its exclusive type and whether its X shows, in one step.
pub(in crate::stencil) const EXCLUSIVE_DATA: Handler = Handler { key: "exclusive_data", word: "exclusive_data", run: exclusive_data };
pub(in crate::stencil) const EXCLUSIVE_DATA_MARKER: Handler =
    Handler { key: "exclusive_data_marker", word: "exclusive_data_marker", run: exclusive_data_marker };
pub(in crate::stencil) const EXCLUSIVE_EVENT: Handler = Handler { key: "exclusive_event", word: "exclusive_event", run: exclusive_event };

/// Activity Type's Task and Collapsed Sub-Process: each says in `BpmnActivityType` what the activity is, and in `BpmnIsCollapsed` what a drop of that kind says, in one step. The
/// figure and the menu follow the first row.
pub(in crate::stencil) const ACTIVITY_TASK: Handler = Handler { key: "activity_task", word: "activity_task", run: activity_task };
pub(in crate::stencil) const ACTIVITY_SUB_PROCESS: Handler =
    Handler { key: "activity_sub_process", word: "activity_sub_process", run: activity_sub_process };

fn activity_task(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    activity(doc, page, id, "Task", false)
}

fn activity_sub_process(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    activity(doc, page, id, "Sub-Process", true)
}

fn activity(doc: &mut Document, page: u32, id: u32, kind: &'static str, collapsed: bool) -> Result<(), Problem> {
    let values = [(Local::Prop("BpmnActivityType"), Literal::Text(kind)), (Local::Prop("BpmnIsCollapsed"), Literal::Bool(collapsed))];
    apply::set(doc, page, id, &values)
}

fn exclusive_data(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    exclusive(doc, page, id, "Data", false)
}

fn exclusive_data_marker(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    exclusive(doc, page, id, "Data", true)
}

fn exclusive_event(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    exclusive(doc, page, id, "Event", false)
}

/// Writes an exclusive gateway's three rows on the shape `id` of `page`, as the ShapeSheet window would.
fn exclusive(doc: &mut Document, page: u32, id: u32, kind: &str, marker: bool) -> Result<(), Problem> {
    let write = |row: &str, text: String| Write {
        target: Target::Shape { id, page: Some(page), master: None },
        addr: CellAddr::in_row("Property", None, RowKey::name(row), "Value"),
        text,
        force: false,
    };
    let writes = [
        write("BpmnGatewayType", "\"Exclusive\"".to_owned()),
        write("BpmnExclusiveType", format!("\"{kind}\"")),
        write("BpmnMarkerVisible", u8::from(marker).to_string()),
    ];
    crate::draw::sheet::apply(doc, &writes, true).map(|_| ())
}
