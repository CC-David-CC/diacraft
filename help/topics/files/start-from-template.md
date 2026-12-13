---
id: start-from-template
title: Start a drawing from a template
summary: Start a new drawing from the File view, blank or from a template, and read what each template's picture shows.
keywords: new, template, blank, drawing, flowchart, network, org chart, swimlanes, create, gallery
site: no
---
A template gives a new drawing its page, its theme if it has one, and the stencils its kind of diagram needs. Some templates also put a first shape or frame on the page.

## Start a drawing

1. Open the File view and choose New.
2. Choose a tile from Featured, or open Templates and select a category. Its detail opens, with the name, the category, a description, a larger picture and the page size.
3. Select Metric Units or US Units when both are offered. The page size changes to match. A detail opens on the units of the last drawing you made from a template since DiaCraft started, and before that on your system's units. A choice counts only when you choose Create.
4. Choose a variant when the detail shows tiles under its picture. The name at the top of the detail follows your choice. [Cross-functional flowcharts](topic:cross-functional-flowcharts#start) has four.
5. Choose Create.

DiaCraft asks about unsaved changes first. Choose Close, or press [Escape](key:Escape), to go back to the gallery and make nothing.

Blank Drawing starts with an empty portrait page and the Basic Shapes stencil. [New drawing](key:Cmd+N) starts one in the regional units. Use File, New to choose the units yourself.

Opening a template file also starts a new drawing made from it. The template file itself is not changed.

## Find a template {#search}

Type in the box above the tiles, where **Search templates** shows until you type, to filter the local catalogue by name, category, description, ID or keyword. Every search word must match the beginning of a word, and the tiles change as you type. The magnifier button after the box, **Start searching**, goes to the first result, or puts the cursor in an empty box. [Down](key:Down) in the box goes to the first result too, and [Enter](key:Enter) then opens its details. [Escape](key:Escape) clears a search and restores the gallery. With KeyTips showing on the New page, **S** is the box and **G** the magnifier button. Programs can search the same catalogue with [Templates](cmd:template.list).

## In the browser version {#browser}

In the browser version, the shapes of a stencil other than Basic Shapes and Basic Flowchart Shapes come from a file that the page fetches when it is first needed (see [When a stencil does not load](topic:shapes-window#browser)). When you choose Create, a template whose stencils have not come yet first shows a card, for example **Loading 3 stencils for Office Layout…**, and makes the drawing when every file has come.

- Choose **Cancel**, or press [Escape](key:Escape), to stop waiting. Nothing is made, and the drawing you had stays open.
- If a stencil could not be loaded, the drawing is made all the same. The Shapes window shows the reason under that stencil's title, with **Try Again**. A first shape the template puts on the page from that stencil is left out, and the status bar says so.
- A `.drawio` diagram whose shapes are drawn with the shapes of a stencil waits the same way before it opens.
- Finish in [Template setup](#template-setup) waits the same way, for the stencils the new drawing needs. **Cancel** goes back to the setup with what you entered. If a stencil the setup needs could not be loaded, the setup says why; choose Finish to try again.

The desktop programs read the stencil files from the install folder and never wait.

## When DiaCraft starts {#at-start}

DiaCraft starts on a new blank drawing that is not saved. Close it, or open a file, and DiaCraft asks nothing while you have changed nothing in it. When you start DiaCraft with a file, it shows that file. To start on the File view's Home page instead, choose File, Options, Advanced, and tick **Show New screen on launch** ([Show New screen on launch](cmd:window.newScreenOnLaunch)). The choice is kept with your settings and takes effect at the next start. Back, or Escape, then shows the new drawing.

> In the browser version everything stays on your own computer: your drawings are in the page, and your settings are in your browser's local storage.

## Template setup {#template-setup}

Choose **Organization Chart Wizard** to build a reporting hierarchy from a CSV, TSV or XLSX employee file. **Start with an empty chart** creates the page and opens the organization stencil. On an existing organization chart, choose [Import](ctl:OrgChartDataImport) on the Org Chart tab.

1. Choose your employee file. A .txt file uses commas by default. Select TSV for tab-separated text. A text file can be saved as UTF-8, as UTF-16 with a byte order mark, or in the Western encoding of Windows (Windows-1252).
2. Select the table and indicate whether its first row holds headings. A workbook can offer worksheets and named ranges. An empty heading is shown as Column and its number, and a heading that repeats gets a number after it, such as Name (2).
3. Choose the unique employee identifier, the column containing each supervisor’s identifier, the display name and an optional title. Check any columns to keep as Shape Data. The number beside a heading identifies its column.
4. Review the employee and page counts. Finish creates one page per executive and connects each supervisor to their reports. When a supervisor is missing, Yes starts the affected branch on another page. Employees caught in a cycle and their reports are omitted with Yes. No and Cancel stop the import.

Empty lines in a text file are skipped, and a line with too few fields is filled with empty ones. A line with more fields than the first line stops the import, and the message names the line. In a workbook, a number formatted as a date is read as a date, and a formula that has no saved result is read as empty.

A duplicate or empty identifier needs correction before finishing. In a drawing you already opened, an import uses an empty page or adds pages after existing content. One Undo removes the imported chart.

If a drawing is already open, **Cancel** keeps that drawing and its undo history. With no drawing open, or with the untouched blank page shown at startup, Cancel leaves the empty template page. On Finish, answer the save question if the current drawing has unsaved changes. You can cancel creation while the progress indicator is visible. When a running setup offers Stop, use it to keep the diagram built so far. If creation fails, correct the input or retry from setup.

## Use the keyboard

Press [Tab](key:Tab) to move from tile to tile, and [Enter](key:Enter) to open the detail of the tile that has the focus.

## Read the picture

Every template's picture is drawn inside the same frame: a pale sheet with a dark edge, a teal line under the top and a small teal mark in the upper left. In the frame is a small drawing of the template's kind, made from the template's own shapes in its own colours: steps and decisions for a flowchart, lanes with steps across them for a cross-functional flowchart, devices on a cable for a network, rooms with doors and windows for a floor plan, beds of plants for a garden. The picture has no words in it. It shows what the template is for, not the page you get: a new drawing from the template starts empty, or with the first shape or frame the template puts on the page.

## What is not available yet

The New page has no folder of your own templates. For finished example drawings, see [Sample diagrams](topic:sample-diagrams).
