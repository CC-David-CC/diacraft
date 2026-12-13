//! Generated from the clean per-master spec sizes, points, Shape Data, menus and their effects, `User` rows, layers, text by
//! the generator; the drawings are hand-written in `bpmn.rs`. Change a value here only with its spec.

use crate::draw::actions::{Behaviour, Literal, Local};
use crate::stencil::family_flowchart::Extra;
use crate::stencil::meta::{ActionRow, Catalog, Points, Size, Sizes, UserRow, UserValue};
pub(in crate::stencil) use crate::stencil::pool_data::DATA_POOL;
use crate::stencil::{FieldDef, FieldKind, Point, fh, fw, pc};

/// The menu of an activity (Task, Sub-Process, Call Activity) follows its `BpmnActivityType`. Its rows that a Task has and a Sub-Process has not are left off while it is a collapsed
/// sub-process, and the other way round while it is not.
const COLLAPSED: &str = "STRSAME(Prop.BpmnActivityType,\"Sub-Process\")";
const NOT_COLLAPSED: &str = "NOT(STRSAME(Prop.BpmnActivityType,\"Sub-Process\"))";
/// The Activity Type item that says Task is ticked while the row says so.
const IS_TASK: &str = "STRSAME(Prop.BpmnActivityType,\"Task\")";

/// Task (bpmn.task): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_TASK: (f64, f64) = (1.0, 0.75);
pub(in crate::stencil) static DATA_TASK: [FieldDef; 17] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnActivityType", label: "ActivityType", kind: FieldKind::FixedList("Task;Sub-Process"), value: "Task", prompt: "" },
    FieldDef {
        row: "BpmnLoopType",
        label: "LoopType",
        kind: FieldKind::FixedList("None;Standard;Parallel MultiInstance;Sequential MultiInstance"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTaskType",
        label: "TaskType",
        kind: FieldKind::FixedList("None;Service;Receive;Send;User;Script;Abstract;Manual;Instantiating Receive;Business Rule"),
        value: "None",
        prompt: "",
    },
    FieldDef { row: "BpmnScript", label: "Script", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnInstantiate", label: "Instantiate", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnSubProcessType",
        label: "SubProcessType",
        kind: FieldKind::FixedList("Embedded;Reusable;Reference"),
        value: "Embedded",
        prompt: "",
    },
    FieldDef { row: "BpmnIsCollapsed", label: "IsCollapsed", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnIsATransaction", label: "IsATransaction", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnIsForCompensation", label: "IsForCompensation", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Sub-Process",
        prompt: "",
    },
    FieldDef { row: "BpmnAdHoc", label: "AdHoc", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnAdHocOrdering", label: "AdHocOrdering", kind: FieldKind::FixedList("Sequential;Parallel"), value: "Parallel", prompt: "" },
    FieldDef { row: "BpmnBoundaryType", label: "BoundaryType", kind: FieldKind::FixedList("Default;Call"), value: "Default", prompt: "" },
];
static ACTIONS_TASK: [ActionRow; 28] = [
    ActionRow::new("ResizeWithText", "Resize with Text").hidden(),
    ActionRow::new("SetDefaultSize", "Set to Default Size").hidden().does(Behaviour::RestoreDefaultSize),
    ActionRow::new("Loop", "Loop"),
    ActionRow::new("NoLoop", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("None") }),
    ActionRow::new("StandardLoop", "Standard").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Standard") }),
    ActionRow::new("ParallelLoop", "Parallel Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Parallel MultiInstance") }),
    ActionRow::new("TriggerResult", "Task Type").hidden_when(COLLAPSED),
    ActionRow::new("NoTaskType", "None")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("None") }),
    ActionRow::new("Service", "Service")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Service") }),
    ActionRow::new("Receive", "Receive")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Receive") }),
    ActionRow::new("Send", "Send").hidden_when(COLLAPSED).does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Send") }),
    ActionRow::new("User", "User").hidden_when(COLLAPSED).does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("User") }),
    ActionRow::new("Script", "Script")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Script") }),
    ActionRow::new("AdHoc", "Ad-Hoc").hidden_when(NOT_COLLAPSED).does(Behaviour::Toggle { cell: Local::Prop("BpmnAdHoc") }),
    ActionRow::new("Compensation", "Compensation").does(Behaviour::Toggle { cell: Local::Prop("BpmnIsForCompensation") }),
    ActionRow::new("Transaction", "Transaction").hidden_when(NOT_COLLAPSED).does(Behaviour::Toggle { cell: Local::Prop("BpmnIsATransaction") }),
    ActionRow::new("Collapsed", "Collapsed").hidden(),
    ActionRow::new("ActivityType", "Activity Type"),
    ActionRow::new("Task", "Task").does(Behaviour::Run(crate::stencil::hooks::bpmn::ACTIVITY_TASK)),
    ActionRow::new("CollapsedSubProcess", "Collapsed Sub-Process").does(Behaviour::Run(crate::stencil::hooks::bpmn::ACTIVITY_SUB_PROCESS)),
    ActionRow::new("InstantiatingReceive", "Instantiating Receive")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Instantiating Receive") }),
    ActionRow::new("Manual", "Manual")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Manual") }),
    ActionRow::new("BusinessRule", "Business Rule")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Business Rule") }),
    ActionRow::new("SequentialLoop", "Sequential Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Sequential MultiInstance") }),
    ActionRow::new("Boundary", "Boundary").hidden_when(NOT_COLLAPSED),
    ActionRow::new("BoundaryDefault", "Default")
        .hidden_when(NOT_COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Default") }),
    ActionRow::new("BoundaryEvent", "Event")
        .hidden_when(NOT_COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Event") }),
    ActionRow::new("BoundaryCall", "Call").does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Call") }),
];
static USER_TASK: [UserRow; 12] = [
    UserRow { name: "BpmnNumIconsVisible", value: UserValue::Formula("0") },
    UserRow { name: "BpmnIsExtendedSubProcess", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvStructureType", value: UserValue::Formula("0") },
    UserRow { name: "msvSDContainerResize", value: UserValue::Formula("0") },
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Task") },
    UserRow { name: "BpmnIconHeight", value: UserValue::Formula("4.064 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BpmnIconPinY", value: UserValue::Formula("3.175 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BpmnBoundaryType", value: UserValue::Formula("0") },
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Height },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_TASK: [Point; 12] = [
    pc(fw(0.0), fh(0.25), -1.0, 0.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.0), fh(0.75), -1.0, 0.0),
    pc(fw(0.25), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.75), fh(1.0), 0.0, 1.0),
    pc(fw(1.0), fh(0.75), 1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(1.0), fh(0.25), 1.0, 0.0),
    pc(fw(0.75), fh(0.0), 0.0, -1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.25), fh(0.0), 0.0, -1.0),
];
static CATALOG_TASK: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.75 }) },
    data: &DATA_TASK,
    actions: &ACTIONS_TASK,
    user: &USER_TASK,
    layers: &["Flowchart"],
    points: Points::Observed(12),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Gateway (bpmn.gateway): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_GATEWAY: (f64, f64) = (1.0, 0.75);
pub(in crate::stencil) static DATA_GATEWAY: [FieldDef; 8] = [
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Gateway",
        prompt: "",
    },
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnGatewayType",
        label: "GatewayType",
        kind: FieldKind::FixedList("Exclusive;Exclusive Event (Instantiate);Inclusive;Parallel;Parallel Event (Instantiate);Complex"),
        value: "Exclusive",
        prompt: "",
    },
    FieldDef { row: "BpmnExclusiveType", label: "ExclusiveType", kind: FieldKind::FixedList("Data;Event"), value: "Data", prompt: "" },
    FieldDef { row: "BpmnMarkerVisible", label: "MarkerVisible", kind: FieldKind::Boolean, value: "0", prompt: "" },
];
static ACTIONS_GATEWAY: [ActionRow; 11] = [
    ActionRow::new("ResizeWithText", "Resize with Text").hidden(),
    ActionRow::new("SetDefaultSize", "Set to Default Size").hidden().does(Behaviour::RestoreDefaultSize),
    ActionRow::new("Type", "Gateway Type"),
    ActionRow::new("ExclusiveData", "Exclusive Data").does(Behaviour::Run(crate::stencil::hooks::bpmn::EXCLUSIVE_DATA)),
    ActionRow::new("ExclusiveDataWithMarker", "Exclusive Data (with Marker)")
        .does(Behaviour::Run(crate::stencil::hooks::bpmn::EXCLUSIVE_DATA_MARKER)),
    ActionRow::new("ExclusiveEvent", "Exclusive Event").does(Behaviour::Run(crate::stencil::hooks::bpmn::EXCLUSIVE_EVENT)),
    ActionRow::new("Inclusive", "Inclusive").does(Behaviour::Choose { cell: Local::Prop("BpmnGatewayType"), value: Literal::Text("Inclusive") }),
    ActionRow::new("Parallel", "Parallel").does(Behaviour::Choose { cell: Local::Prop("BpmnGatewayType"), value: Literal::Text("Parallel") }),
    ActionRow::new("Complex", "Complex").does(Behaviour::Choose { cell: Local::Prop("BpmnGatewayType"), value: Literal::Text("Complex") }),
    ActionRow::new("ExclusiveInstantiate", "Exclusive Event (Instantiate)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnGatewayType"), value: Literal::Text("Exclusive Event (Instantiate)") }),
    ActionRow::new("ParallelInstantiate", "Parallel Event (Instantiate)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnGatewayType"), value: Literal::Text("Parallel Event (Instantiate)") }),
];
static USER_GATEWAY: [UserRow; 4] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Gateway") },
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Height },
];
pub(in crate::stencil) static POINTS_GATEWAY: [Point; 4] =
    [pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.0), fh(0.5), -1.0, 0.0)];
static CATALOG_GATEWAY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.75 }) },
    data: &DATA_GATEWAY,
    actions: &ACTIONS_GATEWAY,
    user: &USER_GATEWAY,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Start Event (bpmn.start-event): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_START_EVENT: (f64, f64) = (0.3125, 0.3125);
pub(in crate::stencil) static DATA_START_EVENT: [FieldDef; 14] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnEventType",
        label: "EventType",
        kind: FieldKind::FixedList("Start;Start (Non-Interrupting);Intermediate;Intermediate (Non-Interrupting);Intermediate (Throwing);End"),
        value: "Start",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Conditional;Signal;Multiple;Error;Compensation;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Start",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Conditional;Signal;Multiple;Error;Compensation;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Intermediate",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Error;Cancel;Compensation;Conditional;Link;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_End_Throwing",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Compensation;Link;Signal;Multiple;Escalation"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_End",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Error;Cancel;Compensation;Signal;Terminate;Multiple;Escalation"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnEventDetailType",
        label: "EventDetailType",
        kind: FieldKind::FixedList(
            "None;Message;Timer;Error;Cancel;Compensation;Conditional;Link;Signal;Terminate;Multiple;Escalation;Parallel Multiple",
        ),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Event",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Start_NonInterrupting",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("Message;Timer;Conditional;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Intermediate_NonInterrupting",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("Message;Timer;Conditional;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
];
static ACTIONS_START_EVENT: [ActionRow; 21] = [
    ActionRow::new("EventType", "Event Type"),
    ActionRow::new("Start", "Start").does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Start") }),
    ActionRow::new("Intermediate", "Intermediate")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate") }),
    ActionRow::new("IntermediateThrowing", "Intermediate (Throwing)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate (Throwing)") }),
    ActionRow::new("End", "End").does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("End") }),
    ActionRow::new("TriggerResult", "Trigger/Result"),
    ActionRow::new("NoTriggerResult", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("None") }),
    ActionRow::new("Message", "Message").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Message") }),
    ActionRow::new("Timer", "Timer").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Timer") }),
    ActionRow::new("Error", "Error").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Error") }),
    ActionRow::new("Cancel", "Cancel").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Cancel") }),
    ActionRow::new("Compensation", "Compensation")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Compensation") }),
    ActionRow::new("Conditional", "Conditional")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Conditional") }),
    ActionRow::new("Link", "Link").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Link") }),
    ActionRow::new("Signal", "Signal").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Signal") }),
    ActionRow::new("Terminate", "Terminate")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Terminate") }),
    ActionRow::new("Multiple", "Multiple").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Multiple") }),
    ActionRow::new("StartNonInterrupting", "Start (Non-Interrupting)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Start (Non-Interrupting)") }),
    ActionRow::new("IntermediateNonInterrupting", "Intermediate (Non-Interrupting)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate (Non-Interrupting)") }),
    ActionRow::new("Escalation", "Escalation")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Escalation") }),
    ActionRow::new("ParallelMultiple", "Parallel Multiple")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Parallel Multiple") }),
];
static USER_START_EVENT: [UserRow; 2] =
    [UserRow { name: "BPMNFillPattern", value: UserValue::Formula("1") }, UserRow { name: "msvShapeCategories", value: UserValue::Text("Event") }];
pub(in crate::stencil) static POINTS_START_EVENT: [Point; 5] = [
    pc(fw(0.5), fh(0.5), 0.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
];
static CATALOG_START_EVENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 0.3125, height: 0.3125 }) },
    data: &DATA_START_EVENT,
    actions: &ACTIONS_START_EVENT,
    user: &USER_START_EVENT,
    layers: &["Flowchart"],
    points: Points::Observed(5),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// End Event (bpmn.end-event): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_END_EVENT: (f64, f64) = (0.3125, 0.3125);
pub(in crate::stencil) static DATA_END_EVENT: [FieldDef; 14] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnEventType",
        label: "EventType",
        kind: FieldKind::FixedList("Start;Start (Non-Interrupting);Intermediate;Intermediate (Non-Interrupting);Intermediate (Throwing);End"),
        value: "End",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Error;Cancel;Compensation;Signal;Terminate;Multiple;Escalation"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Start",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Conditional;Signal;Multiple;Error;Compensation;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Intermediate",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Error;Cancel;Compensation;Conditional;Link;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_End_Throwing",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Compensation;Link;Signal;Multiple;Escalation"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_End",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Error;Cancel;Compensation;Signal;Terminate;Multiple;Escalation"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnEventDetailType",
        label: "EventDetailType",
        kind: FieldKind::FixedList(
            "None;Message;Timer;Error;Cancel;Compensation;Conditional;Link;Signal;Terminate;Multiple;Escalation;Parallel Multiple",
        ),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Event",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Start_NonInterrupting",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("Message;Timer;Conditional;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Intermediate_NonInterrupting",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("Message;Timer;Conditional;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
];
static ACTIONS_END_EVENT: [ActionRow; 21] = [
    ActionRow::new("EventType", "Event Type"),
    ActionRow::new("Start", "Start").does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Start") }),
    ActionRow::new("Intermediate", "Intermediate")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate") }),
    ActionRow::new("IntermediateThrowing", "Intermediate (Throwing)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate (Throwing)") }),
    ActionRow::new("End", "End").does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("End") }),
    ActionRow::new("TriggerResult", "Trigger/Result"),
    ActionRow::new("NoTriggerResult", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("None") }),
    ActionRow::new("Message", "Message").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Message") }),
    ActionRow::new("Timer", "Timer").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Timer") }),
    ActionRow::new("Error", "Error").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Error") }),
    ActionRow::new("Cancel", "Cancel").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Cancel") }),
    ActionRow::new("Compensation", "Compensation")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Compensation") }),
    ActionRow::new("Conditional", "Conditional")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Conditional") }),
    ActionRow::new("Link", "Link").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Link") }),
    ActionRow::new("Signal", "Signal").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Signal") }),
    ActionRow::new("Terminate", "Terminate").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Terminate") }),
    ActionRow::new("Multiple", "Multiple").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Multiple") }),
    ActionRow::new("StartNonInterrupting", "Start (Non-Interrupting)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Start (Non-Interrupting)") }),
    ActionRow::new("IntermediateNonInterrupting", "Intermediate (Non-Interrupting)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate (Non-Interrupting)") }),
    ActionRow::new("Escalation", "Escalation")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Escalation") }),
    ActionRow::new("ParallelMultiple", "Parallel Multiple")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Parallel Multiple") }),
];
static USER_END_EVENT: [UserRow; 2] =
    [UserRow { name: "BPMNFillPattern", value: UserValue::Formula("1") }, UserRow { name: "msvShapeCategories", value: UserValue::Text("Event") }];
pub(in crate::stencil) static POINTS_END_EVENT: [Point; 5] = [
    pc(fw(0.5), fh(0.5), 0.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
];
static CATALOG_END_EVENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 0.3125, height: 0.3125 }) },
    data: &DATA_END_EVENT,
    actions: &ACTIONS_END_EVENT,
    user: &USER_END_EVENT,
    layers: &["Flowchart"],
    points: Points::Observed(5),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Intermediate Event (bpmn.intermediate-event): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_INTERMEDIATE_EVENT: (f64, f64) = (0.3125, 0.3125);
pub(in crate::stencil) static DATA_INTERMEDIATE_EVENT: [FieldDef; 14] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnEventType",
        label: "EventType",
        kind: FieldKind::FixedList("Start;Start (Non-Interrupting);Intermediate;Intermediate (Non-Interrupting);Intermediate (Throwing);End"),
        value: "Intermediate",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Error;Cancel;Compensation;Conditional;Link;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Start",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Conditional;Signal;Multiple;Error;Compensation;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Intermediate",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Timer;Error;Cancel;Compensation;Conditional;Link;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_End_Throwing",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Compensation;Link;Signal;Multiple;Escalation"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_End",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("None;Message;Error;Cancel;Compensation;Signal;Terminate;Multiple;Escalation"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnEventDetailType",
        label: "EventDetailType",
        kind: FieldKind::FixedList(
            "None;Message;Timer;Error;Cancel;Compensation;Conditional;Link;Signal;Terminate;Multiple;Escalation;Parallel Multiple",
        ),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Event",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Start_NonInterrupting",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("Message;Timer;Conditional;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTriggerOrResult_Intermediate_NonInterrupting",
        label: "TriggerOrResult",
        kind: FieldKind::FixedList("Message;Timer;Conditional;Signal;Multiple;Escalation;Parallel Multiple"),
        value: "None",
        prompt: "",
    },
];
static ACTIONS_INTERMEDIATE_EVENT: [ActionRow; 21] = [
    ActionRow::new("EventType", "Event Type"),
    ActionRow::new("Start", "Start").does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Start") }),
    ActionRow::new("Intermediate", "Intermediate")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate") }),
    ActionRow::new("IntermediateThrowing", "Intermediate (Throwing)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate (Throwing)") }),
    ActionRow::new("End", "End").does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("End") }),
    ActionRow::new("TriggerResult", "Trigger/Result"),
    ActionRow::new("NoTriggerResult", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("None") }),
    ActionRow::new("Message", "Message").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Message") }),
    ActionRow::new("Timer", "Timer").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Timer") }),
    ActionRow::new("Error", "Error").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Error") }),
    ActionRow::new("Cancel", "Cancel").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Cancel") }),
    ActionRow::new("Compensation", "Compensation")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Compensation") }),
    ActionRow::new("Conditional", "Conditional")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Conditional") }),
    ActionRow::new("Link", "Link").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Link") }),
    ActionRow::new("Signal", "Signal").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Signal") }),
    ActionRow::new("Terminate", "Terminate")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Terminate") }),
    ActionRow::new("Multiple", "Multiple").does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Multiple") }),
    ActionRow::new("StartNonInterrupting", "Start (Non-Interrupting)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Start (Non-Interrupting)") }),
    ActionRow::new("IntermediateNonInterrupting", "Intermediate (Non-Interrupting)")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnEventType"), value: Literal::Text("Intermediate (Non-Interrupting)") }),
    ActionRow::new("Escalation", "Escalation")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Escalation") }),
    ActionRow::new("ParallelMultiple", "Parallel Multiple")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTriggerOrResult"), value: Literal::Text("Parallel Multiple") }),
];
static USER_INTERMEDIATE_EVENT: [UserRow; 2] =
    [UserRow { name: "BPMNFillPattern", value: UserValue::Formula("1") }, UserRow { name: "msvShapeCategories", value: UserValue::Text("Event") }];
pub(in crate::stencil) static POINTS_INTERMEDIATE_EVENT: [Point; 5] = [
    pc(fw(0.5), fh(0.5), 0.0, 0.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
];
static CATALOG_INTERMEDIATE_EVENT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 0.3125, height: 0.3125 }) },
    data: &DATA_INTERMEDIATE_EVENT,
    actions: &ACTIONS_INTERMEDIATE_EVENT,
    user: &USER_INTERMEDIATE_EVENT,
    layers: &["Flowchart"],
    points: Points::Observed(5),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Sub-Process (bpmn.sub-process): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_SUB_PROCESS: (f64, f64) = (1.0, 0.75);
pub(in crate::stencil) static DATA_SUB_PROCESS: [FieldDef; 17] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnActivityType", label: "ActivityType", kind: FieldKind::FixedList("Task;Sub-Process"), value: "Sub-Process", prompt: "" },
    FieldDef {
        row: "BpmnLoopType",
        label: "LoopType",
        kind: FieldKind::FixedList("None;Standard;Parallel MultiInstance;Sequential MultiInstance"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTaskType",
        label: "TaskType",
        kind: FieldKind::FixedList("None;Service;Receive;Send;User;Script;Abstract;Manual;Instantiating Receive;Business Rule"),
        value: "None",
        prompt: "",
    },
    FieldDef { row: "BpmnScript", label: "Script", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnInstantiate", label: "Instantiate", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnSubProcessType",
        label: "SubProcessType",
        kind: FieldKind::FixedList("Embedded;Reusable;Reference"),
        value: "Embedded",
        prompt: "",
    },
    FieldDef { row: "BpmnIsCollapsed", label: "IsCollapsed", kind: FieldKind::Boolean, value: "1", prompt: "" },
    FieldDef { row: "BpmnIsATransaction", label: "IsATransaction", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnIsForCompensation", label: "IsForCompensation", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Sub-Process",
        prompt: "",
    },
    FieldDef { row: "BpmnAdHoc", label: "AdHoc", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnAdHocOrdering", label: "AdHocOrdering", kind: FieldKind::FixedList("Sequential;Parallel"), value: "Parallel", prompt: "" },
    FieldDef {
        row: "BpmnBoundaryType",
        label: "BoundaryType",
        kind: FieldKind::FixedList("Default;Call;Event;Transaction"),
        value: "Default",
        prompt: "",
    },
];
static ACTIONS_SUB_PROCESS: [ActionRow; 28] = [
    ActionRow::new("ResizeWithText", "Resize with Text").hidden(),
    ActionRow::new("SetDefaultSize", "Set to Default Size").hidden().does(Behaviour::RestoreDefaultSize),
    ActionRow::new("Loop", "Loop"),
    ActionRow::new("NoLoop", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("None") }),
    ActionRow::new("StandardLoop", "Standard").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Standard") }),
    ActionRow::new("ParallelLoop", "Parallel Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Parallel MultiInstance") }),
    ActionRow::new("TriggerResult", "Task Type").hidden_when(COLLAPSED),
    ActionRow::new("NoTaskType", "None")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("None") }),
    ActionRow::new("Service", "Service")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Service") }),
    ActionRow::new("Receive", "Receive")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Receive") }),
    ActionRow::new("Send", "Send").hidden_when(COLLAPSED).does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Send") }),
    ActionRow::new("User", "User").hidden_when(COLLAPSED).does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("User") }),
    ActionRow::new("Script", "Script")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Script") }),
    ActionRow::new("AdHoc", "Ad-Hoc").hidden_when(NOT_COLLAPSED).does(Behaviour::Toggle { cell: Local::Prop("BpmnAdHoc") }),
    ActionRow::new("Compensation", "Compensation").does(Behaviour::Toggle { cell: Local::Prop("BpmnIsForCompensation") }),
    ActionRow::new("Transaction", "Transaction").hidden_when(NOT_COLLAPSED).does(Behaviour::Toggle { cell: Local::Prop("BpmnIsATransaction") }),
    ActionRow::new("Collapsed", "Collapsed").checked().hidden(),
    ActionRow::new("ActivityType", "Activity Type"),
    ActionRow::new("Task", "Task").does(Behaviour::Run(crate::stencil::hooks::bpmn::ACTIVITY_TASK)),
    ActionRow::new("CollapsedSubProcess", "Collapsed Sub-Process").does(Behaviour::Run(crate::stencil::hooks::bpmn::ACTIVITY_SUB_PROCESS)),
    ActionRow::new("InstantiatingReceive", "Instantiating Receive")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Instantiating Receive") }),
    ActionRow::new("Manual", "Manual")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Manual") }),
    ActionRow::new("BusinessRule", "Business Rule")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Business Rule") }),
    ActionRow::new("SequentialLoop", "Sequential Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Sequential MultiInstance") }),
    ActionRow::new("Boundary", "Boundary").hidden_when(NOT_COLLAPSED),
    ActionRow::new("BoundaryDefault", "Default")
        .hidden_when(NOT_COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Default") }),
    ActionRow::new("BoundaryEvent", "Event")
        .hidden_when(NOT_COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Event") }),
    ActionRow::new("BoundaryCall", "Call").does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Call") }),
];
static USER_SUB_PROCESS: [UserRow; 12] = [
    UserRow { name: "BpmnNumIconsVisible", value: UserValue::Formula("1") },
    UserRow { name: "BpmnIsExtendedSubProcess", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvStructureType", value: UserValue::Formula("0") },
    UserRow { name: "msvSDContainerResize", value: UserValue::Formula("0") },
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Collapsed Sub-Process") },
    UserRow { name: "BpmnIconHeight", value: UserValue::Formula("4.064 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BpmnIconPinY", value: UserValue::Formula("3.175 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BpmnBoundaryType", value: UserValue::Formula("0") },
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Height },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_SUB_PROCESS: [Point; 12] = [
    pc(fw(0.0), fh(0.25), -1.0, 0.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.0), fh(0.75), -1.0, 0.0),
    pc(fw(0.25), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.75), fh(1.0), 0.0, 1.0),
    pc(fw(1.0), fh(0.75), 1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(1.0), fh(0.25), 1.0, 0.0),
    pc(fw(0.75), fh(0.0), 0.0, -1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.25), fh(0.0), 0.0, -1.0),
];
static CATALOG_SUB_PROCESS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.75 }) },
    data: &DATA_SUB_PROCESS,
    actions: &ACTIONS_SUB_PROCESS,
    user: &USER_SUB_PROCESS,
    layers: &["Flowchart"],
    points: Points::Observed(12),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Expanded Sub-Process (bpmn.expanded-sub-process): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_EXPANDED_SUB_PROCESS: (f64, f64) = (6.0, 4.0);
pub(in crate::stencil) static DATA_EXPANDED_SUB_PROCESS: [FieldDef; 18] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnActivityType", label: "ActivityType", kind: FieldKind::FixedList("Task;Sub-Process"), value: "Sub-Process", prompt: "" },
    FieldDef {
        row: "BpmnStatus",
        label: "Status",
        kind: FieldKind::FixedList("None;Ready;Active;Cancelled;Aborting;Aborted;Completing;Completed"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnLoopType",
        label: "LoopType",
        kind: FieldKind::FixedList("None;Standard;Parallel MultiInstance;Sequential MultiInstance"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTaskType",
        label: "TaskType",
        kind: FieldKind::FixedList("None;Service;Receive;Send;User;Script;Abstract;Manual;Reference"),
        value: "None",
        prompt: "",
    },
    FieldDef { row: "BpmnScript", label: "Script", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnInstantiate", label: "Instantiate", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnSubProcessType",
        label: "SubProcessType",
        kind: FieldKind::FixedList("Embedded;Reusable;Reference"),
        value: "Embedded",
        prompt: "",
    },
    FieldDef { row: "BpmnIsCollapsed", label: "IsCollapsed", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnIsATransaction", label: "IsATransaction", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnIsForCompensation", label: "IsForCompensation", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Sub-Process",
        prompt: "",
    },
    FieldDef { row: "BpmnAdHoc", label: "AdHoc", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnAdHocOrdering", label: "AdHocOrdering", kind: FieldKind::FixedList("Sequential;Parallel"), value: "Parallel", prompt: "" },
    FieldDef {
        row: "BpmnBoundaryType",
        label: "BoundaryType",
        kind: FieldKind::FixedList("Default;Call;Event;Transaction"),
        value: "Default",
        prompt: "",
    },
];
static ACTIONS_EXPANDED_SUB_PROCESS: [ActionRow; 26] = [
    ActionRow::new("Loop", "Loop"),
    ActionRow::new("NoLoop", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("None") }),
    ActionRow::new("StandardLoop", "Standard").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Standard") }),
    ActionRow::new("ParallelLoop", "Parallel Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Parallel MultiInstance") }),
    ActionRow::new("TriggerResult", "Task Type").hidden(),
    ActionRow::new("NoTaskType", "None").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("None") }),
    ActionRow::new("Service", "Service").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Service") }),
    ActionRow::new("Receive", "Receive").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Receive") }),
    ActionRow::new("Send", "Send").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Send") }),
    ActionRow::new("User", "User").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("User") }),
    ActionRow::new("Script", "Script").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Script") }),
    ActionRow::new("AdHoc", "Ad-Hoc").does(Behaviour::Toggle { cell: Local::Prop("BpmnAdHoc") }),
    ActionRow::new("Compensation", "Compensation").does(Behaviour::Toggle { cell: Local::Prop("BpmnIsForCompensation") }),
    ActionRow::new("Transaction", "Transaction").does(Behaviour::Toggle { cell: Local::Prop("BpmnIsATransaction") }),
    ActionRow::new("Collapsed", "Collapsed").hidden(),
    ActionRow::new("ActivityType", "Activity Type").hidden(),
    ActionRow::new("Task", "Task").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnActivityType"), value: Literal::Text("Task") }),
    ActionRow::new("CollapsedSubProcess", "Collapsed Sub-Process")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnActivityType"), value: Literal::Text("Sub-Process") }),
    ActionRow::new("InstantiatingReceive", "Instantiating Receive")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Instantiating Receive") }),
    ActionRow::new("Manual", "Manual").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Manual") }),
    ActionRow::new("BusinessRule", "Business Rule")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Business Rule") }),
    ActionRow::new("Boundary", "Boundary"),
    ActionRow::new("BoundaryDefault", "Default").does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Default") }),
    ActionRow::new("BoundaryEvent", "Event").does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Event") }),
    ActionRow::new("BoundaryCall", "Call").does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Call") }),
    ActionRow::new("SequentialLoop", "Sequential Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Sequential MultiInstance") }),
];
static USER_EXPANDED_SUB_PROCESS: [UserRow; 12] = [
    UserRow { name: "BpmnNumIconsVisible", value: UserValue::Formula("0") },
    UserRow { name: "BpmnIsExtendedSubProcess", value: UserValue::Formula("TRUE") },
    UserRow { name: "msvSDContainerResize", value: UserValue::Formula("1") },
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Expanded Sub-Process") },
    UserRow { name: "BpmnIconHeight", value: UserValue::Formula("4.064 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BpmnIconPinY", value: UserValue::Formula("3.175 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "msvSDContainerMargin", value: UserValue::Formula("6.35 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "msvSDContainerLocked", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDContainerNoHighlight", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDContainerNoRibbon", value: UserValue::Formula("FALSE") },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
    UserRow { name: "msvInLiveRender", value: UserValue::Formula("FALSE") },
];
pub(in crate::stencil) static POINTS_EXPANDED_SUB_PROCESS: [Point; 12] = [
    pc(fw(0.0), fh(0.25), -1.0, 0.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.0), fh(0.75), -1.0, 0.0),
    pc(fw(0.25), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.75), fh(1.0), 0.0, 1.0),
    pc(fw(1.0), fh(0.75), 1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(1.0), fh(0.25), 1.0, 0.0),
    pc(fw(0.75), fh(0.0), 0.0, -1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.25), fh(0.0), 0.0, -1.0),
];
static CATALOG_EXPANDED_SUB_PROCESS: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 6.0, height: 4.0 }) },
    data: &DATA_EXPANDED_SUB_PROCESS,
    actions: &ACTIONS_EXPANDED_SUB_PROCESS,
    user: &USER_EXPANDED_SUB_PROCESS,
    layers: &["Flowchart"],
    points: Points::Observed(12),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Data Object (bpmn.data-object): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_DATA_OBJECT: (f64, f64) = (0.5, 0.65);
pub(in crate::stencil) static DATA_DATA_OBJECT: [FieldDef; 10] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnArtifactType",
        label: "ArtifactType",
        kind: FieldKind::FixedList("Data Object;Group;Annotation"),
        value: "Data Object",
        prompt: "",
    },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnState", label: "State", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnText", label: "Text", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategoryRef", label: "CategoryRef", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Artifact",
        prompt: "",
    },
    FieldDef { row: "BpmnCollection", label: "Collection", kind: FieldKind::Boolean, value: "0", prompt: "" },
];
static ACTIONS_DATA_OBJECT: [ActionRow; 1] =
    [ActionRow::new("Checkbox", "Collection").does(Behaviour::Toggle { cell: Local::Prop("BpmnCollection") })];
static USER_DATA_OBJECT: [UserRow; 1] = [UserRow { name: "msvShapeCategories", value: UserValue::Text("Data Object") }];
pub(in crate::stencil) static POINTS_DATA_OBJECT: [Point; 4] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(0.0), 0.0, -1.0), pc(fw(0.5), fh(1.0), 0.0, 1.0), pc(fw(1.0), fh(0.5), 1.0, 0.0)];
static CATALOG_DATA_OBJECT: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 0.5, height: 0.65 }) },
    data: &DATA_DATA_OBJECT,
    actions: &ACTIONS_DATA_OBJECT,
    user: &USER_DATA_OBJECT,
    layers: &["Flowchart"],
    points: Points::Observed(4),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Data Store (bpmn.data-store): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_DATA_STORE: (f64, f64) = (1.0, 0.75);
pub(in crate::stencil) static DATA_DATA_STORE: [FieldDef; 5] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Artifact",
        prompt: "",
    },
];
static ACTIONS_DATA_STORE: [ActionRow; 2] = [
    ActionRow::new("ResizeWithText", "Resize with Text").hidden(),
    ActionRow::new("SetDefaultSize", "Set to Default Size").hidden().does(Behaviour::RestoreDefaultSize),
];
static USER_DATA_STORE: [UserRow; 5] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Data Store") },
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Height },
    UserRow { name: "HasText", value: UserValue::Formula("FALSE") },
];
pub(in crate::stencil) static POINTS_DATA_STORE: [Point; 2] = [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0)];
static CATALOG_DATA_STORE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.75 }) },
    data: &DATA_DATA_STORE,
    actions: &ACTIONS_DATA_STORE,
    user: &USER_DATA_STORE,
    layers: &["Flowchart"],
    points: Points::Observed(2),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Message (bpmn.message): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_MESSAGE: (f64, f64) = (0.75, 0.5);
pub(in crate::stencil) static DATA_MESSAGE: [FieldDef; 6] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("\\\"Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object\\\""),
        value: "Artifact",
        prompt: "",
    },
    FieldDef { row: "BpmnInitiating", label: "Initiating", kind: FieldKind::Boolean, value: "1", prompt: "" },
];
static ACTIONS_MESSAGE: [ActionRow; 1] = [ActionRow::new("Initiating", "Initiating").does(Behaviour::Toggle { cell: Local::Prop("BpmnInitiating") })];
static USER_MESSAGE: [UserRow; 2] =
    [UserRow { name: "msvShapeCategories", value: UserValue::Text("Message") }, UserRow { name: "HasText", value: UserValue::Formula("FALSE") }];
pub(in crate::stencil) static POINTS_MESSAGE: [Point; 3] =
    [pc(fw(0.0), fh(0.5), -1.0, 0.0), pc(fw(0.5), fh(0.5), 0.0, 0.0), pc(fw(1.0), fh(0.5), 1.0, 0.0)];
static CATALOG_MESSAGE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 0.75, height: 0.5 }) },
    data: &DATA_MESSAGE,
    actions: &ACTIONS_MESSAGE,
    user: &USER_MESSAGE,
    layers: &["Flowchart"],
    points: Points::Observed(3),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Group (bpmn.group): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_GROUP: (f64, f64) = (6.0, 4.0);
pub(in crate::stencil) static DATA_GROUP: [FieldDef; 9] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnArtifactType",
        label: "ArtifactType",
        kind: FieldKind::FixedList("Data Object;Group;Annotation"),
        value: "Group",
        prompt: "",
    },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnState", label: "State", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnText", label: "Text", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategoryRef", label: "CategoryRef", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Artifact",
        prompt: "",
    },
];
static USER_GROUP: [UserRow; 6] = [
    UserRow { name: "msvSDContainerResize", value: UserValue::Formula("1") },
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Group") },
    UserRow { name: "msvSDContainerMargin", value: UserValue::Formula("3.175 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "msvSDContainerLocked", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDContainerNoHighlight", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDContainerNoRibbon", value: UserValue::Formula("FALSE") },
];
pub(in crate::stencil) static POINTS_GROUP: [Point; 0] = [];
static CATALOG_GROUP: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 6.0, height: 4.0 }) },
    data: &DATA_GROUP,
    user: &USER_GROUP,
    layers: &["Container"],
    points: Points::Observed(0),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Text Annotation (bpmn.text-annotation): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_TEXT_ANNOTATION: (f64, f64) = (1.0, 0.3125);
pub(in crate::stencil) static DATA_TEXT_ANNOTATION: [FieldDef; 16] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnArtifactType",
        label: "ArtifactType",
        kind: FieldKind::FixedList("DataObject;Group;Annotation"),
        value: "Annotation",
        prompt: "",
    },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "Text", prompt: "" },
    FieldDef { row: "BpmnState", label: "State", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnProperties", label: "Properties", kind: FieldKind::FixedList("Shown;Hidden"), value: "Hidden", prompt: "" },
    FieldDef { row: "BpmnProperties_Name", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnProperties_Type", label: "Type", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnProperties_Value", label: "Value", kind: FieldKind::FixedList("Shown;Hidden"), value: "Shown", prompt: "" },
    FieldDef { row: "BpmnProperties_Value_ExpressionBody", label: "ExpressionBody", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnProperties_Value_ExpressionLanguage", label: "ExpressionLanguage", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnProperties_Correlation", label: "Correlation", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnText", label: "Text", kind: FieldKind::String, value: "Text", prompt: "" },
    FieldDef { row: "BpmnCategoryRef", label: "CategoryRef", kind: FieldKind::String, value: "Text", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Artifact",
        prompt: "",
    },
];
static ACTIONS_TEXT_ANNOTATION: [ActionRow; 32] = [
    ActionRow::new("CalloutStyleRoot", "Callout Style").hidden(),
    ActionRow::new("CStyle1", "Text callout").hidden(),
    ActionRow::new("CStyle2", "Box callout").hidden(),
    ActionRow::new("CStyle3", "Bubble callout").hidden(),
    ActionRow::new("CStyle4", "Oval callout").hidden(),
    ActionRow::new("CStyle5", "Line callout").hidden(),
    ActionRow::new("CStyle6", "Line pair").hidden(),
    ActionRow::new("CStyle7", "Full bracket").hidden(),
    ActionRow::new("CStyle8", "Bracket").checked().hidden(),
    ActionRow::new("CStyle9", "Bracket pair").hidden(),
    ActionRow::new("CStyle10", "Reverse bracket").hidden(),
    ActionRow::new("CStyle11", "Brace").hidden(),
    ActionRow::new("CStyle12", "Brace pair").hidden(),
    ActionRow::new("CStyle13", "Reverse brace").hidden(),
    ActionRow::new("CStyle14", "Parenthesis").hidden(),
    ActionRow::new("CStyle15", "Parenthesis pair").hidden(),
    ActionRow::new("CStyle16", "Reverse parenthesis").hidden(),
    ActionRow::new("CStyle17", "Word balloon").hidden(),
    ActionRow::new("CStyle18", "Cloud callout").hidden(),
    ActionRow::new("CStyle19", "Bend callout").hidden(),
    ActionRow::new("CStyle20", "Triangle callout").hidden(),
    ActionRow::new("OrientationRoot", "Orientation"),
    ActionRow::new("OrientTop", "Top"),
    ActionRow::new("OrientBottom", "Bottom"),
    ActionRow::new("OrientLeft", "Left"),
    ActionRow::new("OrientRight", "Right"),
    ActionRow::new("OrientAuto", "Automatic").checked(),
    ActionRow::new("LeaderRoot", "Callout Line").hidden(),
    ActionRow::new("LeaderHidden", "Hidden").hidden(),
    ActionRow::new("LeaderCenter", "Line from Center").hidden(),
    ActionRow::new("LeaderMidpoints", "Line from Edge Midpoints").checked().hidden(),
    ActionRow::new("ResizeWithText", "Resize with Text").checked(),
];
static USER_TEXT_ANNOTATION: [UserRow; 15] = [
    UserRow { name: "msvStructureType", value: UserValue::Text("Callout") },
    UserRow { name: "msvSDTargetIntersection", value: UserValue::Formula("0") },
    UserRow { name: "msvSDCalloutNoHighlight", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDCalloutStyle", value: UserValue::Formula("8") },
    UserRow { name: "msvSDCalloutStyleCount", value: UserValue::Formula("20") },
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Text Annotation") },
    UserRow { name: "Orientation", value: UserValue::Formula("0") },
    UserRow { name: "HideLeader", value: UserValue::Formula("FALSE") },
    UserRow { name: "AttachToSide", value: UserValue::Formula("TRUE") },
    UserRow { name: "ResizeWithText", value: UserValue::Formula("TRUE") },
    UserRow { name: "Side", value: UserValue::Formula("3") },
    UserRow { name: "LeaderBegin", value: UserValue::Text("Unused") },
    UserRow { name: "IsEndInterior", value: UserValue::Formula("FALSE") },
    UserRow { name: "Extension", value: UserValue::Formula("1.5875 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "Inset", value: UserValue::Formula("1.5875 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
];
pub(in crate::stencil) static POINTS_TEXT_ANNOTATION: [Point; 0] = [];
static CATALOG_TEXT_ANNOTATION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.3125 }) },
    data: &DATA_TEXT_ANNOTATION,
    actions: &ACTIONS_TEXT_ANNOTATION,
    user: &USER_TEXT_ANNOTATION,
    layers: &["Callout"],
    points: Points::Observed(0),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Pool (bpmn.pool): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_POOL: (f64, f64) = (7.2677, 1.25);
static ACTIONS_POOL: [ActionRow; 1] = [ActionRow::new("Row_1", "Multi-Instance").does(Behaviour::Toggle { cell: Local::Prop("BpmnMultiInstance") })];
static USER_POOL: [UserRow; 23] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Swimlane;Lane;DoNotContain") },
    UserRow { name: "msvStructureType", value: UserValue::Text("Container") },
    UserRow { name: "msvSDContainerMargin", value: UserValue::Formula("0.25 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "msvSDContainerResize", value: UserValue::Formula("0") },
    UserRow { name: "msvSDContainerNoHighlight", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDContainerNoRibbon", value: UserValue::Formula("TRUE") },
    UserRow { name: "msvSDContainerStyle", value: UserValue::Formula("1") },
    UserRow { name: "visDirection", value: UserValue::Formula("1") },
    UserRow { name: "HeadingSide", value: UserValue::Formula("1") },
    UserRow { name: "msvSDContainerStyleCount", value: UserValue::Formula("6") },
    UserRow { name: "msvSDContainerRequiredCategories", value: UserValue::Formula("0") },
    UserRow { name: "msvSDContainerExcludedCategories", value: UserValue::Text("CFF Container;CFF List;Swimlane;Phase;NonCFF") },
    UserRow { name: "RTL", value: UserValue::Formula("0") },
    UserRow { name: "visMasterStencil", value: UserValue::Text("bpmn_u.vssx") },
    UserRow { name: "visRotateLabel", value: UserValue::Formula("0") },
    UserRow { name: "visHeadingText", value: UserValue::Text("Function") },
    UserRow { name: "visCFFStyle", value: UserValue::Formula("7") },
    UserRow { name: "msvSDContainerLocked", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvLayoutIncludeSubshapes", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDMembersOnHiddenLayer", value: UserValue::Formula("TRUE") },
    UserRow { name: "visCFFSingleLaneShowAll", value: UserValue::Formula("0") },
    UserRow { name: "LineWeight", value: UserValue::Formula("0.75 pt") },
    UserRow { name: "BPMNPool", value: UserValue::Formula("TRUE") },
];
static CATALOG_POOL: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 7.2677, height: 1.25 }) },
    data: &DATA_POOL,
    actions: &ACTIONS_POOL,
    user: &USER_POOL,
    points: Points::Observed(30),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Sequence Flow (bpmn.sequence-flow): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_SEQUENCE_FLOW: (f64, f64) = (1.0, 0.0);
pub(in crate::stencil) static DATA_SEQUENCE_FLOW: [FieldDef; 8] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnConnectingObjectType",
        label: "ConnectingObjectType",
        kind: FieldKind::FixedList("Sequence Flow;Message Flow;Association"),
        value: "Sequence Flow",
        prompt: "",
    },
    FieldDef { row: "BpmnConditionType", label: "ConditionType", kind: FieldKind::FixedList("None;Expression;Default"), value: "None", prompt: "" },
    FieldDef { row: "BpmnDirection", label: "Direction", kind: FieldKind::FixedList("None;One;Both"), value: "One", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Connecting Object",
        prompt: "",
    },
];
static ACTIONS_SEQUENCE_FLOW: [ActionRow; 11] = [
    ActionRow::new("SequenceFlow", "Sequence Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Sequence Flow") }),
    ActionRow::new("MessageFlow", "Message Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Message Flow") }),
    ActionRow::new("Association", "Association")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Association") }),
    ActionRow::new("ConditionType", "Condition Type"),
    ActionRow::new("ConditionNone", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("None") }),
    ActionRow::new("ConditionExpression", "Conditional")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Expression") }),
    ActionRow::new("ConditionDefault", "Default").does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Default") }),
    ActionRow::new("Direction", "Direction").hidden(),
    ActionRow::new("DirectionNone", "None").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("None") }),
    ActionRow::new("DirectionOne", "One").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("One") }),
    ActionRow::new("DirectionBoth", "Both").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("Both") }),
];
static USER_SEQUENCE_FLOW: [UserRow; 5] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Connecting Object") },
    UserRow { name: "PositionX", value: UserValue::Formula("12.7 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "PositionY", value: UserValue::Formula("2.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "NearestPointOnPath", value: UserValue::Formula("0.5") },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_SEQUENCE_FLOW: [Point; 1] = [pc(fw(0.5), fh(-0.25), 0.0, -1.0)];
static CATALOG_SEQUENCE_FLOW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.0 }) },
    data: &DATA_SEQUENCE_FLOW,
    actions: &ACTIONS_SEQUENCE_FLOW,
    user: &USER_SEQUENCE_FLOW,
    layers: &["Connector"],
    points: Points::Observed(1),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Message Flow (bpmn.message-flow): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_MESSAGE_FLOW: (f64, f64) = (1.0, 0.0);
pub(in crate::stencil) static DATA_MESSAGE_FLOW: [FieldDef; 8] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnConnectingObjectType",
        label: "ConnectingObjectType",
        kind: FieldKind::FixedList("Sequence Flow;Message Flow;Association"),
        value: "Message Flow",
        prompt: "",
    },
    FieldDef { row: "BpmnConditionType", label: "ConditionType", kind: FieldKind::FixedList("None;Expression;Default"), value: "None", prompt: "" },
    FieldDef { row: "BpmnDirection", label: "Direction", kind: FieldKind::FixedList("None;One;Both"), value: "One", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Connecting Object",
        prompt: "",
    },
];
static ACTIONS_MESSAGE_FLOW: [ActionRow; 11] = [
    ActionRow::new("SequenceFlow", "Sequence Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Sequence Flow") }),
    ActionRow::new("MessageFlow", "Message Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Message Flow") }),
    ActionRow::new("Association", "Association")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Association") }),
    ActionRow::new("ConditionType", "Condition Type").hidden(),
    ActionRow::new("ConditionNone", "None").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("None") }),
    ActionRow::new("ConditionExpression", "Conditional")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Expression") }),
    ActionRow::new("ConditionDefault", "Default")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Default") }),
    ActionRow::new("Direction", "Direction").hidden(),
    ActionRow::new("DirectionNone", "None").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("None") }),
    ActionRow::new("DirectionOne", "One").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("One") }),
    ActionRow::new("DirectionBoth", "Both").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("Both") }),
];
static USER_MESSAGE_FLOW: [UserRow; 5] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Connecting Object") },
    UserRow { name: "PositionX", value: UserValue::Formula("12.7 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "PositionY", value: UserValue::Formula("2.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "NearestPointOnPath", value: UserValue::Formula("0.5") },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_MESSAGE_FLOW: [Point; 1] = [pc(fw(0.5), fh(-0.25), 0.0, -1.0)];
static CATALOG_MESSAGE_FLOW: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.0 }) },
    data: &DATA_MESSAGE_FLOW,
    actions: &ACTIONS_MESSAGE_FLOW,
    user: &USER_MESSAGE_FLOW,
    layers: &["Connector"],
    points: Points::Observed(1),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Association (bpmn.association): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_ASSOCIATION: (f64, f64) = (1.0, 0.0);
pub(in crate::stencil) static DATA_ASSOCIATION: [FieldDef; 8] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnConnectingObjectType",
        label: "ConnectingObjectType",
        kind: FieldKind::FixedList("Sequence Flow;Message Flow;Association"),
        value: "Association",
        prompt: "",
    },
    FieldDef { row: "BpmnConditionType", label: "ConditionType", kind: FieldKind::FixedList("None;Expression;Default"), value: "None", prompt: "" },
    FieldDef { row: "BpmnDirection", label: "Direction", kind: FieldKind::FixedList("None;One;Both"), value: "None", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Connecting Object",
        prompt: "",
    },
];
static ACTIONS_ASSOCIATION: [ActionRow; 11] = [
    ActionRow::new("SequenceFlow", "Sequence Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Sequence Flow") }),
    ActionRow::new("MessageFlow", "Message Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Message Flow") }),
    ActionRow::new("Association", "Association")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Association") }),
    ActionRow::new("ConditionType", "Condition Type").hidden(),
    ActionRow::new("ConditionNone", "None").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("None") }),
    ActionRow::new("ConditionExpression", "Conditional")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Expression") }),
    ActionRow::new("ConditionDefault", "Default")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Default") }),
    ActionRow::new("Direction", "Direction"),
    ActionRow::new("DirectionNone", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("None") }),
    ActionRow::new("DirectionOne", "One").does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("One") }),
    ActionRow::new("DirectionBoth", "Both").does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("Both") }),
];
static USER_ASSOCIATION: [UserRow; 5] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Connecting Object") },
    UserRow { name: "PositionX", value: UserValue::Formula("12.7 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "PositionY", value: UserValue::Formula("2.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "NearestPointOnPath", value: UserValue::Formula("0.5") },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_ASSOCIATION: [Point; 1] = [pc(fw(0.5), fh(-0.25), 0.0, -1.0)];
static CATALOG_ASSOCIATION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.0 }) },
    data: &DATA_ASSOCIATION,
    actions: &ACTIONS_ASSOCIATION,
    user: &USER_ASSOCIATION,
    layers: &["Connector"],
    points: Points::Observed(1),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Sub-Process (bpmn.sub-process): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_CALL_ACTIVITY: (f64, f64) = (1.0, 0.75);
pub(in crate::stencil) static DATA_CALL_ACTIVITY: [FieldDef; 17] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnActivityType", label: "ActivityType", kind: FieldKind::FixedList("Task;Sub-Process"), value: "Sub-Process", prompt: "" },
    FieldDef {
        row: "BpmnLoopType",
        label: "LoopType",
        kind: FieldKind::FixedList("None;Standard;Parallel MultiInstance;Sequential MultiInstance"),
        value: "None",
        prompt: "",
    },
    FieldDef {
        row: "BpmnTaskType",
        label: "TaskType",
        kind: FieldKind::FixedList("None;Service;Receive;Send;User;Script;Abstract;Manual;Instantiating Receive;Business Rule"),
        value: "None",
        prompt: "",
    },
    FieldDef { row: "BpmnScript", label: "Script", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnInstantiate", label: "Instantiate", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnSubProcessType",
        label: "SubProcessType",
        kind: FieldKind::FixedList("Embedded;Reusable;Reference"),
        value: "Embedded",
        prompt: "",
    },
    FieldDef { row: "BpmnIsCollapsed", label: "IsCollapsed", kind: FieldKind::Boolean, value: "1", prompt: "" },
    FieldDef { row: "BpmnIsATransaction", label: "IsATransaction", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnIsForCompensation", label: "IsForCompensation", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Sub-Process",
        prompt: "",
    },
    FieldDef { row: "BpmnAdHoc", label: "AdHoc", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnAdHocOrdering", label: "AdHocOrdering", kind: FieldKind::FixedList("Sequential;Parallel"), value: "Parallel", prompt: "" },
    FieldDef {
        row: "BpmnBoundaryType",
        label: "BoundaryType",
        kind: FieldKind::FixedList("Default;Call;Event;Transaction"),
        value: "Call",
        prompt: "",
    },
];
static ACTIONS_CALL_ACTIVITY: [ActionRow; 28] = [
    ActionRow::new("ResizeWithText", "Resize with Text").hidden(),
    ActionRow::new("SetDefaultSize", "Set to Default Size").hidden().does(Behaviour::RestoreDefaultSize),
    ActionRow::new("Loop", "Loop"),
    ActionRow::new("NoLoop", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("None") }),
    ActionRow::new("StandardLoop", "Standard").does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Standard") }),
    ActionRow::new("ParallelLoop", "Parallel Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Parallel MultiInstance") }),
    ActionRow::new("TriggerResult", "Task Type").hidden_when(COLLAPSED),
    ActionRow::new("NoTaskType", "None")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("None") }),
    ActionRow::new("Service", "Service")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Service") }),
    ActionRow::new("Receive", "Receive")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Receive") }),
    ActionRow::new("Send", "Send").hidden_when(COLLAPSED).does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Send") }),
    ActionRow::new("User", "User").hidden_when(COLLAPSED).does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("User") }),
    ActionRow::new("Script", "Script")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Script") }),
    ActionRow::new("AdHoc", "Ad-Hoc").hidden_when(NOT_COLLAPSED).does(Behaviour::Toggle { cell: Local::Prop("BpmnAdHoc") }),
    ActionRow::new("Compensation", "Compensation").does(Behaviour::Toggle { cell: Local::Prop("BpmnIsForCompensation") }),
    ActionRow::new("Transaction", "Transaction").hidden_when(NOT_COLLAPSED).does(Behaviour::Toggle { cell: Local::Prop("BpmnIsATransaction") }),
    ActionRow::new("Collapsed", "Collapsed").checked().hidden(),
    ActionRow::new("ActivityType", "Activity Type"),
    ActionRow::new("Task", "Task").does(Behaviour::Run(crate::stencil::hooks::bpmn::ACTIVITY_TASK)),
    ActionRow::new("CollapsedSubProcess", "Collapsed Sub-Process").does(Behaviour::Run(crate::stencil::hooks::bpmn::ACTIVITY_SUB_PROCESS)),
    ActionRow::new("InstantiatingReceive", "Instantiating Receive")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Instantiating Receive") }),
    ActionRow::new("Manual", "Manual")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Manual") }),
    ActionRow::new("BusinessRule", "Business Rule")
        .hidden_when(COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnTaskType"), value: Literal::Text("Business Rule") }),
    ActionRow::new("SequentialLoop", "Sequential Multi-Instance")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnLoopType"), value: Literal::Text("Sequential MultiInstance") }),
    ActionRow::new("Boundary", "Boundary").hidden_when(NOT_COLLAPSED),
    ActionRow::new("BoundaryDefault", "Default")
        .hidden_when(NOT_COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Default") }),
    ActionRow::new("BoundaryEvent", "Event")
        .hidden_when(NOT_COLLAPSED)
        .does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Event") }),
    ActionRow::new("BoundaryCall", "Call").does(Behaviour::Choose { cell: Local::Prop("BpmnBoundaryType"), value: Literal::Text("Call") }),
];
static USER_CALL_ACTIVITY: [UserRow; 12] = [
    UserRow { name: "BpmnNumIconsVisible", value: UserValue::Formula("1") },
    UserRow { name: "BpmnIsExtendedSubProcess", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvStructureType", value: UserValue::Formula("0") },
    UserRow { name: "msvSDContainerResize", value: UserValue::Formula("0") },
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Collapsed Sub-Process") },
    UserRow { name: "BpmnIconHeight", value: UserValue::Formula("4.064 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BpmnIconPinY", value: UserValue::Formula("3.175 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "BpmnBoundaryType", value: UserValue::Formula("0") },
    UserRow { name: "DefaultWidth", value: UserValue::Width },
    UserRow { name: "DefaultHeight", value: UserValue::Height },
    UserRow { name: "ResizeTxtHeight", value: UserValue::Height },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_CALL_ACTIVITY: [Point; 12] = [
    pc(fw(0.0), fh(0.25), -1.0, 0.0),
    pc(fw(0.0), fh(0.5), -1.0, 0.0),
    pc(fw(0.0), fh(0.75), -1.0, 0.0),
    pc(fw(0.25), fh(1.0), 0.0, 1.0),
    pc(fw(0.5), fh(1.0), 0.0, 1.0),
    pc(fw(0.75), fh(1.0), 0.0, 1.0),
    pc(fw(1.0), fh(0.75), 1.0, 0.0),
    pc(fw(1.0), fh(0.5), 1.0, 0.0),
    pc(fw(1.0), fh(0.25), 1.0, 0.0),
    pc(fw(0.75), fh(0.0), 0.0, -1.0),
    pc(fw(0.5), fh(0.0), 0.0, -1.0),
    pc(fw(0.25), fh(0.0), 0.0, -1.0),
];
static CATALOG_CALL_ACTIVITY: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.75 }) },
    data: &DATA_CALL_ACTIVITY,
    actions: &ACTIONS_CALL_ACTIVITY,
    user: &USER_CALL_ACTIVITY,
    layers: &["Flowchart"],
    points: Points::Observed(12),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Pool (bpmn.pool): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_LANE: (f64, f64) = (7.2677, 1.25);
pub(in crate::stencil) static DATA_LANE: [FieldDef; 14] = [
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Lane",
        prompt: "",
    },
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "Function", prompt: "" },
    FieldDef {
        row: "BpmnPoolElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Pool",
        prompt: "",
    },
    FieldDef { row: "BpmnPoolId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnPoolCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnPoolDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnPoolName", label: "Name", kind: FieldKind::String, value: "Title", prompt: "" },
    FieldDef { row: "BPMNPoolLanes", label: "Lanes", kind: FieldKind::Number, value: "1", prompt: "" },
    FieldDef { row: "BPMNPoolBoundaryVisible", label: "BoundaryVisible", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BPMNPoolMainPool", label: "MainPool", kind: FieldKind::Boolean, value: "0", prompt: "" },
    FieldDef { row: "BpmnMultiInstance", label: "Multi-Instance", kind: FieldKind::Boolean, value: "0", prompt: "" },
];
static ACTIONS_LANE: [ActionRow; 1] = [ActionRow::new("Row_1", "Multi-Instance").does(Behaviour::Toggle { cell: Local::Prop("BpmnMultiInstance") })];
static USER_LANE: [UserRow; 23] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Swimlane;Lane;DoNotContain") },
    UserRow { name: "msvStructureType", value: UserValue::Text("Container") },
    UserRow { name: "msvSDContainerMargin", value: UserValue::Formula("0.25 in*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "msvSDContainerResize", value: UserValue::Formula("0") },
    UserRow { name: "msvSDContainerNoHighlight", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDContainerNoRibbon", value: UserValue::Formula("TRUE") },
    UserRow { name: "msvSDContainerStyle", value: UserValue::Formula("1") },
    UserRow { name: "visDirection", value: UserValue::Formula("1") },
    UserRow { name: "HeadingSide", value: UserValue::Formula("1") },
    UserRow { name: "msvSDContainerStyleCount", value: UserValue::Formula("6") },
    UserRow { name: "msvSDContainerRequiredCategories", value: UserValue::Formula("0") },
    UserRow { name: "msvSDContainerExcludedCategories", value: UserValue::Text("CFF Container;CFF List;Swimlane;Phase;NonCFF") },
    UserRow { name: "RTL", value: UserValue::Formula("0") },
    UserRow { name: "visMasterStencil", value: UserValue::Text("bpmn_u.vssx") },
    UserRow { name: "visRotateLabel", value: UserValue::Formula("0") },
    UserRow { name: "visHeadingText", value: UserValue::Text("Function") },
    UserRow { name: "visCFFStyle", value: UserValue::Formula("7") },
    UserRow { name: "msvSDContainerLocked", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvLayoutIncludeSubshapes", value: UserValue::Formula("FALSE") },
    UserRow { name: "msvSDMembersOnHiddenLayer", value: UserValue::Formula("TRUE") },
    UserRow { name: "visCFFSingleLaneShowAll", value: UserValue::Formula("0") },
    UserRow { name: "LineWeight", value: UserValue::Formula("0.75 pt") },
    UserRow { name: "BPMNPool", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_LANE: [Point; 0] = [];
static CATALOG_LANE: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 7.2677, height: 1.25 }) },
    data: &DATA_LANE,
    actions: &ACTIONS_LANE,
    user: &USER_LANE,
    points: Points::Observed(0),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
/// Association (bpmn.association): the drop size in inches (M5).
pub(in crate::stencil) const SIZE_DATA_ASSOCIATION: (f64, f64) = (1.0, 0.0);
pub(in crate::stencil) static DATA_DATA_ASSOCIATION: [FieldDef; 8] = [
    FieldDef { row: "BpmnId", label: "Id", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnCategories", label: "Categories", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnDocumentation", label: "Documentation", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef { row: "BpmnName", label: "Name", kind: FieldKind::String, value: "", prompt: "" },
    FieldDef {
        row: "BpmnConnectingObjectType",
        label: "ConnectingObjectType",
        kind: FieldKind::FixedList("Sequence Flow;Message Flow;Association"),
        value: "Association",
        prompt: "",
    },
    FieldDef { row: "BpmnConditionType", label: "ConditionType", kind: FieldKind::FixedList("None;Expression;Default"), value: "None", prompt: "" },
    FieldDef { row: "BpmnDirection", label: "Direction", kind: FieldKind::FixedList("None;One;Both"), value: "One", prompt: "" },
    FieldDef {
        row: "BpmnElementType",
        label: "ElementType",
        kind: FieldKind::FixedList("Sub-Process;Event;Gateway;Process Diagram;Pool;Lane;Artifact;Connecting Object"),
        value: "Connecting Object",
        prompt: "",
    },
];
static ACTIONS_DATA_ASSOCIATION: [ActionRow; 11] = [
    ActionRow::new("SequenceFlow", "Sequence Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Sequence Flow") }),
    ActionRow::new("MessageFlow", "Message Flow")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Message Flow") }),
    ActionRow::new("Association", "Association")
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConnectingObjectType"), value: Literal::Text("Association") }),
    ActionRow::new("ConditionType", "Condition Type").hidden(),
    ActionRow::new("ConditionNone", "None").hidden().does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("None") }),
    ActionRow::new("ConditionExpression", "Conditional")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Expression") }),
    ActionRow::new("ConditionDefault", "Default")
        .hidden()
        .does(Behaviour::Choose { cell: Local::Prop("BpmnConditionType"), value: Literal::Text("Default") }),
    ActionRow::new("Direction", "Direction"),
    ActionRow::new("DirectionNone", "None").does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("None") }),
    ActionRow::new("DirectionOne", "One").does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("One") }),
    ActionRow::new("DirectionBoth", "Both").does(Behaviour::Choose { cell: Local::Prop("BpmnDirection"), value: Literal::Text("Both") }),
];
static USER_DATA_ASSOCIATION: [UserRow; 5] = [
    UserRow { name: "msvShapeCategories", value: UserValue::Text("Connecting Object") },
    UserRow { name: "PositionX", value: UserValue::Formula("12.7 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "PositionY", value: UserValue::Formula("2.5 mm*IF(DropOnPageScale>0,DropOnPageScale,1)") },
    UserRow { name: "NearestPointOnPath", value: UserValue::Formula("0.5") },
    UserRow { name: "IsInstance", value: UserValue::Formula("TRUE") },
];
pub(in crate::stencil) static POINTS_DATA_ASSOCIATION: [Point; 1] = [pc(fw(0.5), fh(-0.25), 0.0, -1.0)];
static CATALOG_DATA_ASSOCIATION: Catalog = Catalog {
    sizes: Sizes::Observed { us: None, metric: Some(Size { width: 1.0, height: 0.0 }) },
    data: &DATA_DATA_ASSOCIATION,
    actions: &ACTIONS_DATA_ASSOCIATION,
    user: &USER_DATA_ASSOCIATION,
    layers: &["Connector"],
    points: Points::Observed(1),
    unknown: &["the US file's size and cells", "what each control handle's drag does"],
    ..Catalog::NONE
};
pub(in crate::stencil) static CATALOGS: [((u16, u16), &Catalog); 19] = [
    ((15, 20), &CATALOG_TASK),
    ((15, 21), &CATALOG_GATEWAY),
    ((15, 22), &CATALOG_START_EVENT),
    ((15, 23), &CATALOG_END_EVENT),
    ((15, 24), &CATALOG_INTERMEDIATE_EVENT),
    ((15, 25), &CATALOG_SUB_PROCESS),
    ((15, 26), &CATALOG_EXPANDED_SUB_PROCESS),
    ((15, 27), &CATALOG_CALL_ACTIVITY),
    ((15, 28), &CATALOG_DATA_OBJECT),
    ((15, 29), &CATALOG_DATA_STORE),
    ((15, 30), &CATALOG_MESSAGE),
    ((15, 31), &CATALOG_GROUP),
    ((15, 32), &CATALOG_TEXT_ANNOTATION),
    ((15, 33), &CATALOG_POOL),
    ((15, 34), &CATALOG_LANE),
    ((15, 35), &CATALOG_SEQUENCE_FLOW),
    ((15, 36), &CATALOG_MESSAGE_FLOW),
    ((15, 37), &CATALOG_ASSOCIATION),
    ((15, 38), &CATALOG_DATA_ASSOCIATION),
];
/// The finisher looks a master up by binary search, so the table is in the order of the identities.
pub(in crate::stencil) static EXTRAS: [Extra; 19] = [
    Extra {
        identity: (15, 20),
        margin_pt: 2.0,
        align: (1, 1),
        flyout: &[
            "NoLoop",
            "StandardLoop",
            "ParallelLoop",
            "NoTaskType",
            "Service",
            "Receive",
            "Send",
            "User",
            "Script",
            "Transaction",
            "Task",
            "CollapsedSubProcess",
            "InstantiatingReceive",
            "Manual",
            "BusinessRule",
            "SequentialLoop",
            "BoundaryDefault",
            "BoundaryEvent",
        ],
        begins: &["ResizeWithText", "Loop", "TriggerResult", "AdHoc", "Compensation", "Collapsed", "ActivityType", "Boundary"],
        hidden_data: &[
            "BpmnId",
            "BpmnName",
            "BpmnActivityType",
            "BpmnScript",
            "BpmnInstantiate",
            "BpmnSubProcessType",
            "BpmnIsCollapsed",
            "BpmnIsATransaction",
            "BpmnElementType",
            "BpmnAdHoc",
            "BpmnAdHocOrdering",
        ],
        checks: &[
            ("AdHoc", "Prop.BpmnAdHoc"),
            ("Compensation", "Prop.BpmnIsForCompensation"),
            ("Transaction", "Prop.BpmnIsATransaction"),
            ("Task", IS_TASK),
            ("CollapsedSubProcess", COLLAPSED),
        ],
        flyout_when: &[("BoundaryCall", COLLAPSED)],
        begins_when: &[("BoundaryCall", NOT_COLLAPSED)],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 21),
        margin_pt: 2.0,
        align: (1, 1),
        flyout: &[
            "ExclusiveData",
            "ExclusiveDataWithMarker",
            "ExclusiveEvent",
            "Inclusive",
            "Parallel",
            "Complex",
            "ExclusiveInstantiate",
            "ParallelInstantiate",
        ],
        begins: &["ResizeWithText", "Type"],
        hidden_data: &["BpmnElementType", "BpmnId", "BpmnName"],
        checks: &[
            (
                "ExclusiveData",
                "AND(STRSAME(Prop.BpmnGatewayType,\"Exclusive\"),STRSAME(Prop.BpmnExclusiveType,\"Data\"),NOT(Prop.BpmnMarkerVisible))",
            ),
            (
                "ExclusiveDataWithMarker",
                "AND(STRSAME(Prop.BpmnGatewayType,\"Exclusive\"),STRSAME(Prop.BpmnExclusiveType,\"Data\"),Prop.BpmnMarkerVisible)",
            ),
            ("ExclusiveEvent", "AND(STRSAME(Prop.BpmnGatewayType,\"Exclusive\"),STRSAME(Prop.BpmnExclusiveType,\"Event\"))"),
        ],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 22),
        margin_pt: 2.0,
        align: (1, 1),
        flyout: &[
            "Start",
            "Intermediate",
            "IntermediateThrowing",
            "End",
            "NoTriggerResult",
            "Message",
            "Timer",
            "Error",
            "Cancel",
            "Compensation",
            "Conditional",
            "Link",
            "Signal",
            "Terminate",
            "Multiple",
            "StartNonInterrupting",
            "IntermediateNonInterrupting",
            "Escalation",
            "ParallelMultiple",
        ],
        begins: &["TriggerResult"],
        hidden_data: &[
            "BpmnId",
            "BpmnName",
            "BpmnTriggerOrResult",
            "BpmnTriggerOrResult_Intermediate",
            "BpmnTriggerOrResult_End_Throwing",
            "BpmnTriggerOrResult_End",
            "BpmnEventDetailType",
            "BpmnElementType",
            "BpmnTriggerOrResult_Start_NonInterrupting",
            "BpmnTriggerOrResult_Intermediate_NonInterrupting",
        ],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 23),
        margin_pt: 2.0,
        align: (1, 1),
        flyout: &[
            "Start",
            "Intermediate",
            "IntermediateThrowing",
            "End",
            "NoTriggerResult",
            "Message",
            "Timer",
            "Error",
            "Cancel",
            "Compensation",
            "Conditional",
            "Link",
            "Signal",
            "Terminate",
            "Multiple",
            "StartNonInterrupting",
            "IntermediateNonInterrupting",
            "Escalation",
            "ParallelMultiple",
        ],
        begins: &["TriggerResult"],
        hidden_data: &[
            "BpmnId",
            "BpmnName",
            "BpmnTriggerOrResult",
            "BpmnTriggerOrResult_Start",
            "BpmnTriggerOrResult_Intermediate",
            "BpmnTriggerOrResult_End_Throwing",
            "BpmnEventDetailType",
            "BpmnElementType",
            "BpmnTriggerOrResult_Start_NonInterrupting",
            "BpmnTriggerOrResult_Intermediate_NonInterrupting",
        ],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 24),
        margin_pt: 2.0,
        align: (1, 1),
        flyout: &[
            "Start",
            "Intermediate",
            "IntermediateThrowing",
            "End",
            "NoTriggerResult",
            "Message",
            "Timer",
            "Error",
            "Cancel",
            "Compensation",
            "Conditional",
            "Link",
            "Signal",
            "Terminate",
            "Multiple",
            "StartNonInterrupting",
            "IntermediateNonInterrupting",
            "Escalation",
            "ParallelMultiple",
        ],
        begins: &["TriggerResult"],
        hidden_data: &[
            "BpmnId",
            "BpmnName",
            "BpmnTriggerOrResult",
            "BpmnTriggerOrResult_Start",
            "BpmnTriggerOrResult_End_Throwing",
            "BpmnTriggerOrResult_End",
            "BpmnEventDetailType",
            "BpmnElementType",
            "BpmnTriggerOrResult_Start_NonInterrupting",
            "BpmnTriggerOrResult_Intermediate_NonInterrupting",
        ],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 25),
        margin_pt: 2.0,
        align: (1, 1),
        margins: Some([2.0, 2.0, 2.0, 8.0]),
        flyout: &[
            "NoLoop",
            "StandardLoop",
            "ParallelLoop",
            "NoTaskType",
            "Service",
            "Receive",
            "Send",
            "User",
            "Script",
            "Transaction",
            "Task",
            "CollapsedSubProcess",
            "InstantiatingReceive",
            "Manual",
            "BusinessRule",
            "SequentialLoop",
            "BoundaryDefault",
            "BoundaryEvent",
        ],
        begins: &["ResizeWithText", "Loop", "TriggerResult", "AdHoc", "Compensation", "Collapsed", "ActivityType", "Boundary"],
        hidden_data: &[
            "BpmnId",
            "BpmnName",
            "BpmnActivityType",
            "BpmnTaskType",
            "BpmnScript",
            "BpmnInstantiate",
            "BpmnIsCollapsed",
            "BpmnIsATransaction",
            "BpmnElementType",
            "BpmnAdHocOrdering",
        ],
        checks: &[
            ("AdHoc", "Prop.BpmnAdHoc"),
            ("Compensation", "Prop.BpmnIsForCompensation"),
            ("Transaction", "Prop.BpmnIsATransaction"),
            ("Task", IS_TASK),
            ("CollapsedSubProcess", COLLAPSED),
        ],
        flyout_when: &[("BoundaryCall", COLLAPSED)],
        begins_when: &[("BoundaryCall", NOT_COLLAPSED)],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 26),
        margin_pt: 2.0,
        align: (1, 0),
        flyout: &[
            "NoLoop",
            "StandardLoop",
            "ParallelLoop",
            "NoTaskType",
            "Service",
            "Receive",
            "Send",
            "User",
            "Script",
            "Transaction",
            "Task",
            "CollapsedSubProcess",
            "InstantiatingReceive",
            "Manual",
            "BusinessRule",
            "BoundaryDefault",
            "BoundaryEvent",
            "BoundaryCall",
            "SequentialLoop",
        ],
        begins: &["Loop", "TriggerResult", "AdHoc", "Compensation", "Collapsed", "ActivityType", "Boundary"],
        hidden_data: &[
            "BpmnId",
            "BpmnName",
            "BpmnActivityType",
            "BpmnTaskType",
            "BpmnScript",
            "BpmnInstantiate",
            "BpmnIsCollapsed",
            "BpmnIsATransaction",
            "BpmnElementType",
            "BpmnAdHocOrdering",
        ],
        checks: &[("AdHoc", "Prop.BpmnAdHoc"), ("Compensation", "Prop.BpmnIsForCompensation"), ("Transaction", "Prop.BpmnIsATransaction")],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 27),
        margin_pt: 2.0,
        align: (1, 1),
        margins: Some([2.0, 2.0, 2.0, 8.0]),
        flyout: &[
            "NoLoop",
            "StandardLoop",
            "ParallelLoop",
            "NoTaskType",
            "Service",
            "Receive",
            "Send",
            "User",
            "Script",
            "Transaction",
            "Task",
            "CollapsedSubProcess",
            "InstantiatingReceive",
            "Manual",
            "BusinessRule",
            "SequentialLoop",
            "BoundaryDefault",
            "BoundaryEvent",
        ],
        begins: &["ResizeWithText", "Loop", "TriggerResult", "AdHoc", "Compensation", "Collapsed", "ActivityType", "Boundary"],
        hidden_data: &[
            "BpmnId",
            "BpmnName",
            "BpmnActivityType",
            "BpmnTaskType",
            "BpmnScript",
            "BpmnInstantiate",
            "BpmnIsCollapsed",
            "BpmnIsATransaction",
            "BpmnElementType",
            "BpmnAdHocOrdering",
        ],
        checks: &[
            ("AdHoc", "Prop.BpmnAdHoc"),
            ("Compensation", "Prop.BpmnIsForCompensation"),
            ("Transaction", "Prop.BpmnIsATransaction"),
            ("Task", IS_TASK),
            ("CollapsedSubProcess", COLLAPSED),
        ],
        flyout_when: &[("BoundaryCall", COLLAPSED)],
        begins_when: &[("BoundaryCall", NOT_COLLAPSED)],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 28),
        margin_pt: 2.0,
        align: (1, 0),
        hidden_data: &["BpmnId", "BpmnArtifactType", "BpmnName", "BpmnText", "BpmnCategoryRef", "BpmnElementType"],
        checks: &[("Checkbox", "Prop.BpmnCollection")],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 29),
        margin_pt: 4.0,
        align: (1, 1),
        begins: &["ResizeWithText"],
        hidden_data: &["BpmnId", "BpmnName", "BpmnElementType"],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 30),
        margin_pt: 4.0,
        align: (1, 1),
        begins: &["Initiating"],
        hidden_data: &["BpmnId", "BpmnName", "BpmnElementType"],
        checks: &[("Initiating", "Prop.BpmnInitiating")],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 31),
        margin_pt: 2.0,
        align: (1, 0),
        hidden_data: &["BpmnId", "BpmnArtifactType", "BpmnName", "BpmnState", "BpmnText", "BpmnElementType"],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 32),
        margin_pt: 6.0,
        align: (0, 1),
        margins: Some([6.0, 6.0, 4.0, 4.0]),
        flyout: &[
            "CStyle1",
            "CStyle2",
            "CStyle3",
            "CStyle4",
            "CStyle5",
            "CStyle6",
            "CStyle7",
            "CStyle8",
            "CStyle9",
            "CStyle10",
            "CStyle11",
            "CStyle12",
            "CStyle13",
            "CStyle14",
            "CStyle15",
            "CStyle16",
            "CStyle17",
            "CStyle18",
            "CStyle19",
            "CStyle20",
            "OrientTop",
            "OrientBottom",
            "OrientLeft",
            "OrientRight",
            "OrientAuto",
            "LeaderHidden",
            "LeaderCenter",
            "LeaderMidpoints",
        ],
        begins: &["CStyle5", "CStyle6", "CStyle19", "CStyle20", "OrientationRoot", "OrientAuto"],
        hidden_data: &[
            "BpmnId",
            "BpmnArtifactType",
            "BpmnName",
            "BpmnState",
            "BpmnProperties",
            "BpmnProperties_Name",
            "BpmnProperties_Type",
            "BpmnProperties_Value",
            "BpmnProperties_Value_ExpressionBody",
            "BpmnProperties_Value_ExpressionLanguage",
            "BpmnProperties_Correlation",
            "BpmnText",
            "BpmnCategoryRef",
            "BpmnElementType",
        ],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 33),
        margin_pt: 4.0,
        align: (1, 1),
        hidden_data: &[
            "BpmnElementType",
            "BpmnId",
            "BpmnCategories",
            "BpmnDocumentation",
            "BpmnName",
            "BpmnPoolId",
            "BpmnPoolName",
            "BPMNPoolLanes",
            "BPMNPoolBoundaryVisible",
        ],
        checks: &[("Row_1", "Prop.BpmnMultiInstance")],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 34),
        margin_pt: 4.0,
        align: (1, 1),
        hidden_data: &[
            "BpmnElementType",
            "BpmnId",
            "BpmnCategories",
            "BpmnDocumentation",
            "BpmnName",
            "BpmnPoolId",
            "BpmnPoolName",
            "BPMNPoolLanes",
            "BPMNPoolBoundaryVisible",
        ],
        checks: &[("Row_1", "Prop.BpmnMultiInstance")],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 35),
        margin_pt: 4.0,
        align: (1, 1),
        flyout: &["ConditionNone", "ConditionExpression", "ConditionDefault", "DirectionNone", "DirectionOne", "DirectionBoth"],
        begins: &["ConditionType", "Direction"],
        hidden_data: &["BpmnId", "BpmnName", "BpmnDirection", "BpmnElementType"],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 36),
        margin_pt: 4.0,
        align: (1, 1),
        flyout: &["ConditionNone", "ConditionExpression", "ConditionDefault", "DirectionNone", "DirectionOne", "DirectionBoth"],
        begins: &["ConditionType", "Direction"],
        hidden_data: &["BpmnId", "BpmnName", "BpmnConditionType", "BpmnDirection", "BpmnElementType"],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 37),
        margin_pt: 4.0,
        align: (1, 1),
        flyout: &["ConditionNone", "ConditionExpression", "ConditionDefault", "DirectionNone", "DirectionOne", "DirectionBoth"],
        begins: &["ConditionType", "Direction"],
        hidden_data: &["BpmnId", "BpmnName", "BpmnConditionType", "BpmnElementType"],
        ..Extra::NONE
    },
    Extra {
        identity: (15, 38),
        margin_pt: 4.0,
        align: (1, 1),
        flyout: &["ConditionNone", "ConditionExpression", "ConditionDefault", "DirectionNone", "DirectionOne", "DirectionBoth"],
        begins: &["ConditionType", "Direction"],
        hidden_data: &["BpmnId", "BpmnName", "BpmnConditionType", "BpmnElementType"],
        ..Extra::NONE
    },
];
