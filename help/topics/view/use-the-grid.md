---
id: use-the-grid
title: Use the drawing grid
summary: Show or hide the grid, read its darker and lighter lines, and snap shapes to it at any zoom.
keywords: grid, gridlines, grid lines, snap to grid, spacing, subdivisions, zoom, fine, normal, coarse, fixed, origin, units
site: no
---
The grid is a set of thin gray lines over the page that help you place shapes. It is drawn on the page only and under the shapes. It is not part of the drawing: exported pictures do not show it.

## From the drawing area {#grid-menu}

Right-click a blank part of the drawing area and open **Grid**.

- [Show Grid](ctl:CanvasShowGrid) turns the lines on or off without changing snapping.
- [Snap to Grid](ctl:CanvasSnapToGrid) turns grid snapping on or off. The main [Snap](ctl:SnapToggle) switch must also be on for shapes to snap.
- [Grid Settings...](ctl:CanvasGridSettings) opens [Ruler & Grid](topic:ruler-and-grid) for the page on view.

## Show or hide the grid

1. Open the View tab.
2. Turn [Grid](ctl:ShowGrid) on or off.

The choice is kept with the drawing, so the next time the drawing opens the grid is shown or hidden as you left it.

## Read the lines

The darkest lines are the major lines. Lighter lines divide the space between two major lines, in up to three lighter grays: the line half way between two major lines is the darkest of them, then the lines that divide the space into fifths (or quarters, on a page in fractions of an inch or in feet and inches), then the rest. Every line is one pixel of the screen wide, whatever your display's scaling, and the grays are the same in the light and the dark theme.

The lines are counted in the page's own units. A page in decimal inches is divided into tenths, fifths or halves of an inch, and a page in millimetres or centimetres into steps such as 1, 2, 2.5, 5 and 10. A page in fractions of an inch, which a new US drawing is, is divided into halves, quarters, eighths and finer halves, and a page in feet and inches into 6, 3 and 1 inch and halves of an inch. A scaled drawing is divided in the units of the drawing: a page drawn at 1 inch to 1 foot in decimal feet shows tenths and halves of a foot.

The rulers count in the same units: in eighths of an inch, and halves and quarters as you zoom out, on a page in fractions of an inch, and in tenths, fifths and halves on a page in decimal inches or in metric units.

## The grid changes as you zoom

Zoom in and finer lines appear; zoom out and they go, so the lines never crowd together. The change happens at once, from one zoom step to the next. On a display set to a larger scaling, such as 125%, the next finer lines appear at a slightly lower zoom.

The page's grid settings decide how close the lines may come. A fine grid shows the most lines, a normal one fewer and a coarse one the fewest. A fixed grid keeps the same spacing at every zoom, and when you zoom far out it draws only some of its lines so that they stay apart. The grid can start at an origin of its own, away from the page's corner. The [Ruler & Grid](topic:ruler-and-grid) dialog sets each of these, across and down.

## Snap shapes to the grid

With [Snap](ctl:SnapToggle) and [Snap to Grid](ctl:SnapToGrid) on, a shape you drag or draw comes to the nearest line of the grid that you see, the lightest lines as well as the major ones. An arrow key moves the selected shape to the next line in that direction, or to the next place it can snap to when one is nearer. Hold Alt while you drag to place a shape without snapping.

Because the grid follows the zoom, the lines a shape snaps to change with it: zoom in to place shapes more finely, zoom out to place them on larger steps.
