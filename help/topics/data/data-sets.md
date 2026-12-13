---
id: data-sets
title: Data sets in a drawing
summary: A drawing keeps tables as data sets and saves them. You can import one and link shapes to its rows; a script or an agent can refresh and change it too.
keywords: data set, data sets, external data, import data, import, csv, workbook, xlsx, rows, columns, link data, link rows to shapes, unlink, create shapes from data, refresh data, configure refresh, refresh conflicts, change data source, automatic refresh, rename data set, remove data set, column settings, script, mcp, command line
site: no
---
A data set is a table that a drawing keeps with it: its columns, its rows and the links from rows to shapes. You import a file into a data set with Quick Import or Custom Import (see [Import data from a file](topic:import-data)), and [the External Data window](topic:external-data-window) lists its rows. Quick Import also links rows to the shapes whose text is a value of the data, and [Link Data](ctl:DataAutomaticallyLink) links shapes by their text, name or Shape Data (see [Link shapes to rows of data](topic:link-data)). A script or an agent can import, read and change the data sets of a drawing too, link their rows to shapes, make shapes from rows and refresh them from their files. The window has no button for refreshing yet.

## Import a file {#import}

[Import Data](cmd:data.import) makes a data set from a file on your computer: a text file (`.csv`, `.tsv` or `.txt`) or a workbook (`.xlsx` or `.xlsm`) of at most 16 MiB. Older workbooks (`.xls`, `.xlsb` and `.xlw`) are not read: save them as `.xlsx` first.

- A data set from a workbook's sheet is named after the sheet. A data set from a text file is named after the file, and one from a named range after the file and the range. A name that another data set has gets a number.
- For a workbook it takes the first sheet, or the sheet, named range or range that you give, such as `Sheet1!A1:D20`.
- For a text file it tells the delimiter and the encoding from the file, and you can give either.
- The first row holds the headings, unless you say that it does not. A heading that is empty is named after its place, such as `F2`, and a repeated heading gets a number, such as `Cost1`.
- Each column gets a type from its values: number, date, true or false, or text. A code that starts with a zero, such as `007`, stays text.
- A key tells the rows apart when the file is read again. DiaCraft takes the first column whose values are all there and all different, else the order of the rows, unless you give the key.
- You can keep only some of the columns and rows.
- The import is one step of Undo.

[Preview Data Import](cmd:data.preview) reads a file the same way and shows what an import would make: the sheets and ranges, the headings and types, the first 20 rows (or as many as you ask for) and the key. It changes nothing.

## Saved with the drawing {#saved}

The data sets are saved in the drawing, with their rows, their links and their settings, in a `.diacraft`, `.vsdx` or `.odg` file. DiaCraft also reads the data sets of a `.vsdx` drawing that another program saved. Opening a drawing never opens the file or the database a data set came from.

Some data sets are read only, for example one that comes from a database or from a query. DiaCraft saves their rows as they were.

## Read the data sets {#read}

- [Data Sets](cmd:data.sets) lists each data set of the drawing: its name, the file it came from, its columns, how many rows it has, how many of them are linked and its settings.
- [Data Set Rows](cmd:data.rows) reads the rows of one data set, a part at a time, with the shapes linked to each row.

The commands below, from linking to the tabs, are greyed until the drawing holds a data set.

## Link a row to shapes {#link}

[Link Row to Shape](cmd:data.link) links one row to one or more shapes. Each shape takes a Shape Data field for every column that shows, named after the column. A field the shape already has with the column's heading takes the value instead of a new one. If a shape already has fields of another data set with the same names, the new fields get a number after the name.

A shape holds one row of a data set, and can hold rows of several data sets. If a shape already has another row of the set, the data set's rule decides: replace it, keep it, or ask, which means the command needs to be told to replace it.

A shape that has no data graphic gets one. If another shape on the page is linked to the same row and has a data graphic, the new shape gets the same one. If more than one such shape has a data graphic, the first of them on the page gives it. Otherwise the new shape gets the design you used last on the page, or a bar for the first number column, or the text of the first column.

If you copy or duplicate a linked shape, the copy is linked to the same row. Deleting a shape takes its link away, and Undo brings it back. If you type a new value into a linked field, that field stops following the data, so a later refresh keeps what you typed.

## Link many shapes at once {#autolink}

[Link Data](cmd:data.autolink) matches rows to shapes by what they say. You choose which column must equal the shape's text, its name or a Shape Data field with a certain label; with two or more rules, all must match. A shape that matches two rows takes the first. Capitals and spaces must match exactly. It looks at the shapes you name, or at every shape on the page, and by default replaces the links shapes already have.

## Unlink {#unlink}

[Unlink](cmd:data.unlink) takes links away, from the shapes you name or from the rows you name. The shapes keep their fields and values, but nothing refreshes them any more.

## Make shapes from rows {#create}

[Create Shapes from Data](cmd:data.create_shapes) draws one shape for each row you name and links it to its row. It uses the Rectangle unless you name another master, and puts each shape a little down and to the right of the one before. The shapes get the data graphic of a shape already linked to the same row, or else one named after the data set, with a flag for each of the first five values of its first text column and a progress bar of its last number column. All of them are one step of Undo.

## Refresh from the file {#refresh}

In the window, Refresh All on the Data tab does this: see [Refresh data from its file](topic:refresh-data). [Refresh Data](cmd:data.refresh) reads the file of a data set again and brings the drawing up to date. It refreshes every data set, or the ones you name, and all its changes are one step of Undo.

- The key matches the rows. A row with the same key keeps its links, even if the file now lists it somewhere else. With the order of the rows as the key, the third row of the file is always row 3.
- A linked field takes the new value. A field you typed over keeps your value, unless the data set overwrites your changes. A field that `GUARD` protects never changes.
- A shape on a locked layer takes the new values like any other.
- A column that is gone from the file reads blank. A column the file has gained is not added. If a column of the key is gone, nothing changes and the answer says so.
- New rows are not linked, unless you ask for them to be (Autolink After Refresh). DiaCraft then uses the rules of your last Link Data.

DiaCraft reads a file without asking only if you picked it since you started the program, by importing it or with Change Data Source. For any other file, the command answers that it needs your permission and reads nothing until you give it. In the web version DiaCraft holds only the file's name, so you give the file again.

## Settings of a refresh {#configure-refresh}

[Configure Refresh](cmd:data.configure_refresh) sets these for one data set, as one step of Undo:

- How often it is due to refresh: every 1 to 1,440 minutes, or never.
- Whether a refresh overwrites what you typed into linked fields.
- The key: one or more columns, or the order of the rows.
- Another file to read (Change Data Source). The next refresh reads it, and the links stay where the key matches.

[Data Refresh Status](cmd:data.refresh_status) lists each data set with its file, whether DiaCraft may read it without asking and whether it is due.

## Conflicts {#conflicts}

A refresh can leave shapes in conflict. [Refresh Conflicts](cmd:data.conflicts) lists them, and [Resolve Conflict](cmd:data.resolve) settles them:

- The row of a shape is gone from the file. Delete the shape, or keep it. A kept shape keeps its values, with no link.
- Two rows now have the same key, so DiaCraft cannot tell which one belongs to the shape. Pick the row, or ignore all the conflicts of this kind: those shapes keep their values and lose their links, and both rows stay.

Each choice is one step of Undo. Undoing a refresh takes its conflicts away too.

## Rename or remove a data set {#remove}

[Data Set Settings](cmd:data.set) does one thing at a time:

- It renames a data set. No two data sets have the same name, even in other capitals.
- It removes a data set. The shapes stay, with the data they took from it, but nothing refreshes that data any more. One Undo brings the data set back with its links.
- It says what happens when you link a row to a shape that already has a row of the same data set: never replace it, always replace it, or ask first, which is what a new data set does.

## Change a column {#columns}

[Column Settings](cmd:data.columns) changes a column: the name it shows, or its name from the file again; whether it shows; its place; its width, from 16 to 2,000 pixels; or its type, with the unit, currency, calendar, language or link mark that goes with the type. No two columns of a data set show the same name. The changes you make at once are one step of Undo. In the window, the same changes are in [The External Data window](topic:external-data-window#column-settings).

Linked shapes follow the column. A new name relabels their fields. Hiding a column takes away the fields that linking made, and showing it brings them back. A new type, unit or currency changes the fields and their values.

## The tabs and the sort {#view}

[External Data View](cmd:data.view) keeps the order of the data sets' tabs, the one in front, how each is sorted and whether the drawing shows Refresh Data when it opens. Changing these is not a step of Undo, as for other view settings.

## Limits {#limits}

A drawing holds up to 64 data sets, and a data set up to 256 columns and 16,384 rows. A row can be linked to up to 4,096 shapes, and one command links, unlinks or creates up to 4,096 shapes.
