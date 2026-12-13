---
id: align-and-space-shapes
title: Align and space shapes
summary: Line shapes up with Align, space joined shapes with Auto Space, turn a diagram with Rotate Diagram, and keep shapes off the page breaks.
keywords: align, alignment, line up, left, center, centre, right, top, middle, bottom, auto space, space, spacing, distribute, even, gap, page breaks, position, arrange, rotate diagram, flip diagram, turn diagram, direction
description: Line shapes up with Align in DiaCraft, space joined shapes evenly with Auto Space, set the space between them, and keep shapes off page breaks.
---
The Arrange group of the Home tab moves shapes into order. [Align](ctl:AlignGallery) lines shapes up with one of them, and [Position](ctl:PositionMenu) spaces them out, turns a diagram so that it runs another way and keeps shapes off the edges of the printed sheets. Each command is one step of Undo, and connectors glued to the shapes follow them.

## Align shapes {#align}

1. Click the shape the others should line up with.
2. Hold Shift and click the shapes to move.
3. Open [Align](ctl:AlignGallery) and choose a row.

The shape you selected first stays where it is, and the others move to it:

- [Align Left](ctl:AlignShapesLeft), [Align Center](ctl:AlignShapesCenter) and [Align Right](ctl:AlignShapesRight) line up the left sides, the middles across or the right sides.
- [Align Top](ctl:AlignShapesTop), [Align Middle](ctl:AlignShapesMiddle) and [Align Bottom](ctl:AlignShapesBottom) line up the tops, the middles up and down or the bottoms.

The rows are greyed until two shapes or more are selected. A shape locked against moving stays where it is.

## Space shapes evenly {#auto-space}

[Auto Space](ctl:AutoSpace) spaces shapes so that the gaps between them are the same:

- **With shapes selected,** it spaces them. When one of them is joined to another shape by a connector, it spaces the chains of joined shapes instead.
- **With nothing selected,** it spaces the shapes of the page that connectors join, and leaves loose shapes where they are.

Shapes are taken in columns and rows: the first column and the top row stay, and each next one moves so that the gap to the one before is the page's space. Shapes in a column or a row keep their places in it. A shape's data graphic counts as part of it. Callouts and the members of a container go with their shapes. When nothing needs to move, nothing changes and Undo has no step.

## Set the space {#spacing}

[Spacing Options...](ctl:SpacingOptionsDialog) opens a dialog with the space between shapes across, **Horizontal**, and up and down, **Vertical**, in inches. **Use same spacing for both** gives Vertical the space of Horizontal. The page keeps the space, and Auto Space uses it, as Re-Layout Page on the Design tab does.

## Page breaks {#page-breaks}

When a page is bigger than the printer paper, it prints on several sheets, and a shape across the edge of a sheet is cut in two. To see the edges, tick **Page Breaks** on the View tab.

- [Move off Page Breaks](ctl:ShapesMoveOffPageBreaks) moves the shapes selected, or every shape of the page with nothing selected, off the edges of the sheets. A shape bigger than a sheet stays.
- [Avoid Page Breaks](ctl:AvoidPageBreaks) is a setting of the page. While it is ticked, Auto Space does not leave a shape across a page break.

## Rotate Diagram {#rotate-diagram}

[Rotate Diagram](ctl:RotateDiagram), at the foot of the [Position](ctl:PositionMenu) menu, turns a diagram so that it runs another way, such as down the page and not across it. The shapes that connectors join move to new places. No shape turns or changes size.

- [Rotate Right](ctl:DiagramRotateRight) and [Rotate Left](ctl:DiagramRotateLeft) turn the diagram a quarter turn, clockwise or counterclockwise.
- [Flip Vertical](ctl:DiagramFlipVertical) mirrors it top to bottom, and [Flip Horizontal](ctl:DiagramFlipHorizontal) left to right.

The gap between each pair of joined shapes stays the same. A shape that no connector joins to another shape stays where it is.

- **With nothing selected,** every set of joined shapes turns, each about its own middle. If a turned set would cover a shape that stays, such as a shape no connector joins, the set moves on until it is clear of that shape.
- **With two or more shapes selected,** each one turns about the shape before it, the one its connector comes from. The first shape of a chain stays where it is. Shapes further along the chain that are not selected go along without turning. If the turned shapes would cover another shape, they move on until they are clear of it.
- **With one shape selected,** nothing moves.

Connectors are drawn again, and none is glued again. A connector glued to a connection point stays on that point, even when the shape now faces the other way, so a connector can loop round. A connector glued to a whole shape stays glued to the whole shape and is drawn between the sides that now face each other. A right-angle connector takes one bend when the two shapes stand apart on a slant, and runs straight across when they stand side by side.

Each of the four is one step of Undo, even when nothing moves. To turn single shapes, see [Rotate and flip shapes](topic:rotate-and-flip-shapes).
