---
id: show-and-hide
title: Show rulers, guides, page breaks and panes
summary: Show or hide the rulers, the grid, the guides and the page breaks, place guides from a ruler, and open the panes from View, Task Panes.
keywords: show, hide, ruler, rulers, grid, guides, guide, guide point, page breaks, task panes, panes, shapes window, shape data, pan and zoom, size and position, view tab, drag guide
description: Show or hide the rulers, the grid, the guides and the page breaks, drag guides out of a ruler, and open the Shapes window and the panes from the View tab.
---
The Show group of the View tab chooses what the drawing area shows besides your shapes. None of it prints.

## The rulers, the grid and the guides {#show}

- [Ruler](ctl:ShowRuler) shows the rulers along the top and the left of the drawing area, in the page's units.
- [Grid](ctl:ShowGrid) shows the grid behind the shapes. See [Use the drawing grid](topic:use-the-grid).
- [Guides](ctl:ShowGuides) shows the page's guides. While the box is off, the guides are hidden and cannot be taken hold of, but shapes glued to them stay where they are.

These three boxes are the drawing's: a save keeps them, and the drawing reopens as you left it. Turning a box marks the drawing as changed, but it is no step of undo, so [Ctrl+Z](key:Cmd+Z) goes on undoing your drawing's edits.

The arrow at the lower right of the group, [Ruler & Grid](ctl:RulerAndGridDialog), sets the rulers' ticks and zero and the grid's spacing. See [Set the grid and the rulers](topic:ruler-and-grid).

## Place a guide {#guides}

A guide is a line across the drawing area that shapes snap and glue to, so that you can line them up.

1. Point at the top ruler for a horizontal guide, or the left ruler for a vertical one.
2. Drag onto the page and let go where the guide should be.

The new guide is selected. Drag a guide to move it: the shapes glued to it move with it. Select a guide and press [Delete](key:Delete) to remove it. A shape glued to the guide stays where it is, no longer held, and one Undo brings the guide and the hold back. Each of these is one step. Dragging a guide out with the Guides box off shows the guides again.

## Place a guide point {#guide-points}

A guide point is a small cross that shapes snap to in both directions at once. Bring the centre, a corner or the middle of a side of a shape near it, and the shape lands on it. A shape that lands on a guide point is glued to it and moves with it.

1. Point at the corner where the two rulers meet.
2. Drag onto the page. Two crossed lines follow the pointer.
3. Let go where the point should be.

The new point is selected. A click on a guide point selects nothing, so that you can work on the shapes there. To select it again, choose [Select by Type](ctl:SelectByTypeDialog) in Home, Editing, Select, tick **Guides** and choose **OK**. Then:

- drag the cross to move the point, and the shapes glued to it move with it;
- press [Delete](key:Delete) to remove it. A shape that was held to the point stays where it is, no longer held, and one Undo brings the point and the hold back.

Each of these is one step. When the page has several guides, Select by Type selects them all, one Delete removes them all in one step, and a drag of one of them moves them all by the same distance, also in one step. [Size & Position](ctl:SizeAndPositionWindow) shows where the selected point is. The Guides box hides guide points as well as guides.

## Page breaks {#page-breaks}

[Page Breaks](ctl:ShowPageBreaks) draws a dashed line across the page wherever it runs onto another sheet of its printer paper, so that you can keep shapes off the breaks. To move shapes off them, use [Move off Page Breaks](ctl:ShapesMoveOffPageBreaks) in Home, Arrange, Position, and [Avoid Page Breaks](ctl:AvoidPageBreaks) there keeps Auto Space off them.

## Task panes {#task-panes}

[Task Panes](ctl:TaskPanesMenu) opens and closes the window's panes. A row is ticked while its pane is open.

- [Shapes](ctl:ShapesWindow): the Shapes window at the left. See [Use the Shapes window](topic:shapes-window).
- [Shape Data](ctl:ShapeDataWindowShowHide): the data of the shape selected. See [Keep data in a shape](topic:shape-data).
- [Pan & Zoom](ctl:PanAndZoomWindow): the whole page, with a frame round the part in view. See [Zoom and move around the page](topic:zoom-and-pan#pan-zoom).
- [Size & Position](ctl:SizeAndPositionWindow): the place, size and angle of the shapes selected, which you can type.

The panes open at the right of the drawing area. See [The DiaCraft window](topic:the-window#panes) for how they stack and share a space. **Navigation** is not available yet.
