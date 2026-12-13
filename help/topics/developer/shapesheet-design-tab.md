---
id: shapesheet-design-tab
title: The ShapeSheet Design tab
summary: Show formulas or values, hide sections, insert and delete sections and rows, edit a formula in a larger box, and add data, link and action rows to a ShapeSheet.
keywords: shapesheet design, shapesheet, sheet, cells, formulas, values, sections, rows, insert section, delete row, edit formula, shape data row, hyperlink row, action row, formula tracing
description: Use the ShapeSheet Design tab to show formulas or values, hide sections, add and delete sections and rows, edit a long formula and add data or link rows.
---
The ShapeSheet shows the cells behind a shape, a page or the drawing: each cell holds a formula and the value it works out to. While a ShapeSheet has the keyboard, the ShapeSheet Design tab shows at the right end of the tab row. A click in the drawing takes the keyboard back, and the tab goes. To open a ShapeSheet, use [Show ShapeSheet](ctl:ShowShapeSheet) on the Developer tab: see [The Developer tab](topic:the-developer-tab#shape-design).

## View {#view}

- [Formulas](ctl:ShapeSheetShowFormulas) and [Values](ctl:ShapeSheetShowValues) choose what each cell shows: its formula, the value it works out to, or both. Both are on at first, and one always stays on.
- [Sections](ctl:ShapeSheetShowSections) opens a card of boxes, one for each section of the sheet on top. Untick a section to hide it.

**Style Explorer** is not available yet.

## Sections {#sections}

- [Insert](ctl:ShapeSheetInsertSection) opens a card of the sections the sheet can take. Tick the ones to add and choose OK: they are added as one step. A section the sheet cannot take is greyed, and its tip says why.
- [Delete](ctl:ShapeSheetDeleteSection) deletes the section of the cell selected. The section that holds the shape's size and place cannot be deleted.

## Rows {#rows}

- [Insert](ctl:ShapeSheetInsertRow) adds a row after the row selected.
- [Delete](ctl:ShapeSheetDeleteRow) deletes the row selected.

The sheet's right-click menu has **Insert Row**, which adds a row before the one selected, and **Delete Row** too. Some rows cannot go, such as the rows that make up a shape's text, and the control says why.

## Editing {#editing}

- [Edit Formula](ctl:ShapeSheetEditFormula), or [Ctrl+E](key:Cmd+E), opens a card with a box of several lines, for a long formula. OK puts it in the cell, as [Enter](key:Enter) does.
- [Shape Data](ctl:ShapeData) adds a row to the sheet's Shape Data section, [Link](ctl:SheetHyperlinkAdd) a row to its Hyperlinks section, and [Shape Action](ctl:ShapeSheetShapeAction) a row to the Actions section selected.

Every change is one step, so [Ctrl+Z](key:Cmd+Z) takes it back. The status line at the foot of the sheet says what was done, or why it was refused.

## What is not available yet {#not-yet}

The **Formula Tracing** group, **Show Window**, **Trace Precedents**, **Trace Dependents**, **Back** and **Forward**, is not available yet, and neither is inserting a function from a list.
