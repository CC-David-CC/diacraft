---
id: import-data
title: Import data from a file
summary: Bring a workbook or a text file into a drawing with Quick Import or Custom Import on the Data tab.
keywords: import data, quick import, custom import, data selector, csv, text file, workbook, excel, xlsx, external data, link data, select columns, select rows, custom range, delimiter, encoding, key
site: no
---
You can bring a table from a file on your computer into a drawing, where it becomes a [data set](topic:data-sets). On the Data tab, in External Data, **Quick Import** does it in one step and **Custom Import** lets you choose what to take. DiaCraft reads text files (`.csv`, `.tsv` and `.txt`) and workbooks (`.xlsx` and `.xlsm`) of at most 16 MiB. Save an older workbook (`.xls`, `.xlsb` or `.xlw`) as `.xlsx` first.

## Quick Import {#quick}

1. Choose [Quick Import](ctl:QuickDataLinkDataToShapes).
2. Type the path of the file in **Workbook**, or choose **Browse...**. The arrow beside the box lists the files you imported before, newest first, up to 10. DiaCraft keeps the list for the next time you start it: see [The files you imported before](#files).
3. Choose **Done**.

A second box shows four steps: DiaCraft reads the file, imports its rows, links rows to shapes and shows their data on them. A step that cannot be done says **Skipped** and why. Choose **Done** or **Close**.

DiaCraft links rows to the shapes on the page you are looking at whose text is exactly a value in the data, using the first column from the left that has such a value, and shows each linked shape's data on it. When no shape matches, the last two steps say **Skipped**.

If the file cannot be imported, DiaCraft says why, changes nothing and offers **Custom Import**.

## Custom Import {#selector}

[Custom Import](ctl:DataLinkDataToShapes) opens the Data Selector. **Next >** and **< Back** move between its pages, and **Finish** imports with the choices made so far.

1. Choose **Excel workbook** or **Text file (CSV)**. The other sources are greyed: DiaCraft reads files only.
2. Type the file's path or choose **Browse...**. The arrow beside the box lists the files you imported before, as in Quick Import. **Finish** here takes the first worksheet of a workbook, or the whole of a text file.
3. For a workbook, choose a worksheet or a named range, or choose **Select Custom Range...** and drag over the cells, headings included, or type a range such as `A1:D20`. For a text file, check the delimiter (**Comma**, **Semicolon**, **Tab** or **Other**) and the encoding, with the first rows shown under them. Both pages have **First row of data contains column headings**, ticked at first.
4. **Select Columns...** and **Select Rows...** choose what to import. All are ticked at first. **Select All** and **Clear All** tick or clear every row.
5. Say how DiaCraft tells the rows apart when the data is read again: by the values of one or more columns, or by the order of the rows. The column DiaCraft suggests is ticked and marked **(Recommended)**.

Custom Import links nothing to shapes by itself.

## What you get {#result}

- A data set from a workbook's sheet is named after the sheet. A data set from a text file is named after the file, and one from a named range after the file and the range. A name that another data set has gets a number.
- [The External Data window](topic:external-data-window) opens and lists its rows.
- The import is one step of Undo.

In the browser version, **Browse...** opens the browser's file chooser, the box shows the file's name, and DiaCraft keeps only the name with the data set. The arrow lists no files there. See [Data sets in a drawing](topic:data-sets) for what you can do with a data set.

## The files you imported before {#files}

The list under the arrow of the path box is yours, and stays on this computer. DiaCraft keeps it with your settings, in `config.toml` in DiaCraft's settings folder, and with `DIACRAFT_NO_PREFS` set only until you close it. DiaCraft sends the list nowhere and writes no path from it into a drawing, an export or its log. A data set keeps the location of its own file in the drawing, so that a refresh can read the file again: see [Refresh data](topic:refresh-data).
