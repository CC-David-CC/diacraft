---
id: draw-shapes
title: Draw shapes with the drawing tools
summary: Draw rectangles, ellipses, lines, arcs, freeform curves and pencil strokes, reshape a drawn shape by its points, and use the Drawing Tools button.
keywords: draw, drawing tools, rectangle, ellipse, circle, square, line, arc, freeform, curve, pencil, path, close, segment, split button, last tool, edit points, vertex, vertices, reshape
site: no
---
The drawing tools draw shapes of your own on the page: a rectangle, an ellipse, a line, an arc, a smooth freeform curve or a pencil stroke made of lines and arcs. Each one you draw is one step that Undo takes back, and the new shape is selected.

## Choose a drawing tool {#tools}

The six tools are on the Home tab, in the Tools group, under [Drawing Tools](ctl:DrawingToolsMenu). With the Developer tab on, the same button is in its Shape Design group.

- [Rectangle](ctl:RectangleTool) ([Cmd+8](key:Cmd+8))
- [Ellipse](ctl:EllipseTool) ([Cmd+9](key:Cmd+9))
- [Line](ctl:LineTool) ([Cmd+6](key:Cmd+6))
- [Freeform](ctl:FreeformTool) ([Cmd+5](key:Cmd+5))
- [Arc](ctl:ArcTool) ([Cmd+7](key:Cmd+7))
- [Pencil](ctl:PencilTool) ([Cmd+4](key:Cmd+4))

A tool stays on after you draw, so you can draw several shapes in a row. Choose the [Pointer Tool](ctl:PointerTool) ([Cmd+1](key:Cmd+1)) or press [Esc](key:Escape) to go back to selecting shapes.

## The Drawing Tools button keeps your last tool {#button}

Drawing Tools is a split button with two parts:

1. The main part, with the icon and the name of a tool, turns that tool on with one click.
2. The arrow beside it opens the menu of the six tools.

The main part shows the drawing tool you chose last, however you chose it: from the menu, by its key or with the main part itself. In a new window it is Rectangle. Choose Ellipse from the menu once, and from then on one click on the main part turns the Ellipse tool on again.

The tool the button keeps belongs to the window, not to the drawing. Choosing a tool changes nothing in the drawing and adds no step to Undo, and a new drawing opened in the same window keeps it. The Home tab's button and the Developer tab's button keep the same tool: a tool chosen from one shows on the other.

## Draw a shape {#draw}

1. Choose a tool.
2. Press on the page where the shape begins, drag, and let go where it ends.

The Rectangle, Ellipse, Line and Arc tools draw between the place you pressed and the place you let go. Hold Shift for a square, a circle, or a line or arc at a step of 45 degrees. The Freeform tool turns the whole stroke into one smooth curve, and the Pencil turns it into lines and arcs. While you drag, the outline shows what will be drawn. Press Esc during the drag to drop it; a click that does not move draws nothing.

## Lines, arcs and curves have two ends {#ends}

A line, an arc, a freeform curve and a pencil stroke of one segment have a start and an end instead of a box. Select one with the [Pointer Tool](ctl:PointerTool) and drag the handle at either end to move that end. Let the end go on a shape or a connection point and it stays joined to it when the shape moves. The line, arc or curve keeps its form between its two ends: it does not turn corners as a connector does. You can also join an end as you draw it: start the drag on a connection point, or let go on one, and the point lights up when the end will join it. Hold Alt while you draw to turn the snap off: the end then joins a connection point only when you press or let go right on it, and is not pulled to one nearby. Flip Horizontal and Flip Vertical mirror a line, an arc or a curve, and its bulge goes to the mirrored side. A rectangle, an ellipse, a closed path and a path of two or more segments have a box with resize handles.

## Go on from a path and close it {#path}

With Line, Arc, Freeform or Pencil on and one open path selected, press on its end point to draw the next segment as part of the same shape. A line, arc or curve that gets a second segment then has a box, and loses any joins at its ends. Let go over the path's first point to close it, and the closed shape takes the fill. The two ends of the path are marked while one of these tools is on.

## Edit the points of a shape {#edit-points}

The [Pencil](ctl:PencilTool) also reshapes a shape by its points. Choose it and select one shape. The shape shows a square at each vertex and a round mark in the middle of each segment. Each change below is one step that Undo takes back.

- **Move a vertex.** Press a square and drag it. The outline shows where the shape will be, and the vertex snaps as a shape does when you move it. Hold Alt to turn the snap off. Press Esc during the drag to leave the vertex where it was.
- **Add a vertex.** Hold Ctrl and click the outline where the new vertex goes. A straight segment becomes two; an arc becomes two arcs on the same curve.
- **Delete a vertex.** Click a square to select it, then press [Delete](key:Delete). The next segment then starts from the vertex before it. A path keeps at least two vertices.
- **Bend a segment.** Drag the round mark. A straight segment becomes an arc. Drag the mark of an arc back onto the straight line between its ends and the segment is straight again.
- **Change an arc.** Hold Ctrl and press the round mark of an elliptical arc to show two yellow handles. Drag one to turn the arc's axis or to change how flat the arc is.

Press [Esc](key:Escape) once to clear the selected vertex and a second time to leave the Pencil. A press on the end of an open path still goes on drawing from it.

A line, arc or curve keeps its two ends while it has one segment, so moving a vertex or bending it keeps its ends. Adding a vertex gives it a box. A line joined to a shape at an end counts as a connector and has no points to edit.

**With the keyboard**, select a vertex, then press [Tab](key:Tab) or Shift+Tab to move to the next or the previous one. The arrow keys move the selected vertex by the same step as a shape, and Shift with an arrow moves it by one screen point. [Insert](key:Insert) adds a vertex at the middle of the next segment. At the last vertex of an open path there is no next segment, and the status bar says so.

A vertex is grey, and does nothing, when the shape cannot be edited there: its vertices are locked, a cell of the point is protected, or it is bound to a control handle. Point at the vertex to read why. A group, a connector, a picture and a shape on a locked layer have no points to edit.
