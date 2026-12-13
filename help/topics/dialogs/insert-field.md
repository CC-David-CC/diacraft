---
id: insert-field
title: Insert a field into text
summary: The Field dialog puts a field into a shape's text: a date, the page's name or number, a shape's data or size, or a formula, kept up to date.
keywords: field, fields, insert field, date, time, page number, page name, shape data, document info, geometry, object info, user-defined cells, custom formula, data format, sample
description: Use DiaCraft's Field dialog to put a date, a page number, a shape's data or size, or a formula into a shape's text, and choose how the field is shown.
---
A field is a part of a shape's text that DiaCraft fills in for you: today's date, the name of the page, a value of the shape's data, its width. The field shows the value now, and changes when the value does.

## Where the field goes {#where}

- With a shape's text open for typing, put the caret where the field goes. What you typed is kept, the field goes at the caret, and the text opens again after it.
- With one shape selected and its text not open, the field goes at the end of its text.

With neither, **Field** is greyed.

## Insert a field {#insert}

1. On the Insert tab, in the Text group, choose [Field](ctl:FieldInsert).
2. In **Category**, choose the kind of field: Custom Formula, Date/Time, Document Info, Geometry, Object Info, Page Info, Shape Data or User-defined Cells.
3. In **Field name**, choose the field. For Custom Formula, type a ShapeSheet formula in the **Custom formula** box instead. A category with nothing to offer for this shape says so.
4. In **Data Format**, choose how the value is shown: the formats offered depend on the field, dates, numbers or text, and **Default** keeps the field's own.
5. **Sample data format** shows how the field will look. Choose **OK**.

The field is one step that [Undo](cmd:edit.undo) takes back. **Cancel** or [Esc](key:Escape) inserts nothing. When the formula gives an error, the dialog says so in words and stays open.

## Fields that need data {#data}

A Shape Data field shows a value of the shape's own data. Fill in the values in [The Shape Data window](topic:shape-data-window), and add fields as [Define a shape's data fields](topic:define-shape-data) says. A User-defined Cells field shows a cell of the shape's sheet: see [The ShapeSheet window](topic:shapesheet-window).
