---
id: layers
title: Put shapes on layers
summary: Use a page's layers to show, hide, lock, print or colour groups of shapes together, and put shapes on them with Assign to Layer.
keywords: layers, layer, assign to layer, layer properties, hide, show, visible, lock, print, active, snap, glue, colour, color, overlay
description: Put shapes on a page's layers in DiaCraft, then show or hide, lock, print or colour all the shapes of a layer at once from Home, Editing, Layers.
---
A layer is a named set of shapes on a page, such as walls, furniture and wiring on a floor plan. The shapes of a layer can be hidden, locked or left off the printout together, while the rest of the page stays as it is. Each page has layers of its own, and a shape can be on several layers or on none.

Some stencils put the shapes you drop on layers of their own: the page gets those layers the first time.

## Put shapes on a layer {#assign}

1. Select the shapes.
2. Open [Layers](ctl:LayersMenu) in Home, Editing, and choose [Assign to Layer](ctl:LayerDialog).
3. Tick the layers the shapes should be on, and clear the others. A box is mixed when only some of the shapes are on that layer. **All** and **None** tick or clear every box, and **New...** asks for the name of a new layer and ticks it. On a page with no layer yet, DiaCraft asks for the first name at once.
4. Choose **OK**.

For a group, **Preserve group member layers** keeps the layers of the shapes inside it; clear it to put them on the group's layers too.

OK makes all the changes in one step of Undo, and **Cancel** or [Esc](key:Escape) makes none.

## Set what a layer does {#properties}

[Layer Properties](ctl:LayerPropertiesDialog) lists the layers of the page, with the number of shapes on each, and a box for each setting:

| Setting | When it is ticked |
|---|---|
| **Visible** | The layer's shapes are drawn. A shape is hidden only when every layer it is on is hidden. |
| **Print** | The layer's shapes print. |
| **Active** | New shapes you draw, drop or connect go on this layer. A locked layer cannot be active. |
| **Lock** | The layer's shapes cannot be selected, moved or changed, and no new shape joins the layer. |
| **Snap** | Other shapes snap to the layer's shapes. |
| **Glue** | Connectors glue to the layer's shapes. |
| **Color** | The layer's shapes are drawn in the layer's colour, at its transparency. |

The dialog also adds, renames and removes layers. When you remove a layer that has shapes, it asks first. Tick **Remove unreferenced layers** to remove every layer no shape is on. **Apply** makes the changes and keeps the dialog open (it is greyed until you change something); OK makes them and closes it.

## What a locked or hidden layer does {#effects}

- A click, a box dragged round shapes and Select All pass over a shape on a locked layer, and over one that is only on hidden layers.
- A command refuses to change a shape on a locked layer, and says which layer to unlock.
- A group with a shape on a locked layer inside it is not deleted or ungrouped.
- A connector on a locked layer keeps its route when the shapes it joins move.

A drawing keeps its layers when you save it as a .diacraft, .vsdx or .odg file.

## Not available yet {#later}

A shape's right-click menu has no Assign to Layer, and a layer's colour is chosen from sixteen colours and **None**, with no other colour box.
