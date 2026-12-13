---
id: shape-reports
title: List the shapes of a page in a report
summary: Run one of ten reports on the page, as a table or a CSV file: count its shapes by master, or list its doors, assets, equipment, valves and more.
keywords: report, shape report, schedule, door schedule, window schedule, equipment list, valve list, table, inventory, count shapes, bill of materials, quantity, master name, shape data, csv, spreadsheet, export, comma separated
site: no
---
A shape report lists the shapes of one kind on the page, with their text and their Shape Data, one row each, or, in the Inventory report, counts all the shapes of the page by the master they come from. DiaCraft places the list on the page as a table that you can move, restyle and type in, or writes it as a CSV file that a spreadsheet opens.

## Run a report

1. Go to the page you want listed.
2. Choose Review, then [Shape Reports](ctl:ShapeReports).
3. Choose a report. The dialog opens on Inventory, and shows what the report chosen lists and its columns.
4. Choose **Run**. The Run Report step opens.
5. Under **Select report format**, leave **Table on the page** or choose **CSV file**, then choose **OK**.

A table appears in the middle of the page and is selected. One undo step takes it back. If nothing on the page is of the report's kind, the step says so and the page stays as it was. Cancel goes back to the list; Escape does the same, and a second Escape closes the dialog.

## Write a report as a CSV file {#csv}

Choose **CSV file** in the Run Report step to write the rows of the report to a file instead of placing a table.

- **Save report as** holds the file's name. It starts as the report's name with `.csv`, in the folder of your drawing's file or the folder you last wrote a report to. Type another name, or choose **Browse** to pick the place with the system's Save dialog. A name without a type gets `.csv`. Another type is refused, because a report is written as CSV and nothing else.
- **Separator** is a comma (the default), a semicolon or a tab. Choose the semicolon if your spreadsheet uses a comma as its decimal mark.
- **Pages** is **This page** (the page on view) or **All pages**. With all pages the file gets a first column, **Page**, with the name of each shape's page. Background pages are not read.

When the file is written the status bar says "Exported name.csv: 3 rows." The drawing is not changed, and writing a report is not an undo step. A file of the same name is replaced after you choose OK a second time. A report that matches no shape writes no file.

In the browser the file is handed to you as a download, or written to the file you chose where the browser can do that.

### What is in the file {#csv-file}

- The file is UTF-8 and begins with a byte order mark, so that a spreadsheet opens it correctly in any language setting.
- The first line holds the headings of the report's columns. Every line ends with a carriage return and a line feed, the last one too.
- A cell is the text the table would show, not cut at 160 characters. A cell of more than 32,767 characters, the most a spreadsheet's cell holds, ends in an ellipsis, and the run says how many were cut.
- A cell that holds the separator, a double quote or a line break, or begins or ends with a blank, is put in double quotes, and a quote inside it is written twice.
- A cell that a spreadsheet would run as a formula (it begins with `=`, `+`, `-`, `@` or a tab, and is not a plain number such as `-5`) gets a single quote before it, so it shows as the text it is. The run says how many cells were changed so.

Programs can write the same file with [Export Shape Report to CSV](cmd:report.export), and `diacraft-cli report` does it from a terminal.

## Count the shapes of a page {#inventory}

The **Inventory** report counts the shapes of the page by the master each one comes from: one row for each master's name, under **Master Name**, with how many shapes of it the page holds, under **Quantity**. Use it for a bill of materials: how many valves, breakers or chairs a plan holds.

- The rows go by name from A to Z. A name is read as text, so "16-Point Star" comes before "5-Point Star", and two names that differ only in capital letters are two rows, next to each other.
- Shapes that come from no master share one last row, whose Master Name is empty: groups you made, connectors drawn with the Connector tool, shapes you drew, guides and pictures.
- The shapes inside a group you made count one by one, and the group counts too. A shape that comes from a master counts once, even when it is made of several parts.
- Masters of the same name, brought in from two stencils say, share one row.
- Report tables are not counted, nor the shapes of a background page. A shape on a hidden layer counts.
- There is no total row.

A CSV file of the Inventory has the two columns. With **All pages** it has a **Page** column first, and one line for each page and name. A table on the page keeps 500 rows; a CSV file keeps every name.

## The reports {#list}

| Report | Lists the shapes whose data says they are |
|---|---|
| Inventory | every shape on the page, counted by its master |
| Door schedule | doors |
| Window schedule | windows |
| Space report | spaces |
| Asset report | furniture, equipment, computers and printers |
| Move report | the same assets, with the space each belongs to |
| Equipment list | process equipment |
| Pipeline list | pipelines |
| Valve list | valves |
| Instrument list | instruments |

Each report but the Inventory lists the shape's text first, then the Shape Data fields of its kind in a fixed order. A field that is hidden on a shape is left empty, except the space an asset belongs to in the Move report. These columns are DiaCraft's own choice and may change.

The four lists for process drawings each start with **Displayed Text**, which is always there. In the Equipment, Pipeline and Instrument lists it is the shape's text or, when the shape has none, its tag, such as **E-1**; in the Valve list it is the valve's text, also when no valve has any. The Equipment list goes on with **Description**, **Manufacturer**, **Material** and **Model**. The Pipeline list goes on with **Description**, **Line Size**, **Schedule**, **Design Pressure**, **Design Temperature** and **Quantity**, which is 1 for each pipeline. The Instrument list goes on with **Description**, **Connection Size**, **Service**, **Manufacturer** and **Model**. The Valve list goes on with **Description**, **Line Size**, **Valve Class**, **Manufacturer** and **Model**. None of them has a tag column, and a field that holds nothing stays empty.

## Drop a report shape {#drop}

The floor plan and process stencils have report shapes, such as Door schedule and Equipment list. Dropping one runs its report: the table lands where you drop it, and the report shape itself is not added. If nothing matches, the status bar says so.

## Limits {#limits}

A table reads at most 20,000 shapes of the page, groups and their members included, and lists at most 500 rows. A cell of a table holds at most 160 characters of plain text.

A CSV file reads at most 20,000 shapes on a page and 200,000 in all, and holds at most 100,000 records and 64 MiB. When a report stops at a limit, it says so.

A report's own table is never listed by a later report.

## What is not available yet {#not-yet}

You cannot make, change, remove or browse for report definitions yet. A report cannot be written to a workbook, a web page or an XML file (a CSV file opens in a spreadsheet), and you cannot choose subtotals, grouping or sorting yourself. Programs can run a report with [Run Shape Report](cmd:report.run) and list the reports with [List Shape Reports](cmd:report.list).
