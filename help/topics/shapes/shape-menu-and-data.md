---
id: shape-menu-and-data
title: Use a shape's own menu and data
summary: Use a shape's menu, set its Shape Data, or add a ScreenTip that appears when you point to the shape.
keywords: decision, flowchart, shape data, properties, right-click, menu, status, cost, owner, metric, millimetres, edit text, connector label
site: no
---
A shape can carry data of its own and commands of its own. The main shapes of the Basic Flowchart stencil, such as Process, Decision, Start/End and Subprocess, come with both. A shape of a drawing you open from a file can carry its own as well.

## Drop a flowchart shape

Drag **Decision** from the Basic Flowchart stencil onto the page. The size of Decision and of Process follows the units of the page:

- On a page measured in inches each is 1 inch wide and 0.75 inch high.
- On a page measured in millimetres each is 25 mm wide and 15 mm high.

The other shapes of the stencil drop at their millimetre size on every page. Each goes on the layer **Flowchart**; the two page references go on **Connector** too.

The units of a page are those of its drawing scale. To measure a page in millimetres, choose Design, Page Setup (or press [Shift+F5](key:Shift+F5)), and on the Drawing Scale tab choose a metric scale or a custom scale in millimetres. A new drawing is measured in inches. A shape you already have keeps its size, and so does a drawing made by an earlier version.

## Join the shapes

Drag with the [Connector Tool](ctl:ConnectorTool) from one shape to another. The connector it draws has 8 point text and goes on the layer **Connector**.

## Add a ScreenTip {#screen-tip}

1. Select one shape.
2. On Insert, choose [ScreenTip](ctl:ScreenTip).
3. Type or edit the text, then choose **OK**. To remove an existing tip, empty the box and choose **OK**. **Cancel** does not change the tip.
4. Rest the pointer on the shape to see its tip. The tip is not part of the drawing you print or export as a picture.

Shape tips follow **Show other ScreenTips** in File, Options, Advanced. If a shape's tip does not show, check that this box is ticked.

## Use the shape's menu {#menu}

Right-click a Decision, or select it and press [Shift+F10](key:Shift+F10) or the Menu key. Below the usual rows is **Properties**, which opens the Shape Data window. The rows **Set to Default Size** and **Resize with Text** are hidden on a new shape.

An Off-Page Reference also lists, above the usual rows, **Outgoing**, **Incoming**, **Circle** and **Arrow**: each changes its form, and the one in use is ticked.

The shapes of BPMN Shapes list their kinds: a Task its **Loop** and **Task Type** choices, an event its **Event Type** and **Trigger/Result**, a Gateway its **Gateway Type**, and a flow its **Condition Type** or **Direction**. Each choice changes the figure's marker, and the one in use is ticked. The rows of a submenu are listed one after another, under the row that names them.

A Task, a Sub-Process and a Call Activity also list **Activity Type**, with **Task** and **Collapsed Sub-Process**. The choice turns the shape into that kind. A collapsed sub-process shows a boxed plus at the bottom and no task type marker, and its menu has **Ad-Hoc** and **Boundary** (where **Call** now sits) in place of **Task Type**. A task has **Task Type** and **Call**, and no plus. The shape keeps its task type, so the marker comes back when you choose **Task** again.

The usual rows are Cut, Copy, Paste, Duplicate, a **Group** submenu (Group, Ungroup, Add to Group, Remove from Group and Convert to Group), Container, **Hyperlink...**, **Add Comment**, **Edit Text**, Data and Format Shape. **Convert to Group** is live when an SVG picture is selected: see [Add pictures and SVG drawings](topic:pictures#convert). **Hyperlink...** opens the Hyperlinks dialog for the shape, where you type an address or choose a page and press OK. A shape that has links shows them by name instead, and then **Edit Hyperlinks...**, which opens the dialog: choosing a link follows it. **Add Comment** opens the Comments pane with a box for a comment on the shape. **Edit Text** opens the text of the shape you right-clicked so that you can type, as [F2](key:F2) and a double-click do; press [Escape](key:Escape) to finish. It is greyed when the shape's text is locked. A locked text does not open by F2, a double-click or typing either, and the status bar says why.

When the shapes you select include a connector and another shape, the menu ends with **Right-Angle Connector**, **Straight Connector**, **Curved Connector** and **Reset Connector**. The three styles change the connectors you selected, and Reset Connector takes them back to the route their style gives.

Right-click a connector alone and the connector's own menu opens: Cut, Copy, Paste, Delete, **Edit Text**, Bring to Front, Send to Back and the rows that set how the connector is routed. **Edit Text** opens a box on the line, where the connector's text is drawn, even when the connector has no text yet. Type, then press [Escape](key:Escape). It is greyed when the connector's text is locked. With a connector and another shape selected, the shape menu's Edit Text opens the text of the one you right-clicked.

A shape of a file may show other items. DiaCraft runs the items that change the order of shapes, flip a shape or open the Shape Data window. It runs no macro and no add-on of a file: those items are greyed, and the tip says why.

## Fill in the data {#data}

Select the Decision and open the [Shape Data Window](ctl:ShapeDataWindowShowHide), or choose Properties in its menu. The window lists seven fields:

| Field | What you type |
|---|---|
| Cost | an amount, such as `1250.50` |
| Process Number | a number |
| Owner | text |
| Function | text |
| Start Date | a date, such as `2026-03-04` |
| End Date | a date |
| Status | a choice from the list |

**Status** is a list: Not Started, In Progress, Completed, Deferred and Waiting on Input. Choose **(blank)** to leave it empty, or **New value...** to type another, which joins the list of that shape.

A long field name breaks onto more lines at the left of the window, three at most, and a name longer than that ends in an ellipsis. Point at the field's box to read the whole name and the field's prompt.

A new shape has empty fields. The data is kept when you save the drawing as a DiaCraft drawing, as a VSDX file or as an OpenDocument drawing.

## From the command line

A program can list a shape's menu with [Shape Actions](cmd:shape.actions) and choose an item with [Run Shape Action](cmd:shape.run_action). A program's choice of Properties opens no window.

[Set to Default Size](cmd:shape.restore_default_size) puts a shape back to the default size its stencil defines for it, as the shapes of Basic Flowchart do.
