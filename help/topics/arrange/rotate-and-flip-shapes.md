---
id: rotate-and-flip-shapes
title: Rotate and flip shapes
summary: Turn shapes a quarter turn left or right, mirror them across or up and down, turn them by any angle with the rotation handle, and reverse a connector.
keywords: rotate, turn, rotation, angle, degrees, 90, quarter turn, flip, mirror, horizontal, vertical, upside down, rotation handle, reverse ends, ctrl+l, ctrl+r, ctrl+h, ctrl+j
description: Turn shapes in DiaCraft a quarter turn to the left or right, flip them across or upside down, or turn them by any angle with the rotation handle.
---
DiaCraft turns and mirrors shapes from the Home tab, from the keyboard and with the pointer. Each turn or flip is one step of Undo, and connectors glued to the shapes follow them.

## A quarter turn, or a flip {#menu}

Open [Position](ctl:PositionMenu) in Home, Arrange, then [Rotate Shapes](ctl:ShapesRotateGallery):

- [Rotate Right 90°](ctl:ShapesRotateRight) turns the shapes a quarter turn clockwise, and [Rotate Left 90°](ctl:ShapesRotateLeft) a quarter turn the other way.
- [Flip Vertical](ctl:ShapesFlipVertical) turns the shapes upside down, and [Flip Horizontal](ctl:ShapesFlipHorizontal) mirrors them left to right.
- [Reverse Ends](ctl:ShapesReverseEnds) swaps the two ends of the connectors and lines selected. See [Connect shapes](topic:connect-shapes#reverse).

One shape turns about its own centre of rotation, its pin, which is in its middle unless you moved it. Several shapes turn, or flip, together as one, about the middle of the box round them all. The text of a shape is not mirrored: it stays readable.

The rows run on keys too. [Ctrl+L](key:Cmd+L) rotates left and [Ctrl+R](key:Cmd+R) rotates right. Ctrl+H flips horizontally and Ctrl+J vertically; on a Mac these two are Shift+Command+H and Option+Command+J.

## Any angle {#handle}

A shape you select has a round rotation handle above it. Drag the handle round the shape to turn it. Close to the shape the angle goes in steps of 15 degrees, and the farther out the pointer is, the finer the steps: 5 degrees, then 1, then a tenth. Press [Esc](key:Escape) during the drag to leave the shape as it was. Several shapes selected have one handle, and turn together.

To type an angle, use the Size & Position pane: View, Task Panes, Size & Position.

## Shapes that do not turn {#locked}

A shape locked against turning has no rotation handle, and the rows and keys leave it as it is. When every shape selected is locked, the turn is refused and the status bar says why. See [Shapes locked against changes](topic:locked-shapes).
