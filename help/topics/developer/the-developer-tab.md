---
id: the-developer-tab
title: The Developer tab
summary: Turn on the Developer tab, open a shape's ShapeSheet, combine shapes, protect them and open Drawing Explorer. Macros and controls are not available yet.
keywords: developer tab, developer, turn on developer, shapesheet, show shapesheet, operations, union, combine, protection, drawing explorer, macros, code, add-ins, controls, stencil
description: Turn on the Developer tab to open ShapeSheets, combine and protect shapes and use Drawing Explorer. Code, macros and form controls are not available yet.
---
The Developer tab is for people who build shapes and stencils: it reaches the cells behind each shape and the tools that make new shapes from old ones. It is off until you turn it on.

## Turn the tab on {#turn-on}

1. Choose **File**, then **Options**.
2. Choose **Customize Ribbon**.
3. Tick **Developer** in the list of main tabs, and choose OK.

The tab shows after View. Untick the box to hide it again. While the tab is on, the right-click menus of a shape and of the page start with **Show ShapeSheet**.

## Shape Design {#shape-design}

- [Show ShapeSheet](ctl:ShowShapeSheet) opens the ShapeSheet of the shape selected, or of the page when no shape is selected. Its arrow chooses [Shape](ctl:ShowShapeSheetShape), [Page](ctl:ShowShapeSheetPage) or [Document](ctl:ShowShapeSheetDocument). See [The ShapeSheet Design tab](topic:shapesheet-design-tab).
- [Drawing Tools](ctl:DeveloperDrawingTools) draws rectangles, ellipses, lines, freeforms, arcs and pencil lines. The button is named for the tool it draws, Rectangle at first. See [Draw shapes with the drawing tools](topic:draw-shapes#tools).
- [Operations](topic:shape-operations) makes new shapes from the shapes selected: Union, Combine, Fragment, Intersect, Subtract, Join, Trim and Offset. The same menu is on the Draw tab, with Fit Curve as well.
- [Group](ctl:ObjectsGroupMenu) groups and ungroups shapes, as Home, Arrange, Group does.
- [Protection](ctl:ShapeProtection) locks shapes against moving, sizing, deleting and other changes. See [Protect shapes from changes](topic:protect-shapes).

**Shape Name** and **Behavior** are not available yet.

## Show/Hide {#show-hide}

[Drawing Explorer](ctl:DrawingExplorer) opens a pane with a tree of the drawing: its pages, styles, masters and patterns. Choose a page there to show it, or right-click the drawing, a style or a master to open its ShapeSheet. **Document Stencil** and **Master Explorer** are not available yet.

## What is not available yet {#not-yet}

- The **Code** group: DiaCraft does not run or record macros, and a drawing's macros do nothing in it.
- The **Add-ins** and **Controls** groups.
- The **Stencil** group's two buttons for a new stencil.
- The **Tools** group.

Each of these is drawn quiet, and its tip says "not available yet".
