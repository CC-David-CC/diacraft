---
id: shape-data
title: Keep data in a shape
summary: See and type a shape's data in the Shape Data window, add fields of your own of eight types, hide a field, and have a drop ask for its values.
keywords: shape data, data, fields, properties, custom properties, values, cost, owner, date, number, list, currency, duration, define shape data, ask on drop, hidden, shape data window
description: Keep facts such as a cost, an owner or a date in a shape: see and type them in the Shape Data window, add fields of your own and have a drop ask for values.
---
A shape can hold data as well as a picture: a cost, an owner, a date, a status. Each piece is a field with a label and a value. Many shapes of DiaCraft's stencils come with fields of their own, and you can add more. A field can be shown on the shape as text or as a data graphic.

## See and type a shape's data {#window}

1. Select one shape.
2. On the Data tab, tick [Shape Data Window](ctl:ShapeDataWindow). [Shape Data](ctl:ShapeDataWindowShowHide) in View, Task Panes does the same, and so does **Data**, **Shape Data...** on the shape's right-click menu.

The Shape Data window opens at the right of the drawing area, titled with the shape's name. It lists the shape's fields, each with a box for its value. Rest the pointer on a box to read the field's prompt.

- In a text box, type the value and press [Enter](key:Enter), or click elsewhere. If the text is no value of the field's type, the window says why under the box and nothing changes.
- A list or a true-or-false field is a drop-down. A list you can add to ends with **New value...**, which lets you type a new item.
- For a date, you can pick the day instead of typing it: click the box, then the button **...** that appears beside it. See [Pick a date from a calendar](topic:shape-data-window#date).

Each value is one step, so [Ctrl+Z](key:Cmd+Z) takes it back. With several shapes selected, the window lists none: select one. With a guide point selected, it names the point, which has no data.

## The kinds of value {#types}

| Type | You type |
|---|---|
| String | Any text |
| Number | A number, with a unit if you like: `3 in`, `25 mm` |
| Currency | An amount, with a code if you like: `$1,234.50`, `12.50 EUR` |
| Date | `3/4/2026`, `2026-03-04`, with a time if you like: `2:30 pm` |
| Duration | A number and a unit: `36 hours`, `30 min`, `2 d`, `1 week` |
| Boolean | TRUE or FALSE, from the drop-down |
| Fixed list | One of its items, from the drop-down |
| Variable list | One of its items, or a new one |

An empty box clears the field.

## Add or change fields {#define}

Choose **Define Shape Data...** on the window's button or right-click menu, or on the shape's own menu. The Define Shape Data dialog lists every field of the shape, hidden ones too. Choose **New** to add a field, give it a label and a type, and choose OK. There you can also give a field a format, a prompt, a sort key, and the boxes **Hidden** and **Ask on drop**. The changes are one step.

- A **hidden** field keeps its value and leaves the window.
- The fields are listed by their sort keys, then in the order they were made.
- When you drop a shape whose fields have **Ask on drop** ticked, DiaCraft asks for their values in a card at once.

A shape protected against changes to its data keeps its fields, though you can still type their values. See [Protect shapes from changes](topic:protect-shapes).

To give the same fields to many shapes at once, keep them as a shape data set. See [Shape data sets](topic:shape-data-sets).

## Show the data {#show}

[Data Graphics](ctl:DataGraphicCalloutsGallery) on the Data tab puts a graphic under the shape that shows a field. See [Show a shape's data as a graphic](topic:data-graphics). The fields of flowchart shapes are described in [Use a shape's own menu and data](topic:shape-menu-and-data).

## What is not available yet {#not-yet}

The page's own data is not available yet. A paste or a duplicate of a shape does not ask for its values. A date shows in the Western calendar whatever calendar the field names.
