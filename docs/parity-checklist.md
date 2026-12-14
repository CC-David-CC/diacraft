# Parity checklist

> **Last reviewed:** 2026-12-13

The target is the reference app's desktop edition. The reference app was never taken apart: what it does comes from public documentation and public sample files, and the files DiaCraft writes are being tested by opening them in it, in LibreOffice Draw and in draw.io. This is the backlog: one row for each row of the feature inventories in `/` (`inventory-*.md`), with the inventory's area, feature name and priority, scored by what the code does on the date above. Feature rows are scored D (done), P (partial) or M (missing), and weighted P0, P1 or P2. The summary comes from `cargo xtask parity`: D counts 1, P counts a half, M counts 0, and a P0 weighs 3, a P1 2 and a P2 1.

**How a row is scored.**

* **D**: an engine command does what the row's grade says and, for a feature a person uses in the window, a window control or a key sends it. A dialog or a second key that is only another way to the same function may be missing; a part of the behaviour the grade names may not.
* **P**: part of it. [`parity-evidence.md`](parity-evidence.md) says what is missing, in a line: the engine has it and the window does not wire it (engine only), the window has the control and the engine lacks the behaviour, or a named part of the behaviour is absent.
* **M**: otherwise. A P2 row is M unless the evidence page says more.
* The window's clipboard, group and stencil controls were wired in gap U20, after a change had left them drawn and quiet, and their rows kept the scores they had when they counted as engine only (P) until the rows were read again on 2026-11-21. Cut, copy and paste, Duplicate by Ctrl-drag and Nested groups are D. Group and ungroup and Open a stencil from More Shapes are D from the Size & Position pane sizes a group, and More Shapes opens every built-in stencil. The More Shapes entry also closes a checked stencil and opens it again, and the menu stays open after each choice, with a dot on each category and folder that holds an open stencil. Duplicate command and Copy shapes between pages and files stay P, for the parts the evidence page names.
* Drawing what an opened file holds (themes, background pages, layers, pictures) belongs to the viewer and is not a row; a row that asks for the act (apply a theme, assign a layer, insert a picture) is scored on that act.
* Scores err low. A row is D only for what is there and works, not for a menu item that exists.
* **Out of scope by policy** ([roadmap](roadmap.md#out-of-scope-by-policy)): running VBA, the Visual Basic editor, recording VBA macros and COM add-ins stay M and are not planned; a file's VBA project is kept and never run.

**Numbers.** The counts and percentages below are **measured** (`cargo xtask parity` over the table). Each D, P or M is **estimated**: a reading of the command registry, the window's source and tests, and the docs on 2026-11-21, and not a test of each row. Evidence for the rows scored D or P is in [`parity-evidence.md`](parity-evidence.md).

The approved application icon is in the OS window decoration, with no duplicate in the app's top bar; the File Home cover remains. The **Backstage / Start screen** row is P: with Show New screen on launch on, DiaCraft starts on the Home page, which has recent drawings and a blank drawing but no template tiles; it is off at first, by the owner's choice, and DiaCraft starts on a blank drawing.

The first additional stencil batch (2026-11-12) moved the Gane-Sarson notation row from M to P. The rounded total then remained 20%; the roadmap and target summary were synchronized to that measured checklist value. A later reading (2026-11-21) moves five rows (see the revision history) and the weighted figure from 19.96% to 20.18%, which still rounds to 20%, so those summaries stand.

The accepted stencil presentation is a compact chooser, fixed square icon cards and name-only tooltips. The More Shapes and search checks cover all 41 original Embellishments. Its filter covers only the current stencil, and Enter in the box (or its magnifier) searches every stencil, which is what the Search for shapes row scores: that row and Quick Shapes are D, and Shape search options is P.

**Scheduled next** (owner, 2026-11-25), after the 0.3 items, in the order the owner listed them ([roadmap](roadmap.md#current-focus)). All four are designed and under way (the roadmap's Current focus says what each has built), and each row keeps its score until the work that closes it lands:

1. Connectors that route around shapes, and are routed again when a shape moves: under Connectors: Routing, Automatic reroute on moving shapes (P0, P, the one open P0 item) and Route around placeable shapes (P1, M). Text on a connector covers four native Text Block cases on straight and bent routes. Target moves, undo, redo and native reopen exercise position and directed angle. Pointer-event tests also drag the visible native label at its original size on both routes. In the align-and-return command replay, the free route recovers its centred bend and the hand-edited route recovers its displaced leg.
2. The ShapeSheet window, with a command that sets any cell: the rows under ShapeSheet: Opening a sheet, Reading a sheet and Editing formulas (built the window's reading, its editing and its rows and sections, and they scored the rows they cover; Insert Function, Insert Cell Name, AutoComplete and reference by click stay M; built the commands that write rows and sections).
3. The Common diagram formats row tracks opening draw.io files and their compressed form, and saving and exporting them, as files and inside SVG and PNG images, including upright connector labels and explicit rotation on plain and shaped child labels. Each page of such a file takes its measurement units from DiaCraft's own attribute, else from its paper size. The feature inventories have no row for this import. A freshly imported connector's own label keeps its explicit placement relative to the route through a target move and a `.diacraft` reopen. The OpenDocument Graphics row covers a separate import rule. An untransformed page-level ODG connector label defaults to a rightward horizontal baseline through a target move and ODG reopen. On ODG export, one-sided padding keeps an upright label editable on a symmetric bend. Draw retained its +6.00 mm horizontal offset as the target moved. The synthetic ODG return test keeps the hand-edited middle leg and checks both the editable endpoint and rendered arrow tip against the moved target’s glue point. The same-format save tests check the unedited RGB-bearing ODG byte-for-byte, reopen its exact expression after editing another label, and check the source and destination bytes after rejecting a destructive edit. Kani checked row membership for one recorded shape and one unrecorded shape over every optional section and row index. Blink also confirmed both original ODG copies retained the line and fill expressions on reopen, with an external stroke edit taking precedence only on its own cell. [`file-format-parity.md`](file-format-parity.md). Scene JSON import is tracked in that row too, as partial import support: its mappings and what acceptance remains are in [the evidence](scene-json-import-evidence.md), and no inventory score changes from it. Review regressions additionally cover painted bounds, independent page colours, shared label edits, conflicting group hierarchies and image decoding budgets.
4. DiaCraft's own UML, BPMN, C4, network and database stencils, drawn by the project with no copied art: they give shapes to the rows under Diagram kinds: UML, Networks and cloud and Database diagrams and to the BPMN rows under Diagram kinds: Flowcharts. Nineteen of those rows are partial since the network, UML, BPMN and database stencils were built (UMLCLASS, UMLSEQ, BPMN and ERD: the two network templates, nine UML rows, four BPMN rows and four database rows), beside the Gane-Sarson row, which was P before; a stencil alone makes none of those rows done, and no row names C4.

<!-- SUMMARY -->
**Weighted breadth parity: 57%** over 978 features.

| Priority | Features | Done | Partial | Missing | Parity |
|---|---|---|---|---|---|
| P0 | 56 | 55 | 1 | 0 | 99% |
| P1 | 296 | 167 | 92 | 37 | 72% |
| P2 | 626 | 117 | 148 | 361 | 31% |

| Area | Parity |
|---|---|
| Document | 76% |
| Shapes | 72% |
| Connectors | 62% |
| ShapeSheet | 53% |
| Styling | 84% |
| Diagram kinds | 48% |
| Data | 63% |
| Process | 41% |
| Automation | 11% |
| Review | 36% |
| Backstage | 34% |
| Cloud | 0% |

Open P0 items: Automatic reroute on moving shapes.

## Rows

### Document: Pages and page tabs

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Add a page from the page tabs | P1 | D |
| Document | Insert a page with chosen properties | P1 | P |
| Document | Delete a page | P1 | D |
| Document | Rename a page | P1 | D |
| Document | Reorder pages by dragging a tab | P1 | D |
| Document | Reorder pages with renumbering | P1 | D |
| Document | Duplicate a page | P1 | D |
| Document | Move between pages | P1 | D |
| Document | Drag shapes to another page tab | P1 | M |
| Document | Copy shapes between pages and files | P1 | P |

### Document: Background pages

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Create a background page | P1 | D |
| Document | Turn a foreground page into a background | P2 | D |
| Document | Assign a background to a page | P1 | D |
| Document | Background shapes are read-only from the foreground | P1 | D |
| Document | Backgrounds gallery | P1 | P |
| Document | Borders and Titles gallery | P1 | P |
| Document | New page shares the latest background | P2 | M |
| Document | Shared background takes the largest page size | P2 | P |
| Document | Watermark on a background page | P2 | M |
| Document | Theme on a border page reaches its drawing page | P2 | M |

### Document: Page setup and drawing scale

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Page size independent of printer paper | P1 | D |
| Document | Page size presets and custom size | P0 | D |
| Document | Page orientation | P0 | D |
| Document | Auto Size extends the page | P0 | D |
| Document | Fit page to drawing | P1 | D |
| Document | Resize the page by dragging its edge | P1 | D |
| Document | Drawing scale presets and custom ratio | P1 | D |
| Document | Measurement units per page | P1 | D |
| Document | Page rotation by handle | P2 | M |
| Document | View as Horizontal and View as Vertical | P2 | M |
| Document | Center the drawing on the page | P2 | M |

### Document: Grid, rulers, guides and snapping

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Show or hide the grid | P0 | D |
| Document | Variable grid density | P1 | D |
| Document | Fixed grid spacing | P2 | D |
| Document | Grid origin | P2 | P |
| Document | Show or hide rulers | P1 | D |
| Document | Ruler position markers | P2 | M |
| Document | Ruler subdivisions | P2 | D |
| Document | Ruler zero point | P2 | P |
| Document | Show or hide guides | P1 | D |
| Document | Create and delete guides | P1 | D |
| Document | Guide points | P2 | D |
| Document | Glue shapes to guides | P1 | P |
| Document | Snap on or off | P0 | D |
| Document | Choice of snap targets | P1 | P |
| Document | Snap strength | P2 | M |
| Document | Shape extension lines | P2 | M |
| Document | Isometric angle lines | P2 | M |
| Document | Page breaks shown on the page | P1 | D |

### Document: Layers

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Create, rename and delete layers | P1 | D |
| Document | Assign shapes to layers | P1 | D |
| Document | Active layers | P1 | D |
| Document | Layer visibility | P1 | D |
| Document | Layer printing | P1 | D |
| Document | Layer lock | P1 | D |
| Document | Layer snap and glue | P2 | D |
| Document | Layer colour and transparency | P2 | D |
| Document | Remove unreferenced layers | P2 | D |
| Document | Layers come with shapes | P2 | M |

### Document: Viewing and windows

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Scroll and zoom with the wheel | P0 | D |
| Document | Zoom controls and keys | P0 | D |
| Document | Zoom and pan by Ctrl+Shift | P1 | D |
| Document | Pan & Zoom window | P1 | P |
| Document | Touch pinch and drag | P2 | P |
| Document | Task panes show, hide and float | P1 | P |
| Document | New window on the same drawing | P2 | M |
| Document | Arrange, cascade and switch windows | P2 | M |
| Document | Right-to-left view direction | P2 | M |
| Document | Drawing Explorer window | P2 | P |

### Document: Undo and protection

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Multi-level undo and redo | P0 | D |
| Document | Protect Document | P2 | M |

### Document: Printing

| Area | Feature | Priority | Status |
|---|---|---|---|
| Document | Print a drawing | P0 |D |
| Document | Print range | P1 |D |
| Document | Fit current view to one sheet | P2 | M |
| Document | Print preview | P1 |P |
| Document | Tiling across sheets | P1 |D |
| Document | Print zoom Adjust to | P1 |P |
| Document | Print zoom Fit to sheets | P1 |P |
| Document | Printer paper size and orientation | P1 |D |
| Document | Print margins and centring | P2 |P |
| Document | Print gridlines | P2 | M |
| Document | Printed headers and footers | P1 | D |
| Document | Print without the background | P2 | M |
| Document | Non-printing shapes | P2 |P |
| Document | Background printing | P2 |P |

### Shapes: Shapes window and stencils

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | [Shapes window with stacked stencils](ui-parity.md#stencil-gallery) | P0 | D |
| Shapes | Drag a master onto the page | P0 | D |
| Shapes | Insert a selected master by keyboard | P2 | D |
| Shapes | Stamp tool | P2 | M |
| Shapes | Minimize the Shapes window | P1 | D |
| Shapes | Open a stencil from More Shapes | P0 | D |
| Shapes | Close and reorder stencils | P1 | D |
| Shapes | Search for shapes | P1 | D |
| Shapes | Shape search options | P2 | P |
| Shapes | Search result becomes a document master | P2 | M |
| Shapes | Online shape search and download | P2 | M |
| Shapes | Quick Shapes | P1 | D |
| Shapes | My Shapes folder and Favorites | P1 | M |
| Shapes | Stencil view modes | P2 | M |

### Shapes: Masters and custom stencils

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Create a custom stencil | P1 | M |
| Shapes | Edit a stencil | P1 | M |
| Shapes | Add a master by dragging a shape to a stencil | P1 | M |
| Shapes | Edit a master | P1 | M |
| Shapes | Instances inherit from their master | P0 | D |
| Shapes | Rename and delete masters | P1 | M |
| Shapes | Edit a master's icon | P2 | M |
| Shapes | Document stencil | P1 | M |
| Shapes | Master Explorer | P2 | M |
| Shapes | Drop shape resizes to the drawing scale | P1 | D |
| Shapes | Share a stencil file | P2 | M |

### Shapes: Selecting shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Select a shape by clicking | P0 | D |
| Shapes | Add to and remove from a selection | P0 | D |
| Shapes | Primary shape in a multiple selection | P1 | D |
| Shapes | Area selection | P0 | D |
| Shapes | Lasso selection | P1 | D |
| Shapes | Select partly enclosed shapes | P2 | D |
| Shapes | Select all | P0 | D |
| Shapes | Select by Type | P1 | D |
| Shapes | Clear the selection | P0 | D |
| Shapes | Keyboard focus and selection | P1 | M |

### Shapes: Moving, sizing and turning shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Move by dragging | P0 | D |
| Shapes | Nudge with arrow keys | P1 | D |
| Shapes | Move Shapes by distance | P2 | P |
| Shapes | Resize with handles | P0 | D |
| Shapes | Resize a 1-D shape by its endpoints | P0 | D |
| Shapes | Size & Position window | P1 | D |
| Shapes | Units and arithmetic in Size & Position | P1 | D |
| Shapes | Pin position | P1 | P |
| Shapes | Rotate by handle | P1 | D |
| Shapes | Rotate by typed angle | P1 | D |
| Shapes | Rotate 90 and flip | P1 | D |
| Shapes | Rotate or flip a whole diagram | P2 | D |
| Shapes | Duplicate by Ctrl-drag | P1 | D |
| Shapes | Cut, copy and paste | P0 | D |
| Shapes | Duplicate command | P1 | P |
| Shapes | Paste as hyperlink | P2 | P |
| Shapes | Paste Special | P1 | P |
| Shapes | Delete | P0 | D |
| Shapes | Change Shape | P1 | D |
| Shapes | Control handles | P1 | D |
| Shapes | Shape-specific menu commands | P1 | P |
| Shapes | Mini toolbar on right-click | P1 | M |
| Shapes | Touch tap sequence | P2 | M |
| Shapes | Touch to add shapes | P2 | M |
| Shapes | Live preview from galleries | P1 | P |

### Shapes: Arrange

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Align shapes | P0 | D |
| Shapes | Auto Align | P1 | M |
| Shapes | Auto Align and Space | P1 | M |
| Shapes | Auto Space and Spacing Options | P1 | P |
| Shapes | Distribute shapes | P1 | M |
| Shapes | Distribute with guides | P2 | M |
| Shapes | Array shapes | P2 | M |
| Shapes | Move off Page Breaks | P2 | D |
| Shapes | Dynamic grid | P1 | P |
| Shapes | Bring to front and send to back | P0 | D |
| Shapes | Bring forward and send backward | P1 | D |
| Shapes | Group and ungroup | P0 | D |
| Shapes | Add to and remove from a group | P1 | D |
| Shapes | Nested groups | P1 | D |
| Shapes | Convert to Group | P2 | P |
| Shapes | Select a shape inside a group | P1 | D |
| Shapes | Group behaviour settings | P2 | M |

### Shapes: Drawing tools and geometry

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Rectangle and ellipse tools | P1 | D |
| Shapes | Line tool | P1 | D |
| Shapes | Build a shape from segments | P1 | D |
| Shapes | Pencil tool | P1 | D |
| Shapes | Arc tool | P1 | D |
| Shapes | Freeform tool | P1 | D |
| Shapes | Edit vertices | P1 | D |
| Shapes | Close a path into a filled shape | P1 | D |
| Shapes | 1-D and 2-D shape behaviour | P0 | D |
| Shapes | Union | P1 | D |
| Shapes | Combine | P1 | D |
| Shapes | Fragment | P1 | D |
| Shapes | Intersect | P1 | D |
| Shapes | Subtract | P1 | D |
| Shapes | Join | P2 | D |
| Shapes | Trim | P2 | D |
| Shapes | Offset | P2 | D |
| Shapes | Fit Curve | P2 | D |
| Shapes | Update Alignment Box | P2 | M |
| Shapes | Corner rounding | P1 | P |
| Shapes | Measure tool shapes | P2 | D |
| Shapes | Dimension shapes | P2 | P |

### Shapes: Shape properties

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Shape protection locks | P1 | P |
| Shapes | Lock from selection | P2 | M |
| Shapes | Double-click action | P2 | M |
| Shapes | Name a shape | P2 | M |
| Shapes | ScreenTip on a shape | P1 | D |
| Shapes | Hyperlinks on a shape | P1 | D |
| Shapes | Follow a hyperlink | P1 | D |
| Shapes | Embed an object from another program | P2 | M |

### Shapes: Text

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Type text on a selected shape | P0 | D |
| Shapes | Double-click to edit text | P0 | D |
| Shapes | Auto zoom while editing small text | P1 | M |
| Shapes | Text tool and text boxes | P0 | D |
| Shapes | Vertical text box | P2 | P |
| Shapes | Text Block tool | P1 | D |
| Shapes | Rotate text | P1 | D |
| Shapes | Font and size | P0 | D |
| Shapes | Font colour | P0 | D |
| Shapes | Bold, italic and underline | P0 | D |
| Shapes | Double underline | P2 | M |
| Shapes | Strikethrough | P2 | D |
| Shapes | Case changes | P1 | D |
| Shapes | Subscript and superscript | P1 | D |
| Shapes | Font width scale | P2 | D |
| Shapes | Overline | P2 | M |
| Shapes | Horizontal paragraph alignment | P0 | D |
| Shapes | Vertical text alignment | P1 | D |
| Shapes | Indents and paragraph spacing | P1 | P |
| Shapes | Text ruler | P1 | M |
| Shapes | Bulleted lists | P1 | D |
| Shapes | Tab stops | P1 | P |
| Shapes | Text block margins and text background | P2 | P |
| Shapes | Right-to-left text direction | P2 | D |
| Shapes | Text fields | P1 | P |
| Shapes | Insert symbol | P2 | D |
| Shapes | Equation Editor object | P2 | M |
| Shapes | Find text | P1 | P |
| Shapes | Replace text | P1 | P |

Text fields remain partial. The round-trip test `odg_fields_across.rs` verifies the date, clock and field formatting through VSDX and two ODG saves, and checks that a changed paragraph alignment is reported.

### Shapes: Callouts and containers

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Add a callout | P1 | P |
| Shapes | Callout follows its shape | P1 | D |
| Shapes | Callout shapes from stencils | P2 | M |
| Shapes | Add a container | P1 | D |
| Shapes | Container membership by drop | P1 | D |
| Shapes | Members move, copy and delete with the container | P1 | D |
| Shapes | Attach a shape to a container edge | P2 | P |
| Shapes | Container style and margins | P1 | D |
| Shapes | Container fit and auto resize | P1 | D |
| Shapes | Lock a container | P2 | D |
| Shapes | Disband a container | P1 | D |
| Shapes | Select container contents | P2 | D |
| Shapes | Connect to a container | P2 | P |
| Shapes | Container heading position | P2 | P |
| Shapes | List shapes | P2 | M |

The partial grade for Container heading position includes the two OpenDocument heading directions and the authored text area in standard markup (F68). The original Draw check passed direction and failed word fit in all four cases. The area-only correction kept one word wholly within the outlined strip. A size-only probe on the full left recipe subsequently fitted both words within the teal by setting the size on the spans’ named text style. Setting it on the enclosing graphic style left the area-only result unchanged. In the final two drawings with the size on the span styles, Draw verified all four titles on one line inside the teal strip, in the intended direction, with each title independently editable.

### Shapes: Pictures and inserted objects

| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | Insert a picture from file | P1 | P |
| Shapes | Stock images, icons and online pictures | P2 | M |
| Shapes | Move, resize and format a picture | P1 | D |
| Shapes | Crop a picture | P1 | M |
| Shapes | Picture brightness and contrast | P2 | M |
| Shapes | Picture image controls | P2 | M |
| Shapes | Picture AutoBalance | P2 | M |
| Shapes | Compress pictures | P2 | M |
| Shapes | Insert a chart | P2 | M |
| Shapes | Tables from shapes | P2 | M |
| Shapes | Insert a CAD drawing | P2 | M |

### Connectors: Drawing connectors

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Connector tool | P0 | D |
| Connectors | Connect Shapes command | P1 | P |
| Connectors | AutoConnect arrows and flyout | P0 | D |
| Connectors | AutoConnect drag to an existing shape | P1 | D |
| Connectors | Drop a master on an AutoConnect arrow | P1 | D |
| Connectors | AutoConnect toggle at two levels | P1 | P |
| Connectors | Which shapes the AutoConnect flyout offers | P2 | P |
| Connectors | Alternative connector shapes | P2 | M |
| Connectors | Connector control on the Insert tab | P2 | M |

### Connectors: Glue and connection points

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Point-to-point glue | P0 | D |
| Connectors | Shape-to-shape glue | P0 | D |
| Connectors | Mixed glue on one connector | P1 | D |
| Connectors | Glue master switch and targets | P1 | P |
| Connectors | Glued and unglued end markers | P1 | D |
| Connectors | Unglue one end by dragging | P0 | D |
| Connectors | Unglue both ends with an arrow key | P2 | M |
| Connectors | Connector to connector | P2 | P |
| Connectors | Show connection points | P1 | P |
| Connectors | Add, move and delete connection points | P1 | M |
| Connectors | Inward, outward and both point types | P2 | M |
| Connectors | Glue to the shape outline or its alignment box | P2 | M |
| Connectors | Which side a shape-glued 1-D shape takes | P2 | M |

### Connectors: Routing

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Right-angle connectors | P0 | D |
| Connectors | Straight connectors | P1 | P |
| Connectors | Curved connectors | P1 | P |
| Connectors | Default connector type for a page | P1 | D |
| Connectors | Routing style per page and connector | P1 | P |
| Connectors | Automatic reroute on moving shapes | P0 | P |
| Connectors | Route around placeable shapes | P1 | M |
| Connectors | Reset Connector | P1 | D |
| Connectors | Edit a connector path by hand | P0 | D |
| Connectors | Reverse Ends | P1 | D |
| Connectors | Connector splits when a shape drops on it | P1 | P |
| Connectors | Healing a connector when a shape is deleted | P1 | M |
| Connectors | Move shapes away on drop | P2 | M |
| Connectors | Page spacing for routing | P2 | P |

For Automatic reroute on moving shapes, the synthetic VSDX control moves a glued target and reopens the drawing. A local text angle follows the connector frame, a page-relative formula holds the page angle and the bare-zero control becomes upright. Kani checked which imported angle cells reach the automatic angle rule for every finite pair of local and shape angles and all four flip configurations. [Format evidence](file-format-parity.md)

On VSDX export, two Windows trials of a retained bend kept the displaced label’s directed baseline and text-block offset as the glued target moved. The writer regression exercises Save As and reopen. Kani checked the export selector with eight independently varied cells, including guarded text width, authored rotation and swapped local-pin formulas. [N5 measurements and scope](file-format-parity.md#vsdx-label-on-a-retained-bend)

### Connectors: Line jumps

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Show line jumps | P1 | P |
| Connectors | Line jump style | P2 | P |
| Connectors | Which connector carries the jump | P2 | P |
| Connectors | Line jump size | P2 | D |
| Connectors | Line jump direction on a connector | P2 | P |

### Connectors: Connector text

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Text on a connector | P0 | D |
| Connectors | Move connector text along the line | P1 | P |
| Connectors | Save a custom connector | P2 | M |
| Connectors | Connector tool uses the selected master | P1 | M |

### Connectors: Automatic layout

| Area | Feature | Priority | Status |
|---|---|---|---|
| Connectors | Re-Layout Page | P1 | P |
| Connectors | Layout placement, flip and spacing options | P2 | P |
| Connectors | Layout on a selection | P1 | M |
| Connectors | Exclude a shape from layout | P2 | M |
| Connectors | Avoid Page Breaks option | P2 | D |

### ShapeSheet: Opening a sheet

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Open the sheet of a shape, page or document | P1 | D |
| ShapeSheet | Sheets of other objects | P2 | P |
| ShapeSheet | Run in developer mode | P2 | M |
| ShapeSheet | Sheet stays on the object it opened with | P2 | D |
| ShapeSheet | Open each sheet in the same window | P2 | M |

### ShapeSheet: Reading a sheet

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Sections, rows and cells in a sheet window | P1 | P |
| ShapeSheet | Drawing and sheet update together | P2 | D |
| ShapeSheet | Selecting a vertex cell marks it on the drawing | P2 | M |
| ShapeSheet | Show formulas or values | P1 | D |
| ShapeSheet | Local and inherited cell colours | P2 | D |
| ShapeSheet | Error values in cells | P2 | D |
| ShapeSheet | Move around a sheet with the keyboard | P2 | P |
| ShapeSheet | Show or hide sections | P2 | D |
| ShapeSheet | Collapse or expand a section | P2 | D |

### ShapeSheet: Editing formulas

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Edit in the cell or the formula bar | P1 | D |
| ShapeSheet | Type a new formula | P1 | D |
| ShapeSheet | Empty formula returns to inheriting | P1 | D |
| ShapeSheet | Reference a cell by clicking it | P2 | M |
| ShapeSheet | Copy a formula between cells | P2 | D |
| ShapeSheet | Formula AutoComplete | P2 | M |
| ShapeSheet | Edit a long formula in a larger editor | P2 | D |
| ShapeSheet | Insert a function from a list | P2 | M |
| ShapeSheet | Insert a cell name from a list | P2 | M |

### ShapeSheet: Sections and rows

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Insert a section | P2 | D |
| ShapeSheet | Delete a section | P2 | D |
| ShapeSheet | Insert a row | P2 | D |
| ShapeSheet | Delete a row | P2 | D |
| ShapeSheet | Change a row's type | P2 | M |
| ShapeSheet | Expand a row | P2 | M |
| ShapeSheet | Row commands for shape data, hyperlinks and actions | P2 | D |

### ShapeSheet: Tracing formulas

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Formula Tracing window | P2 | M |
| ShapeSheet | Trace dependent cells | P2 | M |
| ShapeSheet | Trace precedent cells | P2 | M |
| ShapeSheet | Go to a traced cell | P2 | M |
| ShapeSheet | Trace back and forward | P2 | M |

### ShapeSheet: Style Explorer

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Style Explorer window | P2 | M |
| ShapeSheet | Show which cells inherit from a style | P2 | M |
| ShapeSheet | Show which style a cell inherits from | P2 | M |

### ShapeSheet: Action tags and shape identity

| Area | Feature | Priority | Status |
|---|---|---|---|
| ShapeSheet | Action tags on a shape | P2 | M |
| ShapeSheet | Turn action tags on or off | P2 | M |
| ShapeSheet | Show a shape's ID | P2 | M |

### Styling: Themes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Apply a theme | P0 | D |
| Styling | Apply a theme to one page or all | P1 | D |
| Styling | Remove a theme | P1 | D |
| Styling | Apply theme to new shapes | P1 | D |
| Styling | Stop a theme reaching a shape | P1 | D |
| Styling | Standard colours stay put | P1 | D |
| Styling | Theme variants | P1 | D |
| Styling | Swap a theme's colours | P1 | P |
| Styling | Swap a theme's effects | P2 | D |
| Styling | Swap a theme's connector style | P2 | D |
| Styling | Theme embellishment | P2 | P |
| Styling | Custom theme colours | P2 | D |
| Styling | Text stays visible against a dark background | P2 | M |
| Styling | Theme background colour | P2 | M |

### Styling: Quick Styles and format copying

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Apply a Quick Style | P1 | D |
| Styling | Format Painter | P1 | D |
| Styling | Format Painter on many shapes | P1 | D |

### Styling: Fill

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Fill colour | P0 | D |
| Styling | Custom colours by RGB or hex | P1 | D |
| Styling | Fill transparency | P1 | D |
| Styling | Gradient fill | P1 | D |
| Styling | Gradient rotates with the shape | P2 | D |
| Styling | Pattern fill | P1 | D |
| Styling | Custom fill, line and line-end patterns | P2 | P |
| Styling | Color Palette dialog | P2 | M |

### Styling: Line

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Line colour | P0 | D |
| Styling | Line weight | P0 | D |
| Styling | Line dash style | P1 | D |
| Styling | Arrowheads on lines | P0 | D |
| Styling | Line cap | P2 | D |
| Styling | Compound line | P2 | D |
| Styling | Line transparency | P1 | D |
| Styling | Gradient line | P2 | D |
| Styling | Format ink | P2 | M |

### Styling: Effects

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Format Shape pane with live preview | P1 | D |
| Styling | Drop shadow | P1 | D |
| Styling | Page shadow offset | P2 | M |
| Styling | Reflection | P2 | P |
| Styling | Glow | P2 | P |
| Styling | Soft edges | P2 | P |
| Styling | Bevel | P2 | P |
| Styling | 3-D rotation | P2 | P |
| Styling | Hand-drawn themes and sketch effect | P2 | P |

### Styling: Named styles

| Area | Feature | Priority | Status |
|---|---|---|---|
| Styling | Apply a named style | P2 | M |
| Styling | Define a named style | P2 | M |

### Diagram kinds: Starting from a template

File, New setup can finish with an editable template page. The data-file organization chart rows record the completed employee import.

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Start a drawing from a template | P0 | D |
| Diagram kinds | Template opens its stencils | P0 | D |
| Diagram kinds | Template sets page scale, size and orientation | P1 | P |
| Diagram kinds | Choose metric or US units when starting | P1 | D |
| Diagram kinds | Browse templates by category | P1 | P |
| Diagram kinds | Search for a template | P1 | D |
| Diagram kinds | Template adds its own ribbon tab | P1 | M |
| Diagram kinds | Starter diagrams beside the blank template | P2 | M |
| Diagram kinds | Sample diagrams for the common kinds | P2 | D |
| Diagram kinds | Save a drawing as a custom template | P1 | P |
| Diagram kinds | Start a drawing from a custom template | P1 | P |
| Diagram kinds | Partner-created templates and diagrams | P2 | M |

### Diagram kinds: Flowcharts

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Flowchart template | P0 | D |
| Diagram kinds | Off-page reference links two pages | P1 | M |
| Diagram kinds | Number Shapes | P2 | M |
| Diagram kinds | Cross-Functional Flowchart template | P1 | D |
| Diagram kinds | Swimlane orientation | P1 | D |
| Diagram kinds | Insert a swimlane | P1 | D |
| Diagram kinds | Swimlane holds its shapes | P1 | D |
| Diagram kinds | Move and resize swimlanes | P1 | P |
| Diagram kinds | Swimlane label text and direction | P1 | D |
| Diagram kinds | Phase separators | P1 | D |
| Diagram kinds | Work Flow Diagram template | P2 | D |
| Diagram kinds | BPMN Diagram template | P1 | P |
| Diagram kinds | BPMN shape variants by right-click | P1 | P |
| Diagram kinds | BPMN connector types | P1 | P |
| Diagram kinds | BPMN refuses non-standard styling | P2 | P |
| Diagram kinds | BPMN workflow starter templates | P2 | M |
| Diagram kinds | SDL Diagram template | P2 | D |
| Diagram kinds | IDEF0 Diagram template | P2 | D |
| Diagram kinds | IDEF0 title block and activity boxes | P2 | M |
| Diagram kinds | IDEF0 arrow join, fork, branch and tunnel | P2 | M |
| Diagram kinds | IDEF0 node trees | P2 | M |
| Diagram kinds | Microsoft SharePoint Workflow template | P2 | M |

### Diagram kinds: Process methods

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Audit Diagram template | P2 | P |
| Diagram kinds | Event-driven Process Chain template | P2 | P |
| Diagram kinds | Fault Tree Analysis template | P2 | P |
| Diagram kinds | ITIL Diagram template | P2 | M |
| Diagram kinds | Six Sigma Diagram template | P2 | P |
| Diagram kinds | House of Quality matrix | P2 | P |
| Diagram kinds | TQM Diagram template | P2 | P |
| Diagram kinds | Value Stream Map template | P2 | P |
| Diagram kinds | Cause and Effect Diagram template | P2 | P |

### Diagram kinds: Schedules

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Calendar template | P1 | P |
| Diagram kinds | Generate a month or day calendar with dates | P1 | D |
| Diagram kinds | Generate a week or multi-week calendar | P2 | D |
| Diagram kinds | Generate a year calendar | P2 | D |
| Diagram kinds | Calendar appointment shapes | P2 | P |
| Diagram kinds | Calendar multi-day events | P2 | P |
| Diagram kinds | Calendar day markers and text | P2 | D |
| Diagram kinds | Thumbnail month shape | P2 | D |
| Diagram kinds | Timeline template | P1 | P |
| Diagram kinds | Timeline bar with dates and scale | P1 | D |
| Diagram kinds | Timeline date formats and markings | P2 | P |
| Diagram kinds | Timeline milestones | P1 | D |
| Diagram kinds | Timeline intervals | P1 | D |
| Diagram kinds | Timeline text moves off the bar with a bracket | P2 | P |
| Diagram kinds | Today marker and elapsed time update themselves | P2 | P |
| Diagram kinds | Expanded timeline | P2 | P |
| Diagram kinds | Synchronized milestones and intervals | P2 | P |
| Diagram kinds | Change timeline, milestone and interval style | P2 | D |
| Diagram kinds | Import a Project file into a timeline | P2 | M |
| Diagram kinds | Export a timeline to a Project file | P2 | M |
| Diagram kinds | Gantt Chart template | P1 | P |
| Diagram kinds | Gantt timescale range and units | P2 | D |
| Diagram kinds | Gantt task rows and durations | P1 | D |
| Diagram kinds | Gantt milestones as zero-length tasks | P2 | D |
| Diagram kinds | Gantt summary tasks by indent | P2 | P |
| Diagram kinds | Gantt task dependencies | P1 | D |
| Diagram kinds | Gantt percent complete | P2 | P |
| Diagram kinds | Gantt bar and marker styles | P2 | M |
| Diagram kinds | Gantt data columns | P2 | P |
| Diagram kinds | Gantt working time | P2 | P |
| Diagram kinds | Gantt timescale navigation | P2 | D |
| Diagram kinds | Gantt frame and timescale width | P2 | P |
| Diagram kinds | Build a Gantt chart from a data file | P2 | M |
| Diagram kinds | PERT Chart template | P2 | P |
| Diagram kinds | PERT hierarchical summary shape | P2 | D |

### Diagram kinds: Organization charts

Eleven families of org chart shapes (Outline, the 0.2.5 stencil, and ten more) give each position kind as a group, with a team frame, title blocks and three reporting lines; Change Style (the families' gallery, the reference's name) moves a chart to another family, on a page with no position too, and opens its stencil, each position keeping its centre in one undo step, Apply Style, and with its check item Apply Automatic Layouts to Shape Styles (checked at the start) lays the chart out again as a second step, Layout, as the reference does, and Change Position Type one position to another kind. A position may be a group of members (owner ruling 2026-11-29): the layout, the links, Insert Picture (on the group's frame member), the style families and the wizard work on it, and the commands take a member's ID. In the window the first click selects the group and a second click its member, and the Org Chart tab and the right-click menu serve the position either way. The employee wizard imports CSV, TSV and XLSX records by column index and attaches a connector for each supervisor link. The supported field choices are the employee key, supervisor, displayed name and title, and additional stored properties. Other source providers, pictures and manual pagination remain open.

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Organization Chart template | P1 | D |
| Diagram kinds | Drop a shape on its manager | P1 | P |
| Diagram kinds | Change a position's type | P2 | D |
| Diagram kinds | Org chart layout for a whole chart | P1 | P |
| Diagram kinds | Arrange one manager's subordinates | P1 | P |
| Diagram kinds | Re-layout an org chart | P1 | D |
| Diagram kinds | Fit an org chart to the page | P2 | M |
| Diagram kinds | Org chart spacing | P2 | M |
| Diagram kinds | Show or hide subordinates | P2 | M |
| Diagram kinds | Move a report left or right | P2 | M |
| Diagram kinds | Org chart shape styles | P2 | P |
| Diagram kinds | Org chart families of position shapes | P2 | D |
| Diagram kinds | Org chart shape size controls | P2 | M |
| Diagram kinds | Org chart picture on a shape | P1 | P |
| Diagram kinds | Org chart pictures from a folder | P2 | M |
| Diagram kinds | Fields shown on org chart shapes | P2 | M |
| Diagram kinds | Team frame and dotted-line reports | P2 | D |
| Diagram kinds | Org chart wizard from a data file | P1 | P |
| Diagram kinds | Org chart wizard from a database or directory | P2 | M |
| Diagram kinds | Org chart wizard makes a sample data file | P2 | M |
| Diagram kinds | Org chart wizard field choices | P2 | P |
| Diagram kinds | Org chart across several pages | P2 | M |
| Diagram kinds | Hyperlink a person across pages | P2 | M |
| Diagram kinds | Synchronized copies of a person | P2 | M |
| Diagram kinds | Refresh an org chart from its data | P2 | M |
| Diagram kinds | Compare two versions of an org chart | P2 | P |
| Diagram kinds | Export org chart data | P2 | M |

### Diagram kinds: Brainstorming and mind maps

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Brainstorming Diagram template | P1 | P |
| Diagram kinds | Add main topic, subtopic and peer | P1 | P |
| Diagram kinds | Add multiple subtopics at once | P2 | M |
| Diagram kinds | Auto-arrange topics | P1 | M |
| Diagram kinds | Outline window for topics | P2 | M |
| Diagram kinds | Re-parent topics in the outline | P2 | M |
| Diagram kinds | Reorder topics in the outline only | P2 | M |
| Diagram kinds | Move a topic to a new page | P2 | M |
| Diagram kinds | Association line between topics | P2 | D |

### Diagram kinds: Charts and marketing shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Charts and Graphs template | P2 | D |
| Diagram kinds | Bar graph shapes | P2 | P |
| Diagram kinds | 3-D bar graph and axis | P2 | P |
| Diagram kinds | Line graph shape | P2 | P |
| Diagram kinds | Pie chart shape | P2 | D |
| Diagram kinds | Pie slice shapes for an emphasized slice | P2 | P |
| Diagram kinds | Graph axis labels and annotations | P2 | P |
| Diagram kinds | Marketing Charts and Diagrams template | P2 | D |
| Diagram kinds | Circle-spoke shape | P2 | P |
| Diagram kinds | Market analysis and marketing mix shapes | P2 | P |
| Diagram kinds | Matrix shape | P2 | P |
| Diagram kinds | Pyramid and triangle shapes | P2 | P |
| Diagram kinds | Venn diagram shape | P2 | P |

### Diagram kinds: General diagrams

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Diagram template | P0 | D |
| Diagram kinds | Block Diagram template | P1 | D |
| Diagram kinds | Open-ended blocks that flow together | P2 | M |
| Diagram kinds | Tree shapes in block diagrams | P2 | M |
| Diagram kinds | Concentric layers for onion diagrams | P2 | M |
| Diagram kinds | Block Diagram With Perspective template | P2 | P |
| Diagram kinds | Second vanishing point | P2 | M |
| Diagram kinds | Depth of a perspective block | P2 | M |
| Diagram kinds | Business Matrix diagrams | P2 | P |
| Diagram kinds | Cycle diagrams | P2 | P |
| Diagram kinds | Pyramid diagrams | P2 | P |
| Diagram kinds | Venn Diagram template | P2 | M |
| Diagram kinds | Graph and Math Shapes stencil | P2 | M |
| Diagram kinds | Infographic, sticky note and icon stencils | P2 | D |
| Diagram kinds | Three-dimensional stencils and templates | P2 | M |

### Diagram kinds: PivotDiagram

The shared reader can select a worksheet or a static named range and retain its numeric values. The breakdown and totals rows await the diagram builder.

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | PivotDiagram template | P2 | P |
| Diagram kinds | Break a node down by category | P2 | M |
| Diagram kinds | PivotDiagram totals | P2 | M |
| Diagram kinds | Filter PivotDiagram nodes | P2 | M |
| Diagram kinds | Limit nodes in a breakdown | P2 | M |
| Diagram kinds | Sort a PivotDiagram breakdown | P2 | M |
| Diagram kinds | Rename PivotDiagram items | P2 | M |
| Diagram kinds | Refresh a PivotDiagram | P2 | M |
| Diagram kinds | PivotDiagram from an analysis cube | P2 | M |

### Diagram kinds: Education

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Algebra template | P2 | M |
| Diagram kinds | Analog Clock template | P2 | M |
| Diagram kinds | Electromagnetism template | P2 | M |
| Diagram kinds | Geometry template | P2 | M |
| Diagram kinds | Molecular Models template | P2 | M |
| Diagram kinds | Music Instruments and Notes template | P2 | M |
| Diagram kinds | Organic Compounds and Equations template | P2 | M |
| Diagram kinds | Planisphere template | P2 | M |
| Diagram kinds | School Posters template | P2 | M |
| Diagram kinds | Science Posters template | P2 | M |
| Diagram kinds | Sets template | P2 | M |
| Diagram kinds | Soccer Formations template | P2 | M |
| Diagram kinds | Tournament Fixtures template | P2 | M |
| Diagram kinds | Trigonometry template | P2 | M |

### Diagram kinds: Networks and cloud

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Network Diagram template | P1 | P |
| Diagram kinds | Detailed Network Diagram template | P1 | P |
| Diagram kinds | Network backbone with built-in connectors | P2 | P |
| Diagram kinds | Legend shape | P2 | P |
| Diagram kinds | Label Shapes add-on | P2 | M |
| Diagram kinds | Rack Diagram template | P2 | D |
| Diagram kinds | Rack units on the rack shape | P2 | P |
| Diagram kinds | Equipment glues into a rack | P2 | P |
| Diagram kinds | LDAP Directory template | P2 | P |
| Diagram kinds | Active Directory template | P2 | M |
| Diagram kinds | Azure Diagrams template | P1 | P |
| Diagram kinds | AWS Diagrams template | P1 | P |
| Diagram kinds | Kubernetes shapes | P2 | D |

### Diagram kinds: Maps and floor plans

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Floor Plan template | P1 | D |
| Diagram kinds | Room shapes | P1 | P |
| Diagram kinds | Walls glue and clean up at intersections | P1 | P |
| Diagram kinds | Doors and windows fit into walls | P1 | P |
| Diagram kinds | Wall fixtures glue to walls | P2 | P |
| Diagram kinds | Dimension a wall and type its size | P2 | P |
| Diagram kinds | Add a plan on top of a floor plan | P2 | M |
| Diagram kinds | Home Plan template | P2 | D |
| Diagram kinds | Office Layout template | P1 | P |
| Diagram kinds | Space Plan template | P2 | D |
| Diagram kinds | Space plan startup steps | P2 | M |
| Diagram kinds | Space Explorer and Category Explorer | P2 | M |
| Diagram kinds | Space shape auto-size | P2 | P |
| Diagram kinds | Import space and resource data | P2 | M |
| Diagram kinds | Space plan display options | P2 | M |
| Diagram kinds | Site Plan template | P2 | D |
| Diagram kinds | Parking and plants glue to guides | P2 | M |
| Diagram kinds | HVAC Control Logic template | P2 | P |
| Diagram kinds | Reflected Ceiling Plan template | P2 | P |
| Diagram kinds | HVAC Plan template | P2 | D |
| Diagram kinds | Duct shapes resize by data and join by size | P2 | P |
| Diagram kinds | Duct size label | P2 | P |
| Diagram kinds | Plumbing and Piping Plan template | P2 | D |
| Diagram kinds | Electrical and Telecom Plan template | P2 | D |
| Diagram kinds | Security and Access Plan template | P2 | D |
| Diagram kinds | Plant Layout template | P2 | D |
| Diagram kinds | Directional Map template | P2 | P |
| Diagram kinds | Road and metro base width | P2 | P |
| Diagram kinds | Directional Map 3D template | P2 | P |
| Diagram kinds | Crime Scene Investigation template | P2 | P |
| Diagram kinds | Social-distancing floor plans | P2 | M |

### Diagram kinds: Engineering

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Basic Electrical template | P2 | P |
| Diagram kinds | Circuits and Logic template | P2 | P |
| Diagram kinds | Industrial Control Systems template | P2 | P |
| Diagram kinds | Systems template | P2 | P |
| Diagram kinds | Fluid Power template | P2 | P |
| Diagram kinds | Part and Assembly Drawing template | P2 | P |
| Diagram kinds | Belt drawing with tangent shapes | P2 | D |
| Diagram kinds | Feature control frames | P2 | P |
| Diagram kinds | Welding symbols | P2 | P |
| Diagram kinds | Piping and Instrumentation Diagram template | P2 | P |
| Diagram kinds | Process Flow Diagram template | P2 | P |
| Diagram kinds | Pipeline connects anywhere on equipment | P2 | M |
| Diagram kinds | Valve splits a pipeline | P2 | P |
| Diagram kinds | Component tag numbers | P2 | P |
| Diagram kinds | Renumber process components | P2 | M |

### Diagram kinds: UML

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | UML Class template | P1 | P |
| Diagram kinds | UML class members and fields | P1 | P |
| Diagram kinds | UML Sequence template | P1 | P |
| Diagram kinds | Sequence lifelines | P1 | P |
| Diagram kinds | Sequence messages | P1 | P |
| Diagram kinds | Sequence fragments | P2 | P |
| Diagram kinds | Sequence activation and destruction | P2 | P |
| Diagram kinds | UML Use Case template | P1 | P |
| Diagram kinds | UML Activity template | P1 | P |
| Diagram kinds | UML Component template | P2 | P |
| Diagram kinds | UML component holds other components | P2 | M |
| Diagram kinds | UML stereotype label on a shape | P2 | P |
| Diagram kinds | UML connector type and multiplicity | P2 | P |
| Diagram kinds | UML Deployment template | P2 | P |
| Diagram kinds | UML State Machine template | P2 | P |
| Diagram kinds | UML Communication template | P2 | P |
| Diagram kinds | UML Database Notation template | P2 | P |

### Diagram kinds: Database diagrams

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Crow's Foot Database Notation template | P1 | P |
| Diagram kinds | Set relationship end symbols | P1 | P |
| Diagram kinds | Entity height follows its attributes | P2 | D |
| Diagram kinds | Show attribute types on an entity | P2 | M |
| Diagram kinds | Chen's Database Notation template | P2 | P |
| Diagram kinds | IDEF1X Database Notation template | P2 | P |
| Diagram kinds | Database Model Diagram template | P2 | P |
| Diagram kinds | Table definition and columns | P2 | M |
| Diagram kinds | Column data types | P2 | M |
| Diagram kinds | Portable and physical data types | P2 | M |
| Diagram kinds | User-defined data types | P2 | M |
| Diagram kinds | Composite types and typed tables | P2 | M |
| Diagram kinds | Collection types on a column | P2 | M |
| Diagram kinds | Relationship creates a foreign key | P2 | M |
| Diagram kinds | Relationship cardinality | P2 | M |
| Diagram kinds | Relationship notation on a database model | P2 | M |
| Diagram kinds | Referential integrity actions | P2 | M |
| Diagram kinds | Database indexes | P2 | M |
| Diagram kinds | Database views | P2 | M |
| Diagram kinds | Check clauses, triggers and code window | P2 | M |
| Diagram kinds | Reverse engineer a database | P2 | M |
| Diagram kinds | Import a modelling tool's file | P2 | M |
| Diagram kinds | Data Flow Diagram template | P2 | P |
| Diagram kinds | Data Flow Model Diagram with Gane-Sarson notation | P2 | P |
| Diagram kinds | Yourdon-Coad notation shapes | P2 | P |
| Diagram kinds | COM and OLE template | P2 | P |
| Diagram kinds | Enterprise Application template | P2 | P |
| Diagram kinds | Program Structure template | P2 | P |

### Diagram kinds: Web and interface design

| Area | Feature | Priority | Status |
|---|---|---|---|
| Diagram kinds | Conceptual Web Site template | P2 | P |
| Diagram kinds | Generate a web site map | P2 | M |
| Diagram kinds | Mark broken links on a site map | P2 | M |
| Diagram kinds | Report broken links | P2 | M |
| Diagram kinds | Compare two site maps | P2 | M |
| Diagram kinds | Wireframe Diagram template | P2 | D |
| Diagram kinds | Wireframe Website template | P2 | P |
| Diagram kinds | Wireframe Mobile App template | P2 | P |
| Diagram kinds | Wireframe containers fill from their items | P2 | P |
| Diagram kinds | Wireframe control states | P2 | D |

### Data: Shape Data

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Shape Data window | P1 | D |
| Data | Enter shape data values | P1 | D |
| Data | Add and delete shape data fields | P1 | D |
| Data | Shape data field types | P1 | D |
| Data | Fixed and variable list fields | P1 | D |
| Data | Field display format | P2 | D |
| Data | Prompt text on a field | P2 | D |
| Data | Ask for data on drop | P2 | P |
| Data | Hidden shape data fields | P2 | D |
| Data | Shape data field order | P2 | D |
| Data | Field language and calendar | P2 | P |
| Data | Shape data sets | P2 | D |
| Data | Apply a data set to shapes | P2 | P |

### Data: Importing external data

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Import an Excel workbook through the wizard | P2 | D |
| Data | Quick Import of a workbook | P2 | D |
| Data | Import an Access database | P2 | M |
| Data | Import a SharePoint list | P2 | M |
| Data | Import a SQL Server table or view | P2 | M |
| Data | Import through OLE DB or ODBC | P2 | M |
| Data | Import a delimited text file | P1 | D |
| Data | Reuse a saved data connection | P2 | M |
| Data | Choose a worksheet or range to import | P2 | D |
| Data | Choose columns and rows to import | P2 | P |
| Data | Filter and sort rows on import | P2 | M |
| Data | Key column for matching rows | P1 | D |
| Data | Several data sources in one drawing | P2 | D |

### Data: External Data window

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | External Data window | P1 | D |
| Data | Rename a data column | P2 | D |
| Data | Reorder data columns | P2 | D |
| Data | Hide a data column | P2 | D |

### Data: Linking rows to shapes

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Link a row to a shape by hand | P1 | D |
| Data | Link rules between rows and shapes | P1 | D |
| Data | Linked columns become shape data | P1 | D |
| Data | Link many rows by matching values | P1 | D |
| Data | Create shapes from rows | P1 | D |
| Data | Find the shape or row at the other end of a link | P2 | D |
| Data | Unlink rows and shapes | P2 | D |

### Data: Refreshing data

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Refresh linked data | P1 | D |
| Data | Refresh on a schedule | P2 | D |
| Data | Offer refresh when a drawing opens | P2 | D |
| Data | Link new rows after a refresh | P2 | D |
| Data | Resolve a deleted-row conflict | P2 | D |
| Data | Resolve a duplicate-key conflict | P2 | D |

### Data: Data Graphics

The Data bar graphic and Text callout graphic rows include the field-bound gauge and pointed tag in standard ODG markup. See the [reader evidence](parity-evidence.md#windows-reader-checks-on-026-drawings).

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Choose fields shown as graphics | P1 | P |
| Data | Data graphic scope by selection | P1 | D |
| Data | Graphics applied on import | P1 | D |
| Data | Data bar graphic | P1 | D |
| Data | Data bar label and value settings | P2 | D |
| Data | Icon set graphic | P1 | D |
| Data | Text callout graphic | P1 | D |
| Data | Color by value | P1 | D |
| Data | Position graphics on many shapes | P2 | P |
| Data | Move one graphic by its handle | P2 | M |
| Data | Data graphic legend | P1 | P |
| Data | Build and edit a data graphic | P2 | D |
| Data | Remove a data graphic | P1 | D |
| Data | Apply a graphic after linking | P2 | D |
| Data | SmartSpace on the Data tab | P2 | M |

### Data: Data Visualizer

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Data Visualizer templates | P2 | M |
| Data | Excel data template from the preview | P2 | M |
| Data | Build a diagram from a table | P2 | M |
| Data | Map functions and phases | P2 | M |
| Data | Map process step columns | P2 | M |
| Data | Map values to shapes | P2 | M |
| Data | Connect steps from data | P2 | M |
| Data | Extra columns become shape data | P2 | M |
| Data | Refresh a diagram from its table | P2 | M |
| Data | Write a diagram back to its table | P2 | M |
| Data | Relink a diagram's workbook | P2 | M |
| Data | Open a diagram's workbook | P2 | M |
| Data | Data Visualizer layouts | P2 | M |
| Data | Export a template package | P2 | M |
| Data | Install a template package | P2 | M |

### Data: Shape reports

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Run a report on shape data | P2 | P |
| Data | Supplied report definitions | P2 | M |
| Data | Report to a web page or XML file | P2 | M |
| Data | Report to an Excel worksheet | P2 | M |
| Data | Report as a shape on the drawing | P2 | P |
| Data | Define a report's scope | P2 | M |
| Data | Choose report columns | P2 | M |
| Data | Report subtotals and grouping | P2 | M |
| Data | Report sort and column order | P2 | M |
| Data | Save a report definition | P2 | M |

### Data: Database export

| Area | Feature | Priority | Status |
|---|---|---|---|
| Data | Export shape data to a database table | P2 | M |
| Data | Choose cells for database export | P2 | M |
| Data | Repeat a database export | P2 | M |
| Data | ODBC retry and monitor settings | P2 | M |
| Data | Link a shape to a database | P2 | M |

### Process: Checking a diagram

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | Check a diagram against its rules | P1 | D |
| Process | Issues window | P1 | D |
| Process | Rule sets shipped with templates | P1 | P |
| Process | Choose which rule sets are active | P2 | D |
| Process | Import rules into a drawing | P2 | P |
| Process | Ignore one issue | P2 | D |
| Process | Ignore a rule | P2 | D |
| Process | Show ignored issues | P2 | D |
| Process | Stop ignoring an issue or rule | P2 | D |
| Process | Go to a shape from an issue | P2 | D |
| Process | Arrange the Issues window | P2 | D |
| Process | Issues saved with the drawing | P2 | D |
| Process | Write custom validation rules | P2 | P |

### Process: Subprocesses

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | New subprocess page for a shape | P1 | M |
| Process | Move shapes out into a subprocess | P1 | M |
| Process | Subprocess page keeps swimlanes | P2 | M |
| Process | Link a shape to an existing subprocess | P1 | M |

### Process: SharePoint workflows

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | Export a SharePoint workflow | P2 | M |
| Process | Import a SharePoint workflow | P2 | M |
| Process | SharePoint workflow rule set | P2 | M |
| Process | Create a workflow from a stage view | P2 | M |
| Process | Create a workflow diagram from the Process tab | P2 | M |
| Process | Process repository on SharePoint | P2 | M |
| Process | Import a cloud flow as a BPMN diagram | P2 | M |

### Process: Documenting a process in Word

| Area | Feature | Priority | Status |
|---|---|---|---|
| Process | Export a page to a Word document | P2 | M |
| Process | Pick and order Word snippets | P2 | M |
| Process | Word export property options | P2 | M |
| Process | Word export shape options | P2 | M |

### Automation: Macros

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Record a macro | P2 | M |
| Automation | Pause and resume a recording | P2 | M |
| Automation | List and run macros | P2 | M |
| Automation | Macro shortcut key | P2 | M |
| Automation | Run a VBA project | P2 | M |
| Automation | Visual Basic editor | P2 | M |
| Automation | Keep a VBA project on save | P2 | D |
| Automation | Remove a VBA project from a drawing | P2 | P |

### Automation: Security

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Macro security settings | P2 | M |
| Automation | Trusted publishers and locations | P2 | M |
| Automation | Add-in trust settings | P2 | M |
| Automation | External app link settings | P2 | M |

### Automation: Add-ons and add-ins

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Run a bundled add-on | P2 | M |
| Automation | COM add-ins | P2 | M |
| Automation | Add-ins tab for older menus | P2 | M |
| Automation | Custom ribbon from a solution | P2 | M |

### Automation: Object model

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Program access to documents, pages and shapes | P2 | P |
| Automation | Run a command by id | P2 | D |
| Automation | Events a program can subscribe to | P2 | M |
| Automation | Events stored in a document | P2 | M |
| Automation | Data connections through the object model | P2 | M |
| Automation | Embed the drawing surface in another program | P2 | M |

### Automation: Developer tools

| Area | Feature | Priority | Status |
|---|---|---|---|
| Automation | Show the Developer tab | P2 | P |
| Automation | Controls on a drawing | P2 | M |
| Automation | Design mode for controls | P2 | M |
| Automation | Event Monitor tool | P2 | M |
| Automation | Persistent Events tool | P2 | M |
| Automation | Print ShapeSheet tool | P2 | M |
| Automation | Stencil window explorer | P2 | M |
| Automation | Drawing Page on the Stencil tab | P2 | M |
| Automation | Developer Reference | P2 | M |
| Automation | Master shortcut on a stencil | P2 | M |

### Review: Comments

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Add a comment to a shape or page | P1 | D |
| Review | Comment stays with its shape | P1 | D |
| Review | Comment markers on the page | P1 | D |
| Review | Show or hide comment markers | P2 | D |
| Review | Comments Pane | P1 | D |
| Review | Reply to a comment | P1 | D |
| Review | Edit a comment | P1 | D |
| Review | Delete a comment | P1 | D |
| Review | Step through comments | P2 | D |
| Review | Comments are not printed | P2 | D |

### Review: Track Markup

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Track Markup on and off | P2 | M |
| Review | Markup overlay per reviewer | P2 | M |
| Review | Overlay colour overrides formatting | P2 | M |
| Review | Reviewing pane | P2 | M |
| Review | Show or hide overlays | P2 | M |
| Review | Step through markup | P2 | M |
| Review | Delete markup | P2 | M |

### Review: Ink

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Draw with a pen on the canvas | P2 | M |
| Review | Group strokes into ink shapes | P2 | M |
| Review | Ink shapes behave as shapes | P2 | M |
| Review | Pen colour and thickness | P2 | M |
| Review | Stroke eraser | P2 | M |
| Review | Pressure-sensitive ink | P2 | M |
| Review | Highlighter pen | P2 | M |
| Review | Draw with touch | P2 | M |
| Review | Convert ink to geometry | P2 | M |
| Review | Convert ink to text | P2 | M |

### Review: Presenting

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Presentation mode | P1 | P |
| Review | Move between pages while presenting | P1 | P |
| Review | Page menu while presenting | P2 | P |
| Review | Legacy Mode | P2 | M |
| Review | Slide snippets for PowerPoint | P2 | M |
| Review | Export snippets to a slide deck | P2 | M |

### Review: Accessibility

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Accessibility Checker | P1 | D |
| Review | Alt text on shapes and pictures | P1 | D |
| Review | Alt text on masters | P2 | P |
| Review | Alt text on pages | P2 | D |
| Review | Diagram Navigation pane | P1 | M |
| Review | Screen reader reads shapes in order | P1 | M |
| Review | Move between pages with a reader | P2 | M |
| Review | High contrast support | P2 | M |
| Review | Tagged PDF output | P2 | M |

### Review: Spelling and language

| Area | Feature | Priority | Status |
|---|---|---|---|
| Review | Check spelling across a drawing | P1 | M |
| Review | Spelling actions | P1 | M |
| Review | Settings for the spelling check | P2 | M |
| Review | Check spelling as you type | P2 | M |
| Review | AutoCorrect | P2 | M |
| Review | Thesaurus | P2 | M |
| Review | Research pane | P2 | M |
| Review | Insights pane | P2 | M |
| Review | Translate text | P2 | M |
| Review | Language of shape text | P2 | P |
| Review | Language preferences | P2 | M |
| Review | Regional text options | P2 | M |
| Review | Horizontal in vertical text | P2 | M |
| Review | Reconvert East Asian text | P2 | M |

The [starter UI translations](localization-parity.md) cover the ribbon tab row in Danish, French, German, Italian, Spanish and Swedish, selected by a display-language setting read from the profile. They do not add the Review language preferences UI, change the language of shape text or translate document text, so those rows keep their scores.

### Backstage: Open, save and close

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open a drawing | P0 | D |
| Backstage | Recent drawings list | P1 | P |
| Backstage | Start screen | P1 | P |
| Backstage | Save a drawing | P0 | D |
| Backstage | Save As another name or location | P0 | D |
| Backstage | Save a Copy | P2 | M |
| Backstage | Save workspace with the file | P2 | M |
| Backstage | Default save format | P2 | M |
| Backstage | Close a drawing | P1 | M |
| Backstage | Exit the app | P1 | D |
| Backstage | Default working folders | P2 | M |
| Backstage | Warnings about bad XML in files | P2 | M |
| Backstage | Protected view and security bars | P2 | M |

### Backstage: Recovery

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | AutoRecover on an interval | P1 | P |
| Backstage | Keep the last version when closing unsaved | P1 | M |
| Backstage | Reopen after a crash | P1 | P |

### Backstage: Earlier versions

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open and edit older binary and XML formats | P1 | M |
| Backstage | Compatibility Mode | P2 | M |
| Backstage | Convert to the current format | P2 | M |
| Backstage | Save in the older format | P2 | M |
| Backstage | Compatibility Checker | P2 | M |

### Backstage: File information

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | File properties | P1 | P |
| Backstage | Preview picture in the file | P2 | M |
| Backstage | Reduce file size | P2 | M |
| Backstage | Remove personal information | P2 | M |
| Backstage | Remove external data from a file | P2 | M |
| Backstage | Info view notices | P2 | M |
| Backstage | Fix-it hub on the Open view | P2 | M |

### Backstage: Export

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Export a page or selection to a graphic | P1 | P |
| Backstage | Export to PDF | P1 | P |
| Backstage | PDF page range and options | P1 | M |
| Backstage | Export to XPS | P2 | M |
| Backstage | Export to PNG | P1 | P |
| Backstage | Export to JPG | P1 | M |
| Backstage | Export to TIFF | P2 | M |
| Backstage | Export to GIF | P2 | M |
| Backstage | Export to BMP | P2 | M |
| Backstage | Export to EMF or WMF | P2 | M |
| Backstage | Export to SVG | P1 | P |
| Backstage | Include or leave out the drawing's data in SVG | P2 | M |
| Backstage | Raster export resolution and size | P1 | P |
| Backstage | Raster export rotation and flip | P2 | M |
| Backstage | Raster export settings last for the session | P2 | M |
| Backstage | Save as a web page | P2 | P |
| Backstage | Web page navigation controls | P2 | P |
| Backstage | Web page output format | P2 | P |

### Backstage: CAD drawings

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open a DWG or DXF as a drawing | P2 | M |
| Backstage | Set a CAD drawing's scale on import | P2 | M |
| Backstage | Change a CAD drawing's scale | P2 | M |
| Backstage | CAD drawing locked on the page | P2 | M |
| Backstage | Crop a CAD drawing | P2 | M |
| Backstage | Show or hide CAD layers | P2 | M |
| Backstage | Change CAD layer colour and weight | P2 | M |
| Backstage | Convert a CAD drawing to shapes | P2 | M |
| Backstage | Convert many CAD drawings | P2 | M |
| Backstage | Save as DWG or DXF | P2 | M |

### Backstage: Other files and programs

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Open a picture as a new drawing | P2 | P |
| Backstage | Paste a drawing into another document | P2 | M |
| Backstage | Link a drawing into another document | P2 | M |
| Backstage | Edit links to other files | P2 | M |

### Backstage: Settings

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | User name and initials | P2 | M |
| Backstage | Enable Automation Events | P2 | M |
| Backstage | Default units for text, angle and duration | P2 | M |
| Backstage | Freeform tool precision and smoothing | P2 | M |
| Backstage | Delete connectors with their shape | P2 | P |
| Backstage | More shape handles on hover | P2 | M |
| Backstage | Animated transitions | P2 | M |
| Backstage | Center selection on zoom | P2 | M |
| Backstage | Enter key in shape text | P2 | P |
| Backstage | Stencil name wrapping | P2 | M |
| Backstage | Window background colours | P2 | M |
| Backstage | Office theme for the app | P2 | P |

### Backstage: Ribbon and status bar

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Ribbon with tabs and groups | P0 | D |
| Backstage | Contextual tabs | P1 | M |
| Backstage | Collapse the ribbon | P1 | D |
| Backstage | Key Tips on the ribbon | P1 | P |
| Backstage | Customize the ribbon | P2 | M |
| Backstage | Quick Access Toolbar | P1 | P |
| Backstage | Search for a command | P1 | D |
| Backstage | Status bar | P1 | D |
| Backstage | High DPI display support | P1 | D |
| Backstage | Touch mode for the ribbon | P2 | M |
| Backstage | Back and forward after a link | P2 | M |

### Backstage: Account and help

| Area | Feature | Priority | Status |
|---|---|---|---|
| Backstage | Sign in and switch accounts | P2 | M |
| Backstage | About the app | P2 | P |
| Backstage | Product updates | P2 | M |
| Backstage | Help pane | P1 | D |
| Backstage | Feedback command | P2 | D |
| Backstage | Training and what's new links | P2 | D |
| Backstage | Privacy settings | P2 | M |

### Cloud: Files in the cloud

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | Save a drawing to OneDrive or SharePoint | P2 | M |
| Cloud | Open a drawing from the cloud | P2 | M |
| Cloud | Add a cloud place | P2 | M |
| Cloud | Files others have shared | P2 | M |
| Cloud | View a prior version | P2 | M |
| Cloud | Restore a prior version | P2 | M |
| Cloud | Check a drawing out and in | P2 | M |
| Cloud | Server file states and cached copies | P2 | M |

### Cloud: Working with other people

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | Co-author a drawing | P2 | M |
| Cloud | See who else is in a drawing | P2 | M |
| Cloud | Merge changes on save | P2 | M |
| Cloud | Stop a document being co-authored | P2 | M |
| Cloud | Share with people | P2 | M |
| Cloud | Send a drawing by email | P2 | M |

### Cloud: Protection

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | Restrict access with Information Rights Management | P2 | M |

### Cloud: Other Microsoft services

| Area | Feature | Priority | Status |
|---|---|---|---|
| Cloud | A diagram in a Power BI report | P2 | M |
| Cloud | Diagrams in Microsoft Teams | P2 | M |
| Cloud | Embed a diagram in a web page | P2 | M |
| Cloud | A JavaScript API | P2 | M |
| Cloud | Move between the desktop and web apps | P2 | M |
| Cloud | Team document discovery through Delve | P2 | M |
| Cloud | Publish to a web viewer | P2 | M |

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-14 | minor | (the owner's answer Q3 (a), 2026-12-14): Open a picture as a new drawing moves from M to P: an `.svg` or `.svgz` file opens as a new drawing holding it as one picture (of 2026-12-05); the other picture and vector types do not; the summary is counted again by `cargo xtask parity` |
| 2026-12-13 | trivial | Measure tool shapes from P to D: its length follows a glued shape that moves (gap F242 fixed) |
| 2026-12-13 | minor | Six rows read again with the built command line and their tests: Apply a theme to one page or all, Zoom and pan by Ctrl+Shift, Move, resize and format a picture and Swimlane orientation from P to D; Measure tool shapes (its length goes stale when a glued shape moves, gap F242) and Move connector text along the line (no handle on DiaCraft's own connectors) from M to P |
| 2026-12-13 | minor | The 34 template rows still scored M although their templates and stencils ship (since 0.2.6) are read against their grades: 17 to D and 17 to P, each with an evidence line that names what is missing. Browse templates by category from D to P: no arrows step from one template's detail to the next |
| 2026-12-13 | minor | The rows 0.2.7 changed read again against their grades. From P to D, since the part each lacked is built: Create and delete guides, Pencil tool, Edit vertices, Theme variants, Link rules between rows and shapes, Data graphic scope by selection, Graphics applied on import, Data bar graphic, Data bar label and value settings, Icon set graphic, Text callout graphic, Color by value, Build and edit a data graphic and Help pane. Live preview from galleries from M to P (the Design tab's galleries preview). Drag shapes to another page tab from P to M: the reference app's drop there only goes to the page, so DiaCraft's move is its own addition and no parity (the owner's ruling) |
| 2026-12-12 | trivial | Merge of `33645d74d`: the summary counted again from both sides' rows (`cargo xtask parity`): P1 has 150 done, 103 partial and 43 missing, Document is 75%, and the weighted breadth is 53% (gaps F9 and the target summary say the same) |
| 2026-12-12 | minor | The P1 row for printed headers and footers moves from M to D |
| 2026-12-12 | minor | File > Info edits summary fields in place and supported custom fields in a dialog. |
| 2026-12-12 | trivial | Merge of `3f2261d43`: the summary is counted again from both sides' rows (`cargo xtask parity`): P1 has 149 done, 102 partial and 45 missing (68%), and Document is at 74% |
| 2026-12-12 | trivial | Merge of `b7882ba01`: the summary is counted again from both sides' rows (`cargo xtask parity`): P1 has 148 done, 102 partial and 46 missing, and the weighted breadth is 53% |
| 2026-12-12 | minor | Drag shapes to another page tab moves from M to P: shapes dropped on a page tab move there, or are copied with Ctrl, and keep their place on paper; embedded objects, ink and pictures whose image the drawing does not hold are refused; the summary is counted again by `cargo xtask parity`: P1 has 146 done, 100 partial and 50 missing, and Document goes from 72% to 73% |
| 2026-12-12 | trivial | Merge of `b7882ba01`: the summary counted again from the rows (`cargo xtask parity`): P1 has 149 done, 101 partial and 46 missing, and the weighted breadth is 53% (gaps F9 and the roadmap say the same) |
| 2026-12-12 | minor | Search for a template moves to D: File, New and the registry search the same local catalogue |
| 2026-12-12 | minor | Adds desktop recovery snapshots and reopening; the browser is unchanged. |
| 2026-12-12 | minor | The two rows that the desktop recovery moved from M to P stay P with the setting on the Save page of File, Options (a check box and 1 to 120 minutes); P1 has 146 done, 101 partial and 49 missing, Backstage is 32%; Keep the last version when closing unsaved is not built |
| 2026-12-12 | minor | The localization note names the six partial ribbon translations; no score changes |
| 2026-12-12 | minor | The Review language rows distinguish the display-language setting from language and proofing controls; no score changes |
| 2026-12-12 | minor | ScreenTip on a shape moves from M to D with the dialog, the hover tip and the round trips of the Comment cell |
| 2026-12-12 | minor | 0.2.7's data rows scored against what is built: Import an Excel workbook through the wizard, Quick Import of a workbook, Import a delimited text file and Choose a worksheet or range to import move from P to D; Key column for matching rows, Several data sources in one drawing, External Data window, Rename, Reorder and Hide a data column, Link a row to a shape by hand, Linked columns become shape data, Link many rows by matching values, Create shapes from rows, Find the shape or row at the other end of a link, Unlink rows and shapes, Refresh linked data, Refresh on a schedule, Offer refresh when a drawing opens, Link new rows after a refresh, Resolve a deleted-row conflict, Resolve a duplicate-key conflict and Apply a graphic after linking move from M to D; Link rules between rows and shapes, Graphics applied on import and Position graphics on many shapes from M to P; Bevel and 3-D rotation from M to P; the summary is 52% weighted (P0 99%, P1 66%, P2 27%), as `cargo xtask parity` writes it |
| 2026-12-11 | trivial | The summary is counted again from the rows (`cargo xtask parity`): P1 has 138 done, 98 partial and 60 missing, as the row moved from M to P |
| 2026-12-11 | minor | Data graphic legend moves from M to P (Insert Legend builds a legend of the page's data graphics, with the entries the census read) |
| 2026-12-11 | trivial | Merge of with the integration's rows: P1 has 138 done, 96 partial and 62 missing, P2 84 done, 135 partial and 407 missing, and the weighted breadth stays 50% (gaps F9 says the same) |
| 2026-12-11 | minor | Choose fields shown as graphics is scored partial (M to P): the Data Graphic Fields pane lists the data sets' columns and the Shape Data fields with check boxes; P1 has 138 done, 97 partial and 61 missing; the summary also counts the P2 rows as they stand, 84 done and 407 missing, where it still said 83 and 408 |
| 2026-12-11 | trivial | Merge of with the integration's rows: P1 has 138 done, 96 partial and 62 missing, P2 83 done, 135 partial and 408 missing, and the weighted breadth stays 50% (gaps F9 says the same) |
| 2026-12-11 | minor | Import an Excel workbook through the wizard, Quick Import of a workbook, Import a delimited text file, Choose a worksheet or range to import and Choose columns and rows to import move from M to P (Quick Import and Custom Import on the Data tab; data sets are not saved yet) |
| 2026-12-11 | trivial | Merge of `5307a7d61`: with both sides' rows P2 has 84 done, 131 partial and 411 missing, and the weighted breadth is 50% |
| 2026-12-11 | minor | Guide points moves from M to D (made from the rulers' corner, snapped to, selected by Select by Type, moved and deleted); P2 goes from 83 done to 84 and Document from 71% to 72% |
| 2026-12-11 | minor | Data bar label and value settings and Icon set graphic move from M to P: a data graphic of the drawing's draws Progress bar with its label and value settings, and the 14 built icon sets, picked by rules, by commands. Text callout graphic stays P with the Text callout style drawn. The window does not offer them yet |
| 2026-12-11 | minor | Shape data sets moves from P to D (the Shape Data Sets window and the Add Shape Data Set dialog); Apply a data set to shapes stays P, its stencil target not built |
| 2026-12-10 | minor | No score changes: shape data sets are now read from and written to VSDX and `.odg` files; Shape data sets and Apply a data set to shapes stay P until their window is built |
| 2026-12-10 | minor | Shape data sets and Apply a data set to shapes move from M to P: both work as commands and are kept in `.diacraft`; the window and VSDX and `.odg` files are not built |
| 2026-12-10 | minor | Color by value and Build and edit a data graphic move from M to P: a data graphic of the drawing's is applied to shapes by commands (`data_graphic.apply {graphic}`), which turns each shape into a group of its items and colours it by value, and an edit redraws every shape that uses it. The window does not offer it yet |
| 2026-12-10 | minor | Remove a theme moves from P to D (Remove Theme, in the Quick Styles menu, takes the theme off the shapes selected, beside No Theme for a whole page) |
| 2026-12-10 | minor | Rotate or flip a whole diagram (P2) moves from M to D (Home, Position, Rotate Diagram turns the shapes that connectors join); P2 is 82 done and 416 missing, Shapes stays 70% and the headline 49% weighted |
| 2026-12-09 | minor | The note on Open a stencil from More Shapes says the menu stays open after a choice and marks the folders that hold an open stencil; no score changes |
| 2026-12-09 | minor | Edit vertices moves from M to P: with the Pencil on and one shape selected the window shows the vertices and the middle of each segment, and a drag, Ctrl+click, Delete, a bend of the round mark, the eccentricity handles of an elliptical arc, Tab, the arrows and Insert edit the path, one undo step each (the reference's own formulas, end-vertex drag, marks of a Freeform curve and an ellipse, protection words and keys are not yet measured) |
| 2026-12-09 | minor | Compare two versions of an org chart moves from M to P (Org Chart, Organization Data, Compare lists the positions added and removed and the names, titles, data, managers and kinds that changed; the report types wait for census ask) |
| 2026-12-09 | minor | Stop a theme reaching a shape moves from P to D (Allow Themes, cleared in the Quick Styles menu, keeps the shapes selected as they are: six locks and seven theme numbers, one undo step; Remove Theme waits) |
| 2026-12-09 | minor | Save as a web page, Web page navigation controls and Web page output format are scored P (one self-contained file of inline SVG, written by `file.export` and `diacraft-cli export`, with a card in the window); the reports, the older picture formats and the reference's old-browser controls stay open; on the merged tree (2026-12-10) P2 is 125 partial and 22%, Backstage 31% |
| 2026-12-09 | minor | Entity height follows its attributes moves from P to D (Crow's Foot's entities are lists of attribute shapes that grow as attributes are dropped on them or typed) |
| 2026-12-08 | minor | Sample diagrams for the common kinds moves from M to D (five sample diagrams under File, New) |
| 2026-12-08 | minor | Search for a command moves from M to D |
| 2026-12-08 | minor | Feedback command and Training and what's new links move from M to D |
| 2026-12-08 | minor | Help pane is partial |
| 2026-12-08 | minor | Add to and remove from a group (P1) moves from M to D; the headline stays 47% weighted |
| 2026-12-08 | minor | Belt drawing with tangent shapes moves from M to D (the tangent masters' radius handles and connection points, Arc tangents' belt, and the Rounded rectangle's roundness handle) |
| 2026-12-08 | minor | Custom theme colours moves from P to D (the New Theme Colors dialog and the Colors menu's Custom heading); P2 is 66 done and 124 partial |
| 2026-12-08 | minor | Apply theme to new shapes, Swap a theme's effects and Swap a theme's connector style move from P to D (the window's menus and check item); Theme embellishment and Theme variants stay P |
| 2026-12-08 | minor | Reflection moves from M to P: the command writes it and the page draws it |
| 2026-12-08 | minor | Theme embellishment moves from M to P (a command, no menu yet); Apply theme to new shapes stays P (a setting and a command, no check item yet); P2 is 124 partial and 437 missing, Styling is 72% and the headline stays 47% (measured) |
| 2026-12-08 | minor | Hand-drawn themes and sketch effect moves from M to P: a shape whose sketch cells are on is drawn by hand; there is no command, menu, theme gallery entry or handwriting font yet; P2 is 124 partial and 437 missing and Styling is 72%; the headline stays 47% weighted |
| 2026-12-08 | minor | Custom theme colours moves from M to P (commands and files, no window menu); P2 is 123 partial and 438 missing and Styling is 71%; the headline stays 47% weighted |
| 2026-12-08 | minor | Glow and Soft edges move from M to P: the commands write them and the page draws them; the window has no control yet |
| 2026-12-07 | minor | Swap a theme's effects and Swap a theme's connector style move from M to P (commands, no menu yet); Styling is 69% and the headline stays 47% (measured) |
| 2026-12-07 | minor | Key Tips on the ribbon moves from M to P (the first level and the Home tab); the headline stays 47% weighted and P1 60% (measured) |
| 2026-12-07 | minor | Last reviewed on 2026-12-06, the day of the last score move; no score changes |
| 2026-12-07 | minor | Record scene import review regressions without changing inventory scores |
| 2026-12-07 | minor | Record scene import review-loop safety and editing regressions |
| 2026-12-06 | minor | Connector to connector stays P; the window takes a line the Line tool drew as a target of a place too; no score changes |
| 2026-12-06 | minor | Connector to connector moves from M to P (an end let go on another connector's line glues to a connection point added there, in the engine, the commands, the window and the `.diacraft`, VSDX, `.drawio` and `.odg` files; the reference's own gesture waits for census), so the headline breadth is 47% weighted (P0 99%, P1 60%, P2 20%; measured: `cargo xtask parity`) |
| 2026-12-06 | minor | The note on the Common diagram formats row says diagrams inside SVG and PNG images are tracked there too; no score changes |
| 2026-12-06 | minor | Record editable scene JSON import and its disclosed limitations without changing reference-inventory scores |
| 2026-12-05 | minor | Convert to Group moves from M to P (an SVG picture is converted; metafiles, bitmaps, objects and plain shapes are not) |
| 2026-12-04 | trivial | Follow a hyperlink stays D; on Linux the browser is handed an activation token; no score moves |
| 2026-12-04 | minor | The note on the Common diagram formats row says draw.io files are saved and exported too; no score changes |
| 2026-12-03 | minor | UML class members and fields stays P (a Class, Interface or Enumeration is a list whose drop makes Member, Separator, Member; the reception compartment and the database entities' lists are not built), and the summary is unchanged |
| 2026-12-03 | minor | Backstage, Start screen moves from M to P with Show New screen on launch; the summary is `cargo xtask parity`'s |
| 2026-12-03 | minor | Follow a hyperlink stays D; the desktop app opens web and mail addresses now (`parity-evidence.md` has the evidence); no score moves |
| 2026-12-02 | minor | Adds move-back coverage for hand-edited connector text. |
| 2026-12-02 | minor | Records pointer-event coverage for native connector labels at their original size. |
| 2026-12-02 | minor | Adds the native Text Block gesture controls to Text on a connector. |
| 2026-12-12 | minor | The P1 row for resizing a page by dragging its edge moves from M to D |
| 2026-12-02 | minor | Recorded the ODG shape-colour reopen and external edit control. |
| 2026-12-02 | minor | Add the save, refusal and run-colour lookup evidence. |
| 2026-12-02 | minor | Added the retained-bend VSDX export measurement and the bounded formula-selection proof to the reroute evidence. |
| 2026-12-02 | minor | Added the VSDX angle controls to the automatic reroute evidence. |
| 2026-12-02 | minor | Adds the ODG endpoint and glue control. |
| 2026-12-02 | minor | Adds evidence that the same More Shapes entry opens, closes and reopens a stencil. |
| 2026-12-02 | minor | Adds the measured horizontal offset of an editable connector label to the ODG export evidence. |
| 2026-12-02 | minor | Added import evidence for draw.io label placement and the page-level ODG connector label direction. |
| 2026-12-02 | minor | Adds explicit plain child label rotation to the draw.io import evidence. |
| 2026-12-02 | minor | Points to the format row for the draw.io connector label orientation fix. |
| 2026-11-30 | minor | The summary is made again on the merged tree once moves Print range to D (`cargo xtask parity`: 46% weighted, P1 60%, P2 20%; Document 71%) |
| 2026-11-30 | minor | The summary is made again on the merged tree once Presentation Mode meets the 0.2.6 stencil, clipboard, protection and text rows (`cargo xtask parity`: 46% weighted, P1 58%, P2 20%) |
| 2026-11-30 | minor | The organization chart rows say Change Style keeps each position's centre in an Apply Style step and, with Apply Automatic Layouts to Shape Styles checked, lays the chart out in a second step; no status moves |
| 2026-11-30 | minor | The Azure and AWS Diagrams template rows move from M to P (the eighteen generic cloud stencils name no provider) |
| 2026-11-30 | minor | Kubernetes shapes moves from M to D (Icons for Kubernetes ships its 40 masters, drawn from the open Kubernetes icon set); the summary is `cargo xtask parity`'s |
| 2026-11-30 | minor | Connectors, Connector splits when a shape drops on it moves from M to P (a drop or a move of one 2-D shape splits the connector; the page, the shape and the connector each turn it off) |
| 2026-11-30 | minor | Infographic, sticky note and icon stencils moves from P to D (the four Infographics stencils ship beside Sticky Notes and the Icons stencils; their gaps are F191 to F195); the summary is `cargo xtask parity`'s |
| 2026-11-30 | minor | Infographic, sticky note and icon stencils moves from M to P (the seven Icons stencils ship; infographics and sticky notes do not); the summary is `cargo xtask parity`'s |
| 2026-11-30 | minor | The thirteen wireframe stencils (Dialogs, Toolbars, Controls and the ten Wireframe stencils): Wireframe control states from M to D; Wireframe containers fill from their items from M to P (a dropped bar or list fills with its items; an item dropped later does not join it, gap F171). The three Wireframe templates stay M until the icon and cursor stencils they open ship |
| 2026-11-30 | minor | Duct shapes resize by data and join by size and Duct size label move from M to P (the building services stencils) |
| 2026-11-30 | minor | No grade moves. The Borders and Titles gallery now has the date and page-number area (a footer, with Hide Footer) and stays P because a new page takes no border by itself; the Backgrounds gallery stays P (no Background Color sub-menu); Data graphic legend stays M: the legend's six parts are built (the hidden `data-legend` stencil) and no Insert Legend builds a legend of them |
| 2026-11-30 | minor | Shapes, Shape protection locks moves from M to P (the Protection dialog and `shape.protect`); the summary is `cargo xtask parity`'s |
| 2026-11-30 | minor | Delta 3: the organization chart rows say Change Style is the families' gallery, which works on a page with no position and opens the family's stencil; no status moves |
| 2026-11-30 | minor | The organization chart rows say the window selects a group position first and its member second and serves the position either way; no status moves |
| 2026-11-30 | minor | The organization chart rows say a position may be a group that the commands, the picture, the styles and the wizard work on; no status moves |
| 2026-11-30 | minor | Diagram kinds, the Basic Electrical, Circuits and Logic, Industrial Control Systems and Systems templates move from M to P: their twenty electrical stencils ship (630 masters, `docs/editing-commands.md`, "The electrical engineering stencils"); the menu effects, the other forms and most US sizes are `docs/gaps.md` F151 to F155 |
| 2026-11-30 | minor | Diagram kinds, the Fluid Power, Part and Assembly Drawing, P&ID and Process Flow Diagram templates, feature control frames, welding symbols, a valve splitting a pipeline and component tags from M to P (the sixteen mechanical and process engineering stencils, `docs/editing-commands.md`) |
| 2026-11-30 | minor | Dimension shapes goes from M to P (the dimensioning stencils' dimensions measure themselves in the page's or their own units; F161) |
| 2026-11-30 | minor | Fit page to drawing moves from M to D (Design, Size, Fit to Drawing and Page Setup's Size to fit drawing contents, `page.fit_to_drawing`; owner ruling 2026-11-30) |
| 2026-11-30 | minor | Page size independent of printer paper moves from P to D (Page Setup's Same as printer paper size and its Preview; owner ruling 2026-11-30) |
| 2026-11-30 | minor | Measurement units per page moves from M to D (Page Properties' list of twenty units, `page.units`) |
| 2026-11-29 | minor | Diagram kinds, Walls glue and clean up at intersections, Doors and windows fit into walls, Wall fixtures glue to walls, Dimension a wall and type its size and Space shape auto-size move from M to P: straight walls join and hold openings, fixtures and dimensions, spaces size to their room (the summary is `cargo xtask parity`'s, rerun on the merged tree) |
| 2026-11-29 | minor | Change a position's type and Team frame and dotted-line reports move from M to D; Org chart families of position shapes is a new row, D (the summary is `cargo xtask parity`'s, rerun on the merged tree) |
| 2026-11-29 | minor | Data, Run a report on shape data and Report as a shape on the drawing move from M to P (the summary is `cargo xtask parity`'s, rerun on the merged tree) |
| 2026-11-29 | minor | The process-method templates (Audit, EPC, Fault Tree, Six Sigma, House of Quality, TQM, Value Stream Map, Cause and Effect) and the drill-down template move from M to P: their stencils ship (243 masters); their starter content and the drill-down wizard do not |
| 2026-11-29 | minor | Diagram kinds, the COM and OLE, Enterprise Application, Program Structure and Conceptual Web Site templates move from M to P: their stencils ship (159 masters in six stencils); Generate a web site map stays M |
| 2026-11-29 | minor | Custom fill, line and line-end patterns goes from M to P (fill and line patterns drawn from their masters, `shape.format`'s pattern masters, the pane's lists) |
| 2026-11-29 | minor | UML connector type and multiplicity and Yourdon-Coad notation shapes move from M to P (a line's kind switches from its menu, its multiplicity labels are not drawn; the Yourdon and Coad Notation stencil is built); the templates of the new UML and database stencils are not listed yet |
| 2026-11-29 | minor | The nine Business figure stencils (Brainstorming, Legend, Business Frameworks, Sticky Notes, Charting, Marketing, Cycle, Matrix, Pyramid): Association line and Pie chart shape move from M to D; Add main topic, subtopic and peer, the bar graph, 3-D bar graph, line graph, pie slice, axis, circle-spoke, market analysis, matrix, pyramid and Venn shape rows, and Business Matrix, Cycle, Pyramid and the sticky note stencils from M to P |
| 2026-11-29 | minor | The Schedule rows move: the calendars of each kind, the day marks, the thumbnail month, the timeline's bar, milestones, intervals and forms, the Gantt chart's timescale, tasks, milestones, dependencies and navigation, and the PERT summary shape to D; the four templates, appointments, events, the timeline's formats, captions, markers, expanded and synchronised forms, and the Gantt chart's indent, percent complete, columns, working time and frame to P |
| 2026-11-29 | minor | Network backbone with built-in connectors, Legend shape, Rack units on the rack shape, Equipment glues into a rack and LDAP Directory template move from M to P (the classic Network stencils are built: the arms glue to a device, the legend counts nothing, the rack's units are ticks, the equipment glues by its lower corners, and the LDAP template is listed with its stencil) |
| 2026-11-29 | minor | Shapes, Control handles moves from M to D: the window's yellow handles, their tip and drag, through `shape.controls` and `shape.move_control` |
| 2026-11-29 | minor | Hyperlinks on a shape stays D, with Link now live for several shapes (one link added to each in one undo step; `parity-evidence.md` has the evidence); no score moves |
| 2026-11-29 | minor | Paste as hyperlink moves from M to P (a text shape with one link to the address the clipboard's text is, or to the saved drawing copied shapes came from; what it makes is provisional until the census answers, desktop only) |
| 2026-11-29 | minor | Paste Special moves from M to P (the dialog lists the clipboard's formats and pastes the one chosen; no link, no embedded object, desktop only) |
| 2026-11-29 | minor | Variable grid density, Fixed grid spacing and Ruler subdivisions move from P to D (the Ruler & Grid dialog and `page.ruler_grid` set them); Grid origin and Ruler zero point stay P (no drag moves the zero) |
| 2026-11-29 | minor | Subscript and superscript and Font width scale move from M to D, Tab stops and Text block margins and text background from M to P; the headline is 40% weighted (P1 119 done and 78 partial, P2 46 done and 43 partial) |
| 2026-11-29 | minor | Presentation mode, Move between pages while presenting and Page menu while presenting move from M to P (built on the spec's provisional targets; PQ1 to PQ9 open) |
| 2026-11-29 | minor | The introduction no longer lists Close and reorder stencils among the rows that stay P, since its row is D |
| 2026-11-29 | minor | Recent drawings list stays P: the row's menu (Open, Open a copy, Copy path, Add to and Remove from Favorites, Remove from list, Clear non-favorite items, Delete file to the system's bin), Favorites on Home and the Open page and the Options number are built; the Folders tab, Save As's Recent place and Share are not |
| 2026-11-29 | minor | Recent drawings list M to P (Home's Recent tab and the Open page list what the person opens and saves, a row opens its drawing; the row's menu, favourites and the Options number are) |
| 2026-11-29 | minor | Backgrounds gallery stays P: its Background Color sub-menu is built (the ground of a design takes the colour picked, provisional in its enabling and shared pages); a new page still takes no background by itself |
| 2026-11-29 | minor | Print range moves to D: Print All Pages, Print Current Page, Current View, Print Selection and Custom Print are built in the Print view and in `file.print`, tested against a stand-in printer and read back from the PDFs; `cargo xtask parity` recomputes the summary |
| 2026-11-28 | minor | — The Embellishments stencil adds 23 editable designs on two boards, bringing the family to 41. |
| 2026-11-28 | minor | Records the final Draw results for the four rotated container titles. |
| 2026-11-28 | minor | Recorded the standard text area evidence for Container heading position at its existing grade. |
| 2026-11-28 | minor | The data graphic rows include the standard ODG paths in the evidence for their partial grades. |
| 2026-11-28 | minor | Records partial data-file and field-choice coverage for organization charts. |
| 2026-11-28 | minor | Adds input coverage for the org chart data-file and drill-down rows. Diagram generation is still tracked by their builders. |
| 2026-11-28 | minor | Records page-only creation. The wizard rows retain their scores. |
| 2026-11-28 | minor | Records the unit and category choices in New. |
| 2026-11-28 | minor | Swap a theme's colours moves from M to P (24 colour sets of our own in the Variants gallery's Colors menu): P1 110 missing and 73 partial, 51%; Styling 67% |
| 2026-11-28 | minor | Data graphic scope by selection, Data bar graphic and Text callout graphic move from M to P, and Remove a data graphic from M to D |
| 2026-11-28 | minor | Added round-trip evidence for Text fields at its existing score |
| 2026-11-28 | minor | The Shapes window evidence linked by the checklist now covers the illustrated empty states. The behaviour grade stays D. |
| 2026-11-28 | minor | Insert a selected master by keyboard moves from M to D, and Minimize the Shapes window and Close and reorder stencils from P to D |
| 2026-11-28 | minor | Shape-specific menu commands moves from M to P (a shape's Actions rows are in its right-click menu and the Decision of the Basic Flowchart has three), and the summary is recomputed by `cargo xtask parity` |
| 2026-11-28 | minor | Backgrounds gallery, Borders and Titles gallery and Shared background takes the largest page size move from M to P (24 original backgrounds and 24 borders with titles as editable shapes on a background page, applied from the Design tab; the size follows for design pages only; no Background Color sub-menu, no date or page-number area, and a new page takes no background by itself); the summary is made again by `cargo xtask parity` |
| 2026-11-28 | minor | Zoom and pan by Ctrl+Shift moves from M to P (the magnifier: click in, right click out, through the wheel's presets; a drag to a rectangle and a right drag pans, documented and not observed) |
| 2026-11-27 | minor | Language of shape text moves from M to P (each run's `LangID` and the drawing's `DocLangID` read, kept and written in VSDX, `.diacraft` and `.odg`, and used to shape and measure text; the language setting that marks selected text and the proofing are missing; the summary is recomputed) |
| 2026-11-26 | minor | Offset and Fit Curve move from M to D (`shape.offset` and `shape.fit_curve`, the Operations menu's Offset row and the Draw tab's Fit Curve row; the summary is recomputed) |
| 2026-11-26 | minor | Join and Trim move from M to D (`shape.join` and `shape.trim`, and the Operations menu's rows on the Developer and Draw tabs; the summary is recomputed) |
| 2026-11-26 | minor | Reverse Ends moves from M to D (`connector.reverse_ends`; a row of the connector's right-click menu, of Rotate Shapes and of the Connector button's menu, and Ctrl+Alt+R; one undo step, the glue kept, the path walked the other way, the arrow at the other end); Connectors is 59% (it was 57%) and the headline stays 37% weighted |
| 2026-11-26 | minor | Accessibility Checker, Alt text on shapes and pictures and Alt text on pages move from P to D (the Accessibility pane, the Format Shape pane's Alt Text tab with the shape menu's Edit Alt Text row, and Page Setup's Alt Text tab send the commands); Alt text on masters stays P (no window edits a master's shape); the summary is made again by `cargo xtask parity` |
| 2026-11-26 | minor | The fourth scheduled feature says nineteen Diagram kinds rows are partial since the network, UML, BPMN and database stencils were built (it said all were M but the Gane-Sarson row) |
| 2026-11-26 | minor | Insert a section, Delete a section, Insert a row and Delete a row move from P to D (the window's Sections and Rows groups and its right-click menu send `sheet.add_section`, `sheet.delete_section`, `sheet.add_row` and `sheet.delete_row`), and Edit a long formula in a larger editor (the Edit Formula card, Ctrl+E) and Row commands for shape data, hyperlinks and actions (the Editing group's Shape Data, Link and Shape Action) move from M to D; Sections, rows and cells in a sheet window and Move around a sheet with the keyboard stay P, since the window still puts a section's column titles on a line of their own and Enter and Tab are project rules; the summary is recomputed |
| 2026-11-26 | minor | Round 2: the summary is made again on the merged tree (`cargo xtask parity`: 37% weighted, P1 50%) once are in |
| 2026-11-26 | minor | The summary is made again on the merged tree (`cargo xtask parity`: 37% weighted, P1 49%, P2 9%, Diagram kinds 15%) once the five stencils of the second batch and are in |
| 2026-11-26 | minor | BPMN Diagram template, BPMN shape variants by right-click, BPMN connector types and BPMN refuses non-standard styling move from M to P (the BPMN Shapes stencil and its template ship; variants are Shape Data, the flows' patterns are guarded), and the summary is recomputed by `cargo xtask parity` |
| 2026-11-26 | minor | Accessibility Checker, Alt text on shapes and pictures, Alt text on masters and Alt text on pages move from M to P (the engine reads, sets and checks them: `shape.alt_text`, `page.alt_text`, `master.alt_text` and `review.check_accessibility`; the window does not wire them yet), and the weighted breadth stays 36% (P1 47%, P2 8%) |
| 2026-11-26 | minor | Drop shape resizes to the drawing scale moves from M to D (`shape.drop`, a drop from a stencil file, AutoConnect and the window's drops follow the range of eight of the page's drawing scale); P1 done 109 to 110 and missing 126 to 125, Shapes 62% to 63%, the weighted total stays 36% (P0 99%, P1 47%, P2 8%; measured: `cargo xtask parity`) |
| 2026-11-26 | minor | Scheduled next says the four features are designed and under way (it said none was designed or started) |
| 2026-11-26 | minor | Crow's Foot Database Notation template, Set relationship end symbols, Entity height follows its attributes and Chen's Database Notation template move from M to P (the two stencils and their templates are built; the ends are set by Shape Data and not by a menu, an entity's height follows its text and not rows dropped on it, and the reference app's Attribute, Primary Key Attribute and Primary Key Separator shapes are the compartments' lines) |
| 2026-11-26 | minor | UML Sequence template, Sequence lifelines, Sequence messages, Sequence fragments and Sequence activation and destruction move from M to P (the UML Sequence stencil and the template are built; the foot handle, the right-click switch of a message's route, an operand added by dropping on a fragment, lost and found messages and the starter diagrams are not) |
| 2026-11-26 | minor | Sections, rows and cells in a sheet window and Move around a sheet with the keyboard are P, not the D that gave them (the coordinator's ruling: the reference puts a section's column titles on its header line and the window uses a separate line; Enter and Tab are project rules, R44 being unknown); the summary is recomputed by `cargo xtask parity` |
| 2026-11-26 | minor | Sections, rows and cells in a sheet window, Type a new formula and Empty formula returns to inheriting move to D, and Edit in the cell or the formula bar, Copy a formula between cells, Move around a sheet with the keyboard and Drawing and sheet update together move from M to D (the window edits a cell through `sheet.set_cell`, moves by the keys of the spec and lays a display group out as pairs); the summary is recomputed by `cargo xtask parity` |
| 2026-11-26 | minor | UML Class template, UML class members and fields, UML Use Case template and UML stereotype label on a shape move from M to P (the UML Class and UML Use Case stencils and their two templates are built; members as the rows of a list, the reception compartment, multiplicity at a line's ends, a plain Dependency line in the use case stencil and the Show Stereotype menu are not), and the summary is recomputed by `cargo xtask parity` |
| 2026-11-26 | minor | Default connector type for a page and Line jump size move from P to D, Routing style per page and connector and Page spacing for routing from M to P (the Layout and Routing tab sets them; the router does not read the spacing yet), and the summary is recomputed: P1 46%, P2 8%, Connectors 57% |
| 2026-11-26 | minor | Basic Network Diagram template and Detailed Network Diagram template move from M to P (the network and computers stencils and the template are built; the backbone's connectors, the legend and equipment data from a source are not) |
| 2026-11-26 | minor | The window reads a sheet, so seven ShapeSheet rows move from M to D (Open the sheet of a shape, page or document, Sheet stays on the object it opened with, Show formulas or values, Local and inherited cell colours, Error values in cells, Show or hide sections, Collapse or expand a section) and two to P (Sheets of other objects, Sections, rows and cells in a sheet window); the summary is the tool's |
| 2026-11-26 | minor | Type a new formula and Empty formula returns to inheriting move from M to P (`sheet.set_cell` and `sheet.set_cells` do it in the engine; the window has no formula bar or cell editor yet), and the summary is recomputed by `cargo xtask parity` |
| 2026-11-26 | minor | Insert a section, Delete a section, Insert a row and Delete a row move from M to P (`sheet.add_section`, `sheet.delete_section`, `sheet.add_row` and `sheet.delete_row` do it in the engine, with the rows after an insert numbered again and the formulas that name them following; the window has no Sections or Rows group wired yet), and the summary is recomputed by `cargo xtask parity` |
| 2026-11-25 | minor | A paragraph above the summary names the rows of the four features scheduled next after the 0.3 items, in the order the owner listed them (owner, 2026-11-25); no row's score changes |
| 2026-11-23 | trivial | Sentences reworded so that each reads whole on its own; nothing they say changes |
| 2026-11-23 | minor | The reference product is named only in the format lists ("the reference app" or VSDX elsewhere), and the page keeps to the words of the public tree |
| 2026-11-23 | minor | The Organization Chart template and Re-layout an org chart score D, and Drop a shape on its manager, Org chart layout for a whole chart, Arrange one manager's subordinates and Org chart picture on a shape score P; weighted breadth 34% weighted (P0 99%, P1 45%, P2 6%) beside the swimlane and shape-search rows, Diagram kinds 11% |
| 2026-11-23 | minor | Search for shapes and Quick Shapes move from M to D and Shape search options from M to P (the summary is recomputed by `cargo xtask parity`) |
| 2026-11-23 | minor | Cross-Functional Flowchart template, Insert a swimlane, Swimlane holds its shapes, Swimlane label text and direction and Phase separators move from M to D, and Swimlane orientation and Move and resize swimlanes from M to P (the headline is 33%: P1 43%, Diagram kinds 8%) |
| 2026-11-22 | minor | Apply a theme (a live preview of a theme, a variant and a colour variant while its tile is under the pointer, on a copy of the drawing: no undo step, no unsaved mark, the redo kept), Fill colour (the palette's Use Default, Theme Colors, Variant Colors, Standard Colors, Recent Colors, No Fill and More Colors, and the Colors dialog), Custom colours by RGB or hex and Standard colours stay put move from P to D, each with its evidence (`theme.colors`, `theme.preview`, a theme colour, `default` in `shape.format` and `text.format`, `window.colorsDialog`); the headline is recomputed by `cargo xtask parity` |
| 2026-11-22 | minor | Auto Size extends the page, Snap on or off, Zoom controls and keys, Open a stencil from More Shapes, Group and ungroup, Horizontal paragraph alignment, Right-angle connectors, Edit a connector path by hand, Arrowheads on lines, Start a drawing from a template, Template opens its stencils, Basic Flowchart template, Basic Diagram template and Ribbon with tabs and groups move from P to D, and Automatic reroute on moving shapes, Apply a theme and Fill colour stay P with what each would take; P0 done 39 to 53 and partial 17 to 3, P0 85% to 97% and the weighted total 30% to 32% (P1 40%, P2 6%; measured: `cargo xtask parity`) |
| 2026-11-22 | minor | Page breaks shown on the page, Move off Page Breaks and Avoid Page Breaks option move from M to D, and Re-Layout Page, Auto Space and Spacing Options and Layout placement, flip and spacing options from M to P (`page.relayout`, `shape.autospace`, `page.spacing`, `page.breaks`, `page.avoid_page_breaks`, `shape.move_off_page_breaks`) |
| 2026-11-22 | minor | Apply a Quick Style, Fill transparency, Gradient fill, Pattern fill, Line transparency, Drop shadow and Format Shape pane with live preview move to D, and so do Gradient rotates with the shape, Line cap, Compound line, Gradient line, Format Painter and Format Painter on many shapes; Glow and Soft edges stay M |
| 2026-11-22 | minor | Shape Data window, Enter shape data values, Add and delete shape data fields, Shape data field types, Fixed and variable list fields, Field display format, Prompt text on a field, Hidden shape data fields and Shape data field order move from M to D and Ask for data on drop and Field language and calendar from M to P; P1 done 70 to 75 and missing 173 to 168, P2 done 12 to 16, partial 27 to 29 and missing 586 to 580, Data 0% to 14%, and the weighted total 26% to 27% (P0 85%, P1 34%, P2 5%; measured: `cargo xtask parity`, beside the container row) |
| 2026-11-22 | minor | Layer lock moves from P to D; `cargo xtask parity` recomputes the summary |
| 2026-11-22 | minor | Eleven rows of the containers score D or P, so the headline breadth is 26% (P0 85%, P1 32%, P2 4%) and the Shapes area is 58% |
| 2026-11-22 | minor | Layer snap and glue moves from P to D and Layer lock stays P; P2 done 9 to 10 and partial 25 to 24, and the weighted total stays 25% (P0 85%, P1 30%, P2 4%; measured: `cargo xtask parity`, beside the Change Shape row) |
| 2026-11-22 | minor | Callout follows its shape moves from M to D and Add a callout from M to P (`callout.insert`, `callout.attach`, `callout.detach`; the Insert, Diagram Parts, Callout gallery and the yellow handle) |
| 2026-11-22 | minor | Change Shape moves from M to D (`shape.change` and the Home, Editing, Change Shape gallery); P1 done 61 to 62 and missing 182 to 181, Shapes 51% to 52%, the weighted total from 24% to 25% (P0 85%, P1 30%, P2 3%; measured: `cargo xtask parity`) |
| 2026-11-22 | minor | Hyperlinks on a shape and Follow a hyperlink move from M to D (`hyperlink.set`, `hyperlink.follow`; the Hyperlinks dialog, Cmd+K, and a Ctrl+click), Insert symbol from M to D (the Symbol menu and dialog, `text.insert`) and Insert a picture from file from M to P (`insert.picture`, Insert, Illustrations, Pictures: a GIF or a TIFF is held and drawn as a placeholder, an SVG is refused); Text fields stays P, since a field is inserted by a dialog and not in the text box; P1 done 59 to 61, partial 52 to 53 and missing 185 to 182, P2 done 8 to 9 and missing 592 to 591, Shapes 49% to 51%, P1 29% to 30%, and the weighted total stays 24% (P0 85%, P1 30%, P2 3%) |
| 2026-11-22 | minor | Create, rename and delete layers, Assign shapes to layers, Active layers, Layer visibility, Layer printing, Layer colour and transparency and Remove unreferenced layers move to D, Layer lock and Layer snap and glue to P; `cargo xtask parity` recomputes the summary |
| 2026-11-22 | minor | Lasso selection, Select partly enclosed shapes and Select by Type move from M to D (Home, Editing, Select: Select by Type, Area Select and Lasso Select work, and a net or a loop takes the shapes wholly inside it or, with the Advanced option, those it touches); P1 done 52 to 54 and missing 192 to 190, P2 done 5 to 6, Shapes 47% to 49%, P1 26% to 27%, the weighted total stays 23% (P0 85%, P1 27%, P2 3%; measured: `cargo xtask parity`) |
| 2026-11-22 | minor | Case changes, Bulleted lists and Right-to-left text direction move from M to D, and Indents and paragraph spacing and Vertical text box from M to P, P1 done from 50 to 52 and partial from 51 to 52, P2 done from 4 to 5 and partial from 23 to 24, Shapes from 45% to 47%, and the weighted total from 22% to 23% (P0 85%, P1 26%, P2 3%) |
| 2026-11-22 | minor | Find text and Replace text move from M to P (`edit.find`, `edit.replace`, and the Find and Replace dialogs of Home, Editing, Find, which are not modals); P1 partial 49 to 51, missing 197 to 195, P1 25% to 26%, and the weighted total stays 22% |
| 2026-11-22 | minor | Rectangle and ellipse tools, Line tool, Build a shape from segments, Arc tool, Freeform tool and Close a path into a filled shape move from M to D, Pencil tool from M to P (the vertex editing is Edit vertices, still M); P1 done 44 to 50, partial 48 to 49, Shapes 40% to 45%, weighted total 21% to 22% (measured: `cargo xtask parity`) |
| 2026-11-22 | minor | About the app moves from M to P (`app.about`: the File view's About, and the splash at the start); P2 partial 21 to 22, Backstage 21% to 22%, the weighted total stays 21% (measured: `cargo xtask parity`) |
| 2026-11-21 | minor | Duplicate a page, Create a background page, Turn a foreground page into a background and Assign a background to a page move from M to D (`page.duplicate`, `page.add {background}`, `page.type`, `page.background` and the window's Insert, page tab and Page Properties controls); the summary is recomputed |
| 2026-11-21 | minor | Cut, copy and paste, Duplicate by Ctrl-drag, Nested groups and Show or hide guides move from P to D and Automatic reroute on moving shapes from D to P, after a change read the rows again; Duplicate command, Glue shapes to guides, Choice of snap targets, Dynamic grid and Measurement units per page keep their scores (scores err low); the weighted headline stays 20% (19.96% to 20.18%), P1 goes from 35 done and 52 partial to 38 and 49, Document from 44% to 45%, Shapes from 39% to 40% and Connectors from 41% to 40% |
| 2026-11-21 | minor | The scoring note on the clipboard, group and stencil controls says they were wired in and that their rows keep the scores they had until the rows are read again; no score changed |
| 2026-11-19 | minor | No score moves; the engine takes `lock`, `nudge`, `view`, `keep` and `radius` and tells `marks`, and the window does not send them yet |
| 2026-11-13 | minor | Accepted compact stencil chooser, square icon cards and name-only tooltips; parity scores unchanged |
| 2026-11-12 | minor | Decorative Shapes, Arrow Shapes and basic Gane-Sarson add 20 masters; five stencils and 50 masters; new masters are refused on ODG save |
| 2026-11-11 | minor | Accepted interface typography, neutral surfaces, quieter grid and clearer controls; retained; parity scores unchanged |
| 2026-11-11 | minor | Application icon belongs to the OS window decoration; removed the duplicate in-app mark |
| 2026-11-11 | minor | Approved icon in the desktop and web app, cover in File Home and README; parity scores unchanged |
| 2026-11-11 | minor | Option A gives stencil previews thin graphite outlines, smooth curves and borderless idle tiles; parity scores unchanged |
| 2026-11-08 | minor | Glue master switch and targets moves from M to P |
| 2026-11-08 | minor | Show or hide guides moves from M to P |
| 2026-11-08 | minor | Glue shapes to guides moves from M to P (engine only) |
| 2026-11-07 | minor | Create and delete guides, Choice of snap targets and Dynamic grid move from M to P (engine only); Snap on or off's evidence names `snap.set` |
| 2026-11-07 | minor | VBA out of scope by policy: Keep a VBA project on save is D (every save keeps it), Remove a VBA project from a drawing is P (engine only) |
| 2026-11-07 | minor | Size & Position window, Units and arithmetic in Size & Position and Rotate by typed angle move to D; Pin position, Pan & Zoom window, Drawing Explorer window and Format Shape pane with live preview to P; the headline is 19% |
| 2026-11-07 | minor | Three template rows move from M to P (engine only); P1 from 16% to 17% |
| 2026-11-07 | minor | Six theme rows move from M to P (engine only), and the Styling area from 18% to 27% |
| 2026-11-07 | major | The 43 provisional rows are replaced by the 977 rows of the feature inventories, each scored against the commands and the window as they are |
| 2026-10-31 | major | Created for M0 with provisional rows |
| 2026-12-12 | minor | The summary after the page-edge resize row moved to D (`cargo xtask parity`): P1 147 done, 99 partial, 50 missing; Document 73% |
