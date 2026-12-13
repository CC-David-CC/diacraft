---
id: org-chart-layout
title: Lay out an organization chart
summary: Use the Org Chart tab to set a chart's layout, lay it out again, arrange a manager's reports, and put a picture on a position.
keywords: org chart, organization chart, organisation chart, hierarchy, layout, re-layout, arrange subordinates, reports, manager, positions, picture, photo, top to bottom, hanging
description: Use the Org Chart tab to choose how an organization chart is laid out, lay it out again, arrange a manager's reports and put a photo on a position.
---
The Org Chart tab shows while the drawing holds an organization chart, between View and Help, and goes when the last position goes. It lays the chart out for you: the positions keep their sizes, no two overlap, and the connectors between them are glued and routed again. For drawing a chart and its families of shapes, see [Organization chart families](topic:org-chart-families).

## Choose a layout {#layout}

[Layout](ctl:OrgChartLayoutGallery) sets how the whole chart is laid out. The layout the page holds is marked.

- [Top to Bottom](ctl:OrgChartLayoutTopToBottom), [Bottom to Top](ctl:OrgChartLayoutBottomToTop), [Left to Right](ctl:OrgChartLayoutLeftToRight) and [Right to Left](ctl:OrgChartLayoutRightToLeft): each manager's reports side by side, beyond it in that direction.
- [Hanging, to the Right](ctl:OrgChartLayoutHangingRight) and [Hanging, to the Left](ctl:OrgChartLayoutHangingLeft): each manager's reports in a column under it, to that side.

A layout clears the arrangements you gave single managers. The positions at the head of the chart stay where they are, and the rest are set about them.

## Lay the chart out again {#relayout}

After you drop positions or change their sizes, choose [Re-Layout](ctl:OrgChartRelayout). It lays the chart out again and keeps the layout and the arrangements you chose.

A position dropped from the Shapes window onto another position becomes its report: DiaCraft joins the two and lays the chart out again, in one step. The new report goes last among its manager's reports.

## Arrange one manager's reports {#arrange}

Select a manager and choose [Arrange Subordinates](ctl:OrgChartArrangeSubordinates):

- [Horizontal](ctl:OrgChartArrangeHorizontal): the reports side by side under the manager.
- [Vertical, to the Right](ctl:OrgChartArrangeVerticalRight) and [Vertical, to the Left](ctl:OrgChartArrangeVerticalLeft): the reports in a column under it.
- [Same as the Chart](ctl:OrgChartArrangeInherit): the reports follow the chart's layout again.

The manager's own arrangement is marked.

## Put a picture on a position {#pictures}

Select one position, then:

- [Insert Picture](ctl:OrgChartPictureInsert), [Picture...](ctl:OrgChartPictureInsertOne) chooses a picture file and puts it on the position. PNG, JPEG, BMP, EMF and WMF are drawn.
- [Change Picture](ctl:OrgChartPictureChange) puts another file in its place.
- [Delete Picture](ctl:OrgChartPictureDelete) takes the picture away.
- [Hide Picture](ctl:OrgChartPictureHide) hides the picture and keeps it. The box is ticked while it is hidden.

With no position selected, or several, the tab says to select one position.

## Shapes and data {#shapes}

[Change Style](ctl:OrgChartChangeStyle) moves the whole chart to another family of shapes, and [Card Styles](ctl:OrgChartCardStyles) gives it one of twelve looks. See [Organization chart families](topic:org-chart-families) and [Organization chart styles](topic:org-chart-styles). [Import](ctl:OrgChartDataImport) builds a chart from a file of employees: see [Start a drawing from a template](topic:start-from-template#template-setup). [Compare](ctl:OrgChartDataCompare), in the Organization Data group, compares the positions of this chart with another version of it: see [Compare drawings](topic:compare-drawings#org).

Each layout, arrangement and change of picture is one step, so [Ctrl+Z](key:Cmd+Z) takes it back.

## What is not available yet {#not-yet}

**Fit to Page**, **Synchronize**, the Arrange group (**Move Further**, **Move Closer**, **Move**, **Move Left**, **Move Right** and **Show/Hide Subordinates**), **Height**, **Width**, **Position Type**, **Multiple Pictures...** and **Export** are not available yet. A position already on the page cannot yet be dragged onto a new manager.
