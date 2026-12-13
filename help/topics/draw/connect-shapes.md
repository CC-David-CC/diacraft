---
id: connect-shapes
title: Connect shapes
summary: Draw connectors with the Connector tool, glue their ends to shapes, change their style, reverse their ends and reset their route.
keywords: connect, connector, connector tool, join, link shapes, line between shapes, glue, arrow, flowchart, right angle, straight, curved, reverse ends, reroute, reset connector, ctrl+3, ctrl+alt+r
description: Join shapes in DiaCraft with the Connector tool: glue each end to a shape, choose right-angle, straight or curved connectors, and reverse their ends.
---
A connector is a line that joins two shapes and stays joined when they move: DiaCraft routes it again round the way. Connectors are how flowcharts, network diagrams and organization charts hold together.

## Draw a connector {#draw}

1. Choose [Connector](ctl:ConnectorTool) in Home, Tools.
2. Press on the first shape and drag to the second. The connection points of a shape under the pointer show, and a green mark shows where the end will be glued.
3. Let go on the second shape.

The connector takes the page's style, and it is selected. The tool stays on, so you can draw the next connector at once. Choose [Pointer Tool](ctl:PointerTool) or press [Esc](key:Escape) when you are done.

Where you let go decides how an end is glued:

- **On a connection point:** the end stays on that point.
- **On a shape with no point near:** the end is glued to the nearest point. A shape with no connection points at all, such as a group, is glued to as a whole.
- **On bare page:** the end stays where you let go, joined to nothing.
- **On another connector or a line:** see [Connector styles and line jumps](topic:connectors-and-line-jumps#on-connector).

To glue an end afterwards, select the connector and drag the end onto a shape. Each connector you draw or end you move is one step of Undo.

The View tab's AutoConnect arrows are a quicker way: point at a shape, then click one of the four arrows round it to add a shape in that direction, joined to the first.

## Change the style {#style}

The arrow beside [Connector](ctl:ConnectorTool) sets the style of the connectors selected, and routes them again:

- [Right-Angle Connector](ctl:ConnectorToolRightAngle) goes round in straight lines that turn at right angles.
- [Straight Connector](ctl:ConnectorToolStraight) is one straight line from end to end.
- [Curved Connector](ctl:ConnectorToolCurved) is a smooth curve.

The same three are on a connector's right-click menu. To set the style for the new connectors of a page, use the Design tab: see [Connector styles and line jumps](topic:connectors-and-line-jumps).

## Reverse the ends {#reverse}

[Reverse Ends](ctl:ConnectorToolReverseEnds) swaps the begin and the end of each connector and line selected, so an arrow that pointed from A to B points from B to A. What each end is glued to swaps with it. It is greyed while what is selected holds no connector or line. The same command is in Home, Arrange, Position, Rotate Shapes, and on a connector's right-click menu.

## Route it again {#reroute}

Right-click a connector for more:

- **Reset Connector** takes away the bends you dragged into it and routes it again.
- **Reroute** says when DiaCraft may give it a new path: **Reroute Freely**, **Reroute As Needed**, **Never Reroute** or **Reroute on Crossover**. The choice it has is marked.

To make connectors jump where they cross, see [Connector styles and line jumps](topic:connectors-and-line-jumps#jumps). To give a connector more places to join a shape, see [Choose a tool](topic:choose-a-tool#connection-point).
