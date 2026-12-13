---
id: choose-a-tool
title: Choose a tool
summary: The Tools group of the Home tab: the Pointer Tool, Connector, Text, Drawing Tools, Connection Point and Text Block, and how to go back to selecting.
keywords: tools, tool, pointer, pointer tool, select, arrow, connector, connector tool, text tool, text box, drawing tools, connection point, text block, ctrl+1, ctrl+2, ctrl+3, esc
description: The tools of DiaCraft's Home tab: select with the Pointer Tool, join shapes with the Connector, add text, draw shapes, double connection points.
---
A tool says what a press on the page does: select, connect, type or draw. The tools are in the Tools group of the Home tab. The tool that is on shows pressed.

To go back to selecting shapes at any time, choose [Pointer Tool](ctl:PointerTool) or press [Esc](key:Escape).

## Pointer Tool {#pointer}

[Pointer Tool](ctl:PointerTool) is the tool DiaCraft starts with. With it:

- Click a shape to select it. Hold Shift or Ctrl and click to add shapes to the selection.
- Drag from bare page to draw a box: the shapes wholly inside it are selected.
- Drag a shape to move it, and drag a handle of a selected shape to resize it or turn it.
- Click a selected group again to select the shape inside it under the pointer.
- Double-click a shape, or press [F2](key:F2), to type its text.

More ways to select are under Select in the Editing group: see [Select shapes](topic:select-shapes).

## Connector {#connector}

[Connector](ctl:ConnectorTool) draws connectors: drag from one shape to another, and the connector stays joined to both when they move. The arrow beside the button sets the style of the connectors selected and reverses their ends. See [Connect shapes](topic:connect-shapes).

## Text {#text}

[Text](ctl:TextTool) adds a text box: click the page and type, or drag first to give the box a size. The tool is used up by the box: once you have typed, you are back to the Pointer Tool. A click on a shape with the Text tool types in that shape. See [Type and edit text on a shape](topic:edit-text#add-a-text-box).

## Drawing Tools {#drawing}

[Drawing Tools](ctl:DrawingToolsMenu) holds the Rectangle, Ellipse, Line, Freeform, Arc and Pencil tools. Its face runs the tool you chose last. A drawing tool stays on after you draw, so you can draw several shapes in a row. See [Draw shapes with the drawing tools](topic:draw-shapes).

## Connection Point {#connection-point}

The Connection Point tool itself, which adds and moves single points, is not available yet. [Connection Point](ctl:ConnectionPointTool) opens a menu of two rows for the shapes selected:

- [Double Connection Points](ctl:ConnectionPointsDouble) adds a point in the middle of each stretch between points on every edge, so connectors have more places to join. Points already there never move.
- [Halve Connection Points](ctl:ConnectionPointsHalve) takes away the points the last doubling added.

Connectors stay joined through both, and each is one step of Undo. A doubling adds points to an edge only where they stay at least 3 mm apart on the printed page, and a row is greyed when it would change nothing. Lines, connectors and groups have no connection points of their own to change: select a shape inside a group. [Ctrl+Alt+K](key:Cmd+Alt+K) doubles and [Ctrl+Alt+Shift+K](key:Cmd+Alt+Shift+K) halves the points of the edge under the pointer, or of every edge when the pointer is on none. A shape's right-click menu has the same two rows under **Connection Points**.

## Text Block {#text-block}

[Text Block](ctl:TextBlockTool) selects the text of a shape apart from the shape: drag it to move the text, drag its handles to give it another size, or drag its round handle to turn it. The shape stays as it is. See [Type and edit text on a shape](topic:edit-text#move-or-turn-a-connector-label).
