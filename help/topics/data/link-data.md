---
id: link-data
title: Link shapes to rows of data
summary: Link Data matches the rows of a data set to shapes by what they say, Unlink from Row takes a link away, and DiaCraft asks before a link takes another's place.
keywords: link data, automatic link, link rows to shapes, unlink from row, replace link, data column, shape field, shape text, shape name, data set, external data
site: no
---
A linked shape holds the values of one row of a data set as Shape Data fields. Link Data links many shapes at once by matching what they say to a column of the data. It works on the data sets a drawing holds: to bring one in, see [Import data from a file](topic:import-data).

## Link many shapes at once {#wizard}

1. Give each shape the words that name its row: its text, its name or a Shape Data field. For example, each box of a network drawing says the number of a device, and a column of the data holds the same numbers.
2. Select the shapes to link, or nothing to look at the whole page.
3. On the Data tab, choose [Link Data](ctl:DataAutomaticallyLink). It is greyed until the drawing holds a data set.
4. Choose **All shapes on this page** or **Selected shapes**, then **Next**.
5. Say which **Data Column** equals which **Shape Field**: **Shape text**, **Shape name** or one of the fields the shapes have. **and** adds another condition, and every condition must match. **Delete** takes one away.
6. Leave **Replace existing links** ticked to move linked shapes to the rows they match now, or clear it to leave their links.
7. Choose **Finish**. The status bar says how many shapes were linked.

The two values must be the same, capitals and spaces included. A shape that matches two rows takes the first, and a shape that matches none stays as it was. All the links are one step of Undo. The next time, the wizard starts with the conditions you used last.

## When a shape has a link already {#replace}

A shape holds one row of each data set. When a link would take the place of another, the data set's rule decides: always replace, never replace, or ask first, which is what a new data set does. Choose the rule in [Source Properties](topic:external-data-window#source-properties). When DiaCraft asks, **Yes** makes the new link and **No** leaves the old one. [Link to Selected Shapes](cmd:window.linkRow) links one row to the shapes selected in this way. A row dragged from the [External Data window](topic:external-data-window#drag) onto a shape asks the same question.

## Take a link away {#unlink}

Right-click a linked shape and choose **Data**, then **Unlink from Row**. It takes the links of every shape selected. The shapes keep their fields and values, but nothing refreshes them any more. It is greyed while no shape selected is linked. A script or an agent can use [Unlink from Row](cmd:window.unlinkFromRow) too.

To take the links away from rows instead, select the rows in [the External Data window](topic:external-data-window), right-click one and choose **Unlink**. Every link of those rows goes, as one step of Undo, and the rows and the shapes stay. The menu of a row also has **Link to Selected Shapes**, which links the row in focus to the shapes selected.
