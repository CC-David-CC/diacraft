---
id: select-shapes
title: Select shapes
summary: Select shapes by clicking, with a box or a loop drawn round them, all at once, or by their type, role or layer with Select by Type.
keywords: select, selection, select all, ctrl+a, area select, lasso, lasso select, marquee, box, rubber band, select by type, connectors, containers, groups, pictures, layer, partially
description: Select shapes in DiaCraft by clicking, by drawing a box or a loop round them, all at once, or by their type, role or layer with Select by Type.
---
Most commands work on the shapes you select. The selection shows as a box with handles round the shapes. The Select menu in the Editing group of the Home tab has four ways to select beside a click.

## Click and drag {#click}

With the [Pointer Tool](ctl:PointerTool):

- Click a shape to select it, and click bare page to select nothing.
- Hold Shift or Ctrl and click to add shapes.
- Drag from bare page: a grey box follows the pointer, and the shapes wholly inside it are selected when you let go.
- Click a selected group again to select the shape inside it under the pointer.

The shape you selected first is the one others line up with: see [Align and space shapes](topic:align-and-space-shapes#align).

## Select All {#all}

[Select All](ctl:SelectAll) selects every shape of the page on view.

## Area Select and Lasso Select {#area}

- [Area Select](ctl:AreaSelect) makes the next drag draw a box, even when it starts on a shape, so you can select shapes that lie on a big one.
- [Lasso Select](ctl:LassoSelect) makes the next drag draw a loop of any shape, shown as a dotted trail. The loop closes itself when you let go, and the shapes wholly inside it are selected.

Each is used up by one drag, and then the Pointer Tool is back. Press [Esc](key:Escape) to put it down before you drag. Lasso Select is on the Draw tab too.

To select the shapes a box or a loop only touches as well, tick **Select shapes partially within area** in File, Options, Advanced.

## Select by Type {#by-type}

[Select by Type](ctl:SelectByTypeDialog) opens a dialog that selects every shape of the page that is of a kind you tick:

- **Shape type:** Shapes, Groups, Guides, OLE objects, Metafiles, Bitmaps and Ink objects. A picture is a bitmap or a metafile.
- **Role:** Connectors and Containers.
- **Layer:** the layers of the page. See [Put shapes on layers](topic:layers).

The ticks of one list add up, and ticks in two lists must both hold: Shapes and a layer select the shapes on that layer. **OK** is greyed until something is ticked.

## What is never selected {#never}

A click, a box, a loop, Select All and Select by Type pass over a shape on a locked layer, and over one that is only on hidden layers. While the drawing protects its shapes, a shape protected against selection is passed over too: see [Protect shapes from changes](topic:protect-shapes).

Selecting changes nothing in the drawing and adds no step to Undo.
