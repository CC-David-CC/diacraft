---
id: refresh-data
title: Refresh data from its file
summary: Refresh All reads a data set's file again and updates the linked shapes. Set how often and by which key, and settle shapes that lost their row.
keywords: refresh, refresh all, refresh data, configure refresh, automatic refresh, interval, autolink after refresh, change data source, unique identifier, key, overwrite user changes, show this dialog box on file open, trust, refresh reads, refresh conflicts, delete shape, keep shape, select matching row, ignore all conflicts, unable to connect, skip refresh, stop
site: no
---
A data set keeps a copy of the table you imported. **Refresh All** on the Data tab reads the file again, matches the rows to the old ones by their key, and brings the linked shapes up to date. Everything it does is one step of Undo. See [Data sets in a drawing](topic:data-sets#refresh) for the rules of a refresh, and for the commands a script or an agent uses.

## Refresh All {#refresh-all}

[Refresh All](ctl:RefreshMenu) refreshes every data set in the list of Refresh Data. Its menu holds:

- **Refresh All**: the same as the button.
- [Refresh Data...](ctl:DataRefreshDialog): opens the box that lists the data sets.
- [Autolink After Refresh](ctl:DataAutolinkAfterRefresh): a check item. While it is ticked, a refresh also links the rows it adds to shapes of the page that have no row of the data set yet, by the rules of your last Link Data. If the data set has no rules yet, the Automatic Link wizard opens once. See [Link shapes to rows of data](topic:link-data).

The button and the first two items are greyed until the drawing holds a data set. Autolink After Refresh needs only a drawing.

## The question before a file is read {#trust}

DiaCraft reads a file without asking only when you picked it since you started the program, by importing it or with Change Data Source. For any other file it asks first: **Refresh reads** the file's path, **Read it?** Choose **Read** to refresh that data set, or **Cancel** to read nothing of it. The answer holds for that file until you close DiaCraft, so two data sets that read one file ask once. A refresh by the clock never asks: a data set whose file you have not said yes to waits for a refresh you make yourself.

## The Refresh Data box {#dialog}

The list names each data set with the time it was last refreshed (in UTC) and how its last refresh went: **Completed**, or **Unable to connect** when its file could not be read. A press on **Data Source** at the head of the list changes the order of a refresh: the order of the tabs, then by name, then by name backwards.

- **Refresh** refreshes the data sets selected. It is greyed until one is selected. Hold Ctrl and press a row to select several.
- **Refresh All** refreshes every data set in the list.
- **Stop** is greyed: a refresh is done when its press returns.
- **Configure...** opens [Configure Refresh](topic:refresh-data#configure) for the data set selected. It is greyed until one is.
- **Show this dialog box on file open**: the box opens when a drawing with this ticked is opened. Nothing is read until you press Refresh. It is not available in the browser.
- **Close** closes the box. **Help** opens this topic.

When a data set cannot be read, its file is gone or the column of its key is no longer in it, a box names it and says why: **Skip Refresh** goes on. Nothing of that data set changes, and the list says **Unable to connect**.

In the browser DiaCraft cannot read a path, so Refresh opens the browser's file chooser for each data set in turn and reads the file you choose. Refreshing by the clock and showing the box when a drawing opens are off there.

## Configure Refresh {#configure}

[Configure Refresh](cmd:window.configureRefresh) sets how one data set refreshes. **OK** sends all of it as one step of Undo, Configure Data Refresh, and **Cancel** changes nothing.

- **Data Source** shows the name, the location, the range and the filter. **Change Data Source...** first warns that replacing the source might break existing shape links. Choose **OK** and the Data Selector opens on its file page: pick the file and, for a workbook, its sheet or range. Nothing is read until the next refresh, and the columns are matched by their names.
- **Refresh every**, with **Interval in minutes** from 1 to 1,440, makes DiaCraft refresh the data set while the drawing is open. The interval is greyed until the box is ticked. A refresh by the clock needs the file to be one you have said yes to, and is a step of Undo of its own.
- **Unique Identifier**: **Match by selected column values** with the columns that together tell the rows apart, or **Match by row order**. A file may fix the key, and then these are greyed.
- **Overwrite user changes to shape data** makes a refresh write a field you typed over too.

## Conflicts {#conflicts}

A refresh can leave shapes in conflict, and the **Refresh Conflicts** pane opens at the right to list them, unless the data set's file says it never shows the pane. Each shape is listed as the data set's name, a colon and the shape's name, under its page.

- **Delete Shape** deletes the shape selected, and **Delete All Listed Shapes** every shape whose row is gone.
- **Keep Shape** and **Keep All Listed Shapes** keep the shapes, with their values and no link. Undo offers Delete Conflict.
- **Automatically Link...** opens the Automatic Link wizard for the data set of the shape selected.
- **Select Matching Row...** is for a shape whose row now has the key of another row. It lists the rows the shape could belong to, and **OK** links it to the one you pick.
- **Ignore All Conflicts** unlinks every shape of such a row. They keep their values, and both rows stay.

Delete Shape, Keep Shape and Automatically Link... are greyed until you select a shape in the list. A shape on a locked layer is refreshed like any other, and Delete Shape does not delete a shape that a lock keeps.
