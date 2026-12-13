---
id: shape-data-sets
title: Shape data sets
summary: A shape data set is a named list of data fields that you give to many shapes at once, and take away again by deleting the set.
keywords: shape data set, shape data sets, data set, fields, apply, properties, shape data, asset, define, rename, delete, remove existing data sets
description: Make a named set of data fields in DiaCraft's Shape Data Sets window, give it to many shapes at once, then change, rename or delete the set.
---
A shape data set is a named list of data fields, such as Owner and Cost, that the drawing keeps. You apply a set to shapes, and each of them gets its fields. See [The Shape Data window](topic:shape-data-window) for what a field is.

## Open the window {#open}

Right-click the [Shape Data window](topic:shape-data-window) and choose **Shape Data Sets...**. The **Shape Data Sets** window opens with the other panes at the right of the drawing area. It lists the drawing's sets under **Shape data sets in document**.

## Make a set {#make}

1. To copy a shape's fields, select that shape first.
2. Choose **Add...**.
3. Type a name. Each set of a drawing has its own name, with no semicolon in it.
4. Choose where the fields come from.
5. Choose **OK**.

The choices for the fields are:

- **Create a new set**: one text field, Property1.
- **Create a new set from the selected shape**: a copy of the shape's fields, with their values. It is greyed unless one shape is selected.
- **Create a new set from an existing set**: a copy of the set you pick under **Existing set**.

If you leave the name empty, a message says that a name is required.

## Apply sets to shapes {#apply}

1. Select the shapes.
2. Tick each set you want.
3. Choose **Apply**. One step of [Undo](cmd:edit.undo) takes it back.

The choices under the list stay greyed until a set is ticked, and **Apply** also until a shape is selected. **Shapes selected in stencil** is not available yet.

- A field the shape already has from the set takes the set's label, type, format and other settings again, and keeps its value. So does a field of the shape's own with the same row name and label as one of the set's.
- If the shape uses the row name for a field with another label, both fields stay, each with its label and value. The set's field gets a new row name with a number after it, such as Row_1_2. Formulas and the ShapeSheet use the row name.
- When two ticked sets have a field with the same row name and label, the set listed first gives it. If the labels differ, the shape gets both fields.
- With **Remove existing data sets** ticked, the fields of the sets the shapes had before are taken away. The fields you added to a shape yourself stay.
- A shape that is protected against changes to its Shape Data definitions stops the whole Apply: see [Shapes the sets cannot change](#protected).

## Change a set {#change}

Click a set's name to choose it. Then:

- **Define...** opens [Define a shape's data fields](topic:define-shape-data) on the set's own fields. Changing a set does not change the shapes that have it: apply it again for that.
- **Rename** turns the name into a box. Type the new name and press [Enter](key:Enter), or press [Escape](key:Escape) to keep the old one.

## Delete a set {#delete}

Choose the set, choose **Delete** and answer **Yes**. The set leaves the drawing, and the fields it gave away leave the shapes that have it. Their other fields stay. One step of [Undo](cmd:edit.undo) puts everything back.

If a shape that has the set is protected, **Delete** shows a message instead of the question: see [Shapes the sets cannot change](#protected).

## Shapes the sets cannot change {#protected}

A shape can be protected against changes to its Shape Data definitions. In the ShapeSheet, the Protection section of the shape holds the lock, `LockCustProp`. A set cannot give fields to such a shape, and cannot take them away.

- **Apply** with one such shape selected, among others or alone, shows the message **Shape Data definitions are protected**. No shape gets a field.
- **Delete** on a set that such a shape has shows the same message, and does not ask Yes or No. The set stays in the list, and every shape keeps its fields.

Choose **OK** to close the message. Nothing changed, so there is nothing to undo. To go on, set `LockCustProp` to 0 in the ShapeSheet of each protected shape, or leave those shapes out. See [Shapes locked against changes](topic:locked-shapes#data).

## Sets in your files {#files}

The sets are saved with the drawing, as a VSDX file, an OpenDocument drawing (.odg) or a DiaCraft drawing, and come back when you open it again. A flat OpenDocument file (.fodg) does not keep them.

## Programs {#programs}

A program does the same with [Add Shape Data Set](cmd:shapedata.set_add), [Define Shape Data Set](cmd:shapedata.set_define), [Rename Shape Data Set](cmd:shapedata.set_rename), [Apply Shape Data Set](cmd:shapedata.set_apply) and [Delete Shape Data Set](cmd:shapedata.set_delete).
