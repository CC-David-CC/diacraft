---
id: visual-aids
title: Snap, glue and other visual aids
summary: Turn snapping, the dynamic grid, AutoConnect and the connection points on and off from the View tab, and open Snap & Glue for the finer choices.
keywords: snap, snapping, snap to grid, glue, dynamic grid, alignment, autoconnect, auto connect, arrows, connection points, visual aids, snap and glue, magnet, line up, align
description: Turn snapping, the dynamic grid, AutoConnect and the connection points on and off from the View tab's Visual Aids group, and set the rest in Snap & Glue.
---
As you drag a shape, DiaCraft can pull it to the grid, to guides and to other shapes, so that drawings line up without care. The Visual Aids group of the View tab turns these helps on and off for the drawing.

## The boxes {#boxes}

- [Dynamic Grid](ctl:DynamicGrid): a shape you drag lines up with the edges and middles of the shapes near it, with the page's margins, and with the gap the shapes next to it already keep.
- [AutoConnect](ctl:AutoConnect): blue arrows appear round a shape when the pointer rests on it. Click an arrow to join the shape to its nearest neighbour that way, or to a copy of it. See [AutoConnect](#autoconnect) below.
- [Connection Points](ctl:ConnectionPoints): marks the connection points of the shapes in view with every tool. With the box off, they show only while you draw or drag a connector.
- [Snap](ctl:SnapToggle): the switch for all snapping. With it off, a drag goes where the pointer goes.
- [Snap to Grid](ctl:SnapToGrid): pulls shapes to the grid's lines. The ruler's subdivisions pull too, unless you turn them off in Snap & Glue.

The status bar shows **Snap on** or **Snap off**: click it to turn the Snap switch.

## Kept with the drawing {#kept}

The boxes are the drawing's. A save keeps them and the drawing opens with them as you left them. Turning one marks the drawing as changed, but it is no step of undo: [Ctrl+Z](key:Cmd+Z) goes on undoing your drawing's edits and leaves the boxes as they are.

## AutoConnect {#autoconnect}

With AutoConnect on, rest the pointer on a shape for a moment to see four arrows.

- Click an arrow to join the shape to the nearest shape that way. When there is none, DiaCraft adds a copy of the shape there and joins the two.
- Drag from an arrow onto another shape to join the two.
- Rest on an arrow to see the first four shapes of the stencil that is open. Choose one to add it there, joined.
- Drag a shape from the Shapes window onto an arrow to place it there, joined.
- With one shape selected, Alt with an arrow key, such as [Alt+Right](key:Alt+Right), clicks that arrow, and Alt+Shift with an arrow key, such as [Alt+Shift+Right](key:Alt+Shift+Right), opens its four shapes.

The box is greyed while [Enable AutoConnect](cmd:window.enableAutoConnect) is off for the whole program, in File, Options, Advanced.

## Snap & Glue {#snap-and-glue}

The arrow at the lower right of the group, [Snap & Glue](ctl:SnapAndGlueDialog), opens a dialog with the finer choices: what shapes snap to (the grid, the ruler, guides, handles, vertices, connection points, outlines and more), what connector ends glue to, the shape extension lines, and how strongly each kind of target pulls. Its choices are kept with the drawing in the same way.
