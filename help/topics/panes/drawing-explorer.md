---
id: drawing-explorer
title: See what a drawing holds in Drawing Explorer
summary: Drawing Explorer lists a drawing's pages, masters, styles and patterns as a tree, goes to a page, and opens the ShapeSheet of the drawing, a style or a master.
keywords: drawing explorer, explorer, tree, pages, background pages, masters, styles, fill patterns, line patterns, line ends, document, shapesheet, developer
description: Drawing Explorer shows a DiaCraft drawing as a tree of pages, background pages, masters, styles and patterns; go to a page, or open a ShapeSheet from it.
---
Drawing Explorer shows what a drawing holds, as a tree: its pages and background pages, the masters its shapes come from, its styles and its patterns. It is the place to see what came in with a file, and to reach the cells of the drawing itself.

## Open the pane {#open}

On the Developer tab, choose [Drawing Explorer](ctl:DrawingExplorer). When the Developer tab is not showing, tick it in File, Options, Customize Ribbon: see [Set DiaCraft's options](topic:options#customize-ribbon). The pane opens at the right of the drawing area, like the other panes: see [Open and arrange the task panes](topic:task-panes).

## The tree {#tree}

The first row is the drawing, by its name, such as Drawing1. Under it, a branch for each of:

- **Foreground Pages**, the pages that are not backgrounds.
- **Background Pages**.
- **Masters**, the masters the drawing holds.
- **Styles**.
- **Fill Patterns**, **Line Patterns** and **Line Ends**, the masters that draw a pattern or a line end.

A branch with nothing in it is not shown. Each branch shows how many items it holds, such as **Masters (12)**. Click a branch to unfold it or fold it again. A branch lists at most 300 items, and a last line says how many more it leaves out. A page that its own setting hides from lists is listed all the same.

## Go to a page {#page}

Click a page in either page branch: the drawing area shows that page, as a click on its page tab does.

## Open a ShapeSheet {#shapesheet}

Right-click the first row, a style or a master, and choose **Show ShapeSheet**:

- The drawing's row opens the drawing's own sheet.
- A style opens the style's sheet.
- A master opens the sheet of the master's first shape, where its cells are.

The sheet opens in the ShapeSheet window, under the drawing area. See [The ShapeSheet window](topic:shapesheet-window).

## What it does not do yet {#not-yet}

The tree stops at the names of pages, masters and styles: the shapes of a page are not listed. An item cannot be renamed or deleted from the tree. Drawing Explorer only reads the drawing: nothing you do in it changes the drawing, and it adds nothing to the undo list.
