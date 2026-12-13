---
id: define-shape-data
title: Define a shape's data fields
summary: The Define Shape Data dialog adds, changes, orders and removes a shape's data fields; Ask on drop makes a field ask for its value on a drop.
keywords: define shape data, shape data, fields, field, data, properties, label, name, type, format, list formats, value, prompt, sort key, move up, move down, developer mode, hidden, ask on drop, list, date, currency, calendar, language
description: Use DiaCraft's Define Shape Data dialog to add, change, order and remove the data fields of a shape, and to make a field ask for its value on a drop.
---
A shape's data is a list of fields, such as a cost, an owner or a date, each with a value. The Shape Data window shows the values and lets you type them; the Define Shape Data dialog says what fields there are. See [The Shape Data window](topic:shape-data-window).

## Open the dialog {#open}

Select one shape, then choose one of:

- **Define Shape Data...** in the shape's right-click menu, under **Data**.
- **Define Shape Data...** in the Shape Data window's right-click menu, or the button at the end of its list.

The same dialog changes the fields of a shape data set, from **Define...** in the Shape Data Sets window: see [Shape data sets](topic:shape-data-sets#change). Its title then names the set, and **OK** changes the set.

The dialog's title names the shape. Its list, **Fields**, holds every field of the shape, hidden ones too, in the order the Shape Data window lists them. A shape with no data says so: **New** adds a field.

## The boxes of a field {#boxes}

Choose a field in the list to see its boxes at the right:

| Box | What it holds |
|---|---|
| Label | The name the Shape Data window shows |
| Type | String, Number, Boolean, Fixed List, Variable List, Date, Duration or Currency |
| Language | The language of the value, from a list of every language by its English name. Type in the box at the top of the list to find one. A new field shows the drawing's language |
| Format | How the value is shown. Type your own, or choose **List formats** beside the box. For a list, its items, apart at semicolons |
| Calendar | For a date: Gregorian, or the calendar the file gave the field |
| Value | The field's value |
| Prompt | The tip the Shape Data window shows for the field |
| Hidden | Leaves the field out of the Shape Data window |
| Ask on drop | Asks for the value when the shape is dropped, as described below |

A box that does not apply to the type is greyed. **Language** applies to String, Fixed List, Variable List and Date, and **Calendar** to Date. **List formats** applies to every type but Boolean, Fixed List and Variable List.

**List formats** shows each format as an example, and the one you choose goes into the **Format** box: a string as typed, in capitals or in lower case; a number with an example in the drawing's unit, such as Floating pt (2.75); a date such as 1993-10-03; a duration in weeks, days, hours, minutes or seconds.

A type the file holds that DiaCraft does not know shows as **Unknown** with its number, and is kept unless you choose another.

## Add and remove fields {#fields}

**New** adds a field at the end of the list. **Delete** takes the chosen field away.

**OK** makes all your changes as one step that [Undo](cmd:edit.undo) takes back. A box you did not change is left as the file wrote it. When a value is refused, such as text in a number field, the dialog says so in words and stays open. **Cancel** or [Esc](key:Escape) changes nothing.

## Names and the order of fields {#developer-mode}

Tick **Run in developer mode** to see these. It is in File, Options, Advanced: see [Set DiaCraft's options](topic:options#advanced).

| Box or button | What it holds or does |
|---|---|
| Name | The name formulas use, as `Prop.` and the name. You type it for a new field; empty makes one from the label. An existing field's name cannot change |
| Sort key | The order of the fields: a field with a key comes first, in the order of the keys |
| Move Up, Move Down | Move the chosen field. DiaCraft then writes every field's sort key as its place in the list, 0001, 0002 and so on |

The list then shows each field's label, name and sort key. With developer mode off, DiaCraft makes a new field's name from its label.

## Ask on drop {#ask-on-drop}

When you drop a shape from the Shapes window and a field of it has **Ask on drop** ticked, a small **Shape Data** card asks for the values of those fields, each with an editor of its type. **OK** sets the values you typed, as a step of its own after the drop. **Cancel** leaves the shape as it was dropped. A shape you paste or duplicate does not ask yet.
