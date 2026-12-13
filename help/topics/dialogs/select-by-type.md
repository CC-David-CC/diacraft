---
id: select-by-type
title: Select shapes by type, role or layer
summary: The Select by Type dialog selects every shape of the page on view that is of the types, the roles and on the layers you tick.
keywords: select by type, select, selection, type, role, layer, shapes, groups, guides, ole objects, metafiles, bitmaps, pictures, ink, connectors, containers, select all
description: Use DiaCraft's Select by Type dialog to select every shape on a page that is of a kind you tick: groups, pictures, guides, connectors, containers or a layer.
---
Select by Type selects many shapes at once by what they are, so that you can move, format or delete them together. It looks at the page on view.

## Select shapes by type {#select}

1. On the Home tab, in the Editing group, choose **Select**, then [Select by Type](ctl:SelectByTypeDialog).
2. Tick what you want in the three lists:
  - **Shape type**: Shapes, Groups, Guides, OLE objects, Metafiles, Bitmaps and Ink objects. A metafile and a bitmap are kinds of picture.
  - **Role**: Connectors and Containers.
  - **Layer**: the layers of the page. When the page has none, the list says so.
3. Choose **OK**.

**OK** is greyed until you tick something. **Cancel** or [Esc](key:Escape) selects nothing, and [Enter](key:Enter) is OK. The selection is all the dialog changes: nothing in the drawing is edited, and the undo list is not touched.

## Select a guide {#guides}

Tick **Guides** to select every guide of the page, guide points and lines together. This is how you take hold of a [guide point](topic:show-and-hide#guide-points), which a click does not select. Press [Delete](key:Delete) to remove all the selected guides in one step; one Undo brings them all back. A shape that is held to a guide stays where it is when the guide is removed, no longer held, and one Undo brings the guides and the hold back. Drag one of the selected guides and they all move by the same distance, in one step; a line moves across its own direction only. Tick **Shapes** as well to select the shapes with the guides: Delete then removes both in one step, and the commands for shapes act on the shapes alone. [Size & Position](ctl:SizeAndPositionWindow) says how many shapes and guides are selected.

## How the lists combine {#combine}

A shape is selected when it matches each list in which you ticked something: one of the ticked types, and one of the ticked roles, and one of the ticked layers. A list with nothing ticked asks nothing. So Groups with a layer named Notes selects the groups on Notes, and Containers alone selects every container.

The dialog looks only at the shapes at the top of the page, not inside groups: a shape in a group is never selected on its own.

## What is passed over {#passed-over}

- A shape on a locked layer, or only on hidden layers, is never selected.
- A shape locked against selection is passed over while the drawing protects its shapes. See [Protect shapes from changes](topic:protect-shapes).
- On a page with more shapes than one selection reads, the status bar says how many were left out; the commands of the ribbon still reach them.

## Other ways to select {#other-ways}

[Select All](ctl:SelectAll) selects every shape of the page. [Area Select](ctl:AreaSelect) and [Lasso Select](ctl:LassoSelect) select what you draw round; with **Select shapes partially within area** ticked in Options, they also take the shapes they touch. See [Set DiaCraft's options](topic:options#advanced).
