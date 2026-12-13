---
id: layer-properties
title: Set up layers and put shapes on them
summary: The Layer Properties dialog lists a page's layers to show, print, lock or colour them; Assign to Layer puts the shapes selected on layers.
keywords: layers, layer, layer properties, assign to layer, visible, print, active, lock, snap, glue, color, colour, transparency, new layer, rename layer, remove layer, unreferenced, group member layers
description: Use DiaCraft's Layer Properties dialog to show, print, lock and colour a page's layers, and Assign to Layer to put the shapes you select on one or more layers.
---
A layer is a named set of shapes on a page. You can hide every shape of a layer at once, keep it from printing, lock it, or give it one colour. A shape can be on several layers or on none. Both dialogs are on the Home tab, in the Editing group, under **Layers**.

## Layer Properties {#properties}

Choose [Layer Properties](ctl:LayerPropertiesDialog). The dialog lists the layers of the page on view, one row each:

| Column | What it does |
|---|---|
| Name | The layer's name |
| # | How many shapes are on the layer |
| Visible | Untick to hide the layer's shapes |
| Print | Untick to leave the layer's shapes out of printing |
| Active | New shapes go on the layer |
| Lock | The layer's shapes cannot be selected or changed, and it takes no new shapes |
| Snap, Glue | Other shapes may snap or glue to the layer's shapes |
| Color | The layer's shapes are drawn in the layer's colour |

A locked layer cannot be active: ticking **Lock** clears **Active**, and the Active box of a locked row is greyed.

Under the list:

- **New...** opens the [New Layer](#new) dialog. **Rename...** lets you type over the selected row's name. A name that is empty, the name of another layer of the page, or a name DiaCraft keeps for its own use is refused in words.
- **Remove** takes the selected layer away. When shapes are on it, DiaCraft asks first: **Delete the layer and its shapes**, **Delete the layer, keep the shapes** or **Cancel**.
- **Layer color** is a row of swatches, and **None**, for the selected layer. Ticking **Color** gives the layer the swatch last chosen. **Transparency** sets how much of the colour shows, from 0 to 100 percent.
- **Remove unreferenced layers** takes away, on **OK**, every layer of the page that has no shape.

Nothing changes until **Apply** or **OK**, which make all your changes as one step that [Undo](cmd:edit.undo) takes back. **Apply** is greyed until you change something. **Cancel** or [Esc](key:Escape) changes nothing.

## Assign to Layer {#assign}

Select the shapes, then choose [Assign to Layer](ctl:LayerDialog). The dialog is titled **Layer**, and the list **On layer(s):** has a box for each layer of the page:

- A tick means every shape selected is on the layer; an empty box, none is; a dash, only some are.
- Click a box to put all the shapes on the layer, or click a ticked box to take them all off it. A box with a dash that you leave alone changes nothing.
- **All** and **None** tick or clear every box; they are greyed while the list is empty. **New...** opens the [New Layer](#new) dialog, and the layer it names is ticked.
- **Preserve group member layers**: ticked, a group's own layers change and the shapes inside it keep theirs.

On a page that has no layer yet, [New Layer](#new) opens at once, so that you can name the first one.

A locked layer's box is greyed, since a locked layer takes no new shapes. **OK** makes the change as one step; **Cancel** changes nothing.

## New Layer {#new}

**New...** in either dialog opens **New Layer**. Type a name in **Layer name** and choose **OK**, or press [Enter](key:Enter). The layer joins the list of the dialog under it, and that dialog makes it with its own **OK** or **Apply**.

A name that is empty, the name of another layer of the page, or a name DiaCraft keeps for its own use is refused in words, and New Layer stays open. **Cancel** or [Esc](key:Escape) adds nothing.

## Layers and the other places {#elsewhere}

**Select by Type** can select the shapes of chosen layers: see [Select shapes by type, role or layer](topic:select-by-type). A shape on a locked layer is described in [Shapes locked against changes](topic:locked-shapes).
