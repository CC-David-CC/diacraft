---
id: shape-data-window
title: The Shape Data window
summary: The Shape Data window lists the data fields of the shape selected and lets you type or choose their values, each with an editor of its type.
keywords: shape data, shape data window, data, fields, values, properties, enter data, list, date, date picker, calendar, today, boolean, true, false, new value, prompt, define shape data, shape data sets
description: Use DiaCraft's Shape Data window to read and type the values of a shape's data fields, from text and numbers to dates, lists and true or false values.
---
A shape's data is a list of fields, such as a name, a cost or a date, each with a value. The Shape Data window shows the fields of the shape selected and lets you change their values.

## Open the window {#open}

Choose one of:

- On the View tab, **Task Panes**, then [Shape Data](ctl:ShapeDataWindowShowHide).
- On the Data tab, [Shape Data Window](ctl:ShapeDataWindow).
- **Shape Data...** in a shape's right-click menu, under **Data**.

The window opens with the other panes at the right of the drawing area: see [Open and arrange the task panes](topic:task-panes). Its title names the shape, such as **Shape Data - Process.3**.

## What it shows {#shows}

One row for each field: its label at the left and its value at the right. Rest the pointer on a value to see the field's prompt, with its whole label when the label is cut short.

- With nothing selected, the title is **Shape Data - ThePage**, and the window says to select a shape: the page's own data is not shown yet.
- With several shapes selected, the window lists nothing and says to select one.
- A shape with no data says so: **Define Shape Data...** adds fields.

Hidden fields are not listed. To show one again, untick **Hidden** in Define Shape Data.

## Change a value {#change}

Each value has an editor of its field's type:

- **Text, a number, a date, a duration or a currency**: a box. It shows the value through the field's format. Type the new value, then press [Enter](key:Enter) or leave the box.
- **Boolean**: a list of **TRUE** and **FALSE**.
- **Fixed list**: a list of the field's items.
- **Variable list**: a list of the items and **New value...**, which turns the row into a box for a value the list does not have yet.

Each value you change is one step that [Undo](cmd:edit.undo) takes back. A value the field refuses, such as text in a number field, is refused in words under the field and in the status bar.

## Pick a date from a calendar {#date}

Click a date's value, and a button **...** appears beside its box. The button opens a calendar of the month the value is in. A date that was never set, and a value that holds only a time of day, open December 1899, where the calendar begins.

- Click a day to give the field that date. The value keeps the time of day it had.
- **Today** gives the field today's date.
- The two arrows beside the name of the month show the month before and the month after.
- Rest the pointer on a day to read its whole date in words.
- Days before 30 December 1899 are greyed: a date cannot hold them.

Press [Escape](key:Escape), or click outside the calendar, to close it and keep the value as it was.

Your system's region says which day a week begins on: Sunday in the United States, for example, and Monday in the United Kingdom. In the browser version the browser's language says it. The box beside the calendar always shows the month before the day, such as `3/12/2026` for 12 March 2026. You can still type a date there, month first or as `2026-03-12`.

## Add or change the fields {#define}

Right-click the window and choose **Define Shape Data...**, or choose the button of that name at the end of the list. See [Define a shape's data fields](topic:define-shape-data). To give the same fields to many shapes, choose **Shape Data Sets...** in the same menu: see [Shape data sets](topic:shape-data-sets).

The values can also show on the shape as a data graphic: see [Show a shape's data as a graphic](topic:data-graphics). Many shapes of DiaCraft's stencils come with fields: see [Use a shape's own menu and data](topic:shape-menu-and-data#data).
