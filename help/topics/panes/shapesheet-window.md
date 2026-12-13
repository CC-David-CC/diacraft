---
id: shapesheet-window
title: The ShapeSheet window
summary: Read and edit the cells of a shape, a page, a style, a master or the drawing: formulas and values side by side, by section, with the formula bar.
keywords: shapesheet, shape sheet, cells, formula, formulas, values, sections, rows, formula bar, edit formula, insert section, delete section, insert row, delete row, user-defined cells, developer, f2
description: Use DiaCraft's ShapeSheet window to read and edit the cells of a shape, page, style, master or drawing, by section, with formulas and values side by side.
---
Every shape, page and style, and the drawing itself, is described by cells: its width, its colours, its data and much more, each a formula and the value it works out to. The ShapeSheet window shows those cells and lets you edit them directly.

## Open a sheet {#open}

- Select a shape, then choose [Show ShapeSheet](ctl:ShowShapeSheet) on the Developer tab, or **Show ShapeSheet** in the shape's right-click menu. With nothing selected, the page's sheet opens.
- The arrow of Show ShapeSheet offers [Shape](ctl:ShowShapeSheetShape), [Page](ctl:ShowShapeSheetPage) and [Document](ctl:ShowShapeSheetDocument).
- In Drawing Explorer, right-click the drawing, a style or a master: see [See what a drawing holds in Drawing Explorer](topic:drawing-explorer#shapesheet).

The sheet opens in a tab of the sheet area, under the drawing area. While a sheet has the keyboard, the ShapeSheet Design tab shows on the ribbon.

## The sheet area {#area}

Each sheet is a tab, named after what it shows, with a cross that closes it. The menu at the right of the tabs places the area: **Below** the drawing (the first choice), **Beside** it at the right, or **Fill**, where the sheet takes the whole middle of the window and a tab at the left goes back to the drawing. Drag the line between the drawing and the sheet to share the room. The area closes with its last tab.

## Read the cells {#read}

The cells stand in sections, each under a header you can fold or open with a click. A group of cells, such as Shape Transform, shows as names and boxes in columns; a section of rows, such as Geometry or Shape Data, shows as a table with a line per row. Drag the right edge of a column to widen it.

A box shows the formula at the left and its value at the right. The colour says where the cell comes from:

- A cell the sheet holds itself has a small dot at its left.
- A cell it takes from its master or style is in the ordinary text colour.
- A cell found nowhere shows the default.
- An error is in the error colour, and the row's name turns red.

A text too long for its box is cut at the edge: rest the pointer on it to read it whole.

The ShapeSheet Design tab's [Formulas](ctl:ShapeSheetShowFormulas) and [Values](ctl:ShapeSheetShowValues) choose what the boxes show, and [Sections](ctl:ShapeSheetShowSections) hides the sections you do not need.

## Edit a cell {#edit}

Select a cell, then type, or press [F2](key:F2) to edit its formula as it is. The formula bar under the ribbon shows the cell's reference, a cancel and an accept button, the formula, and the value it works out to as you type. Press [Enter](key:Enter) or the accept button to keep the formula, or [Esc](key:Escape) or the cancel button to drop it. [Edit Formula](ctl:ShapeSheetEditFormula) opens a larger box for a long formula, where Enter adds a line and [Ctrl+Enter](key:Cmd+Enter) keeps it.

Each change is one step that [Undo](cmd:edit.undo) takes back. A formula that does not work is refused: the footer under the sheet says why, and the fault is marked. While nothing goes wrong, the footer counts the sheet's sections and lines.

## Rows and sections {#rows}

On the ShapeSheet Design tab, or in a cell's right-click menu:

- [Insert](ctl:ShapeSheetInsertRow) adds a row after the selected one, and [Delete](ctl:ShapeSheetDeleteRow) deletes it. The right-click menu's **Insert Row** adds it before.
- [Insert](ctl:ShapeSheetInsertSection) of the Sections group opens a card of the sections the sheet can take; [Delete](ctl:ShapeSheetDeleteSection) deletes the selected cell's section.
- [Shape Data](ctl:ShapeData), [Link](ctl:SheetHyperlinkAdd) and [Shape Action](ctl:ShapeSheetShapeAction) add a data field, a hyperlink or an action row, making the section first when the sheet has none.

A control that cannot be used is greyed, and its tip says why.

## The keyboard {#keys}

The arrows, [Tab](key:Tab), [Home](key:Home) and [End](key:End) move between cells, and [Page Up](key:PageUp) and [Page Down](key:PageDown) by a screen. While the sheet has the keyboard, [Delete](key:Delete) and the arrows act on the sheet, not on the drawing. [Esc](key:Escape) gives the keyboard back to the drawing.
