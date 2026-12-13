---
id: order-and-group-shapes
title: Put shapes in front or behind, and group them
summary: Bring shapes to the front or send them to the back, a step at a time or all the way, and group shapes so that they move and size as one.
keywords: order, drawing order, front, back, bring to front, send to back, bring forward, send backward, layer order, z-order, on top, behind, group, ungroup, convert to group, ctrl+g, ctrl+shift+g, ctrl+shift+u
description: Bring shapes in front of others or send them behind in DiaCraft, and group shapes so that they move as one shape, or take a group apart again.
---
Where shapes overlap, the one in front hides the one behind. The Arrange group of the Home tab changes which is in front, and groups shapes so that they are one shape you move, size and turn together. Each command is one step of Undo.

## Bring to the front, send to the back {#order}

[Bring to Front](ctl:ObjectBringToFrontMenu) and [Send to Back](ctl:ObjectSendToBackMenu) each open two rows:

- [Bring to Front](ctl:ObjectBringToFront) puts the shapes selected in front of all the others, and [Bring Forward](ctl:ObjectBringForward) one place nearer the front.
- [Send to Back](ctl:ObjectSendToBack) puts them behind all the others, and [Send Backward](ctl:ObjectSendBackward) one place nearer the back.

[Ctrl+Shift+F](key:Cmd+Shift+F) brings to the front and [Ctrl+Shift+B](key:Cmd+Shift+B) sends to the back. A connector's right-click menu has the same rows.

To put a whole picture behind everything as a background, a background page is better: see [Page backgrounds, borders and titles](topic:page-backgrounds-and-borders).

## Group shapes {#group}

Select the shapes and choose [Group](ctl:ObjectsGroupMenu), then [Group](ctl:ObjectsGroup). The group is a new shape the size of the box round them, in the place of the one that was in front. Its shapes keep their look and their text. One shape on its own can be made a group too, but not a group selected on its own. A shape inside a group, selected on its own, moves out of that group into a new group of its own, in front of the other shapes.

- Click the group to select it, and click it again to select the shape inside it under the pointer.
- Drag a handle of the group to size all its shapes together.
- Group shapes that are already in a group to make a group inside it.

Ctrl+Shift+G or Ctrl+G groups too; on a Mac it is Option+Command+G.

## Take a group apart {#ungroup}

[Ungroup](ctl:ObjectsUngroup), or [Ctrl+Shift+U](key:Cmd+Shift+U), takes the groups selected apart, one level: their shapes take their place and stay where they were. A shape that is no group is left as it is, and a group with no shapes inside it has nothing to take apart.

A group locked against being taken apart, and a group inside it, stay whole, and the status bar says why. See [Shapes locked against changes](topic:locked-shapes#groups).

## The other rows {#more}

- [Convert to Group](ctl:ObjectsConvertToGroup) turns an SVG picture into a group of shapes you can edit. See [Add pictures and SVG drawings](topic:pictures#convert). It also turns each plain shape you drew yourself, such as a rectangle or a line, into a group that looks the same and has no shapes inside it. A shape from a stencil is converted too, but converting it breaks its link to the stencil's master, so DiaCraft asks first; choose OK to convert it or Cancel to leave it as it is. A connector and a shape inside a group are not converted, and the status bar says why. A saved `.odg` file holds such a group as a plain shape.
- [Add to Group](ctl:ObjectsAddToGroup) puts a shape into a group, and [Remove from Group](ctl:ObjectsRemoveFromGroup) takes one out, without ungrouping it. See [Add shapes to a group, or take them out](topic:group-members).

The right-click menu of a shape has the same Group rows.
