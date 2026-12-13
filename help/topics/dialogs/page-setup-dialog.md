---
id: page-setup-dialog
title: The Page Setup dialog
summary: Each tab of Page Setup: printer paper, page size, drawing scale, page name and type, connector routing and line jumps, and the page's alt text.
keywords: page setup, dialog, print setup, page size, drawing scale, page properties, layout and routing, alt text, paper, orientation, scale, units, routing, line jumps, spacing, connector splitting, background page
description: What each tab of DiaCraft's Page Setup dialog holds: paper, page size, drawing scale, page name and type, connector routing, line jumps and alt text.
---
Page Setup sets up the page on view: the paper it prints on, its size and scale, its name, how its connectors run and what a screen reader says about it. Each tab has a section below.

## Open the dialog {#open}

Choose the launcher of the Page Setup group on the Design tab, [Page Setup](ctl:PageSetupDialog), or **Page Setup...** in a page tab's menu. [More Page Sizes...](ctl:MorePageSizes) and [Shift+F5](key:Shift+F5) open it on Page Size, and the launcher of the Layout group, [Layout & Routing](ctl:PageSetupLayoutAndRoutingDialog), on Layout and Routing. [Background Page...](ctl:BackgroundPageInsert) opens it on Page Properties for a new background page, which is made only when you choose **OK**.

The dialog changes nothing until **OK**, which applies every tab's changes together as one step that [Undo](cmd:edit.undo) takes back. **Cancel** or [Esc](key:Escape) changes nothing.

The Print Setup, Page Size and Drawing Scale tabs show a **Preview** at the right: the printer paper with the page on it, to scale, and three lines, **Printer paper**, **Drawing page** and **Print zoom**. It shows what **OK** will make.

## Print Setup {#print-setup}

**Printer paper** lists the papers, each with its size; under **Paper is held**, choose **Portrait** or **Landscape**. A page that names no paper is printed on Letter. The print zoom, the margins, the centring and **Print grid lines** show what the page holds and are greyed: DiaCraft cannot change them yet. See [Set a page's size and printer paper](topic:page-setup#paper).

## Page Size {#page-size}

Five choices, one at a time:

- **Let DiaCraft expand the page as needed**: the page grows as shapes reach past its edge.
- **Pre-defined size**: a family, such as Standard or Metric (ISO), then a size of that family.
- **Custom size**: a width and a height, in the unit named beside the boxes (the page's measurement unit when it is a paper unit, else inches or millimeters). A length typed with a unit, such as 10 in or 250 mm, is taken in that unit.
- **Same as printer paper size**.
- **Size to fit drawing contents**: the page fits around its shapes. It is greyed on a page with no shapes.

Under them, **Page orientation**. See [Set a page's size and printer paper](topic:page-setup#size).

## Drawing Scale {#drawing-scale}

**No scale (1:1)**, **Pre-defined scale** with a family and a scale, or **Custom scale** with a length on paper and the length in the drawing it stands for, each with its unit. Under them, **Page size (in measurement units)** shows the page's width and height at that scale. A new scale keeps the page's size on paper, and the shapes stay as they are. See [Set a page's drawing scale](topic:drawing-scales).

## Page Properties {#page-properties}

- **Name**: the name the page tab shows, kept as you type it.
- **Type**: **Foreground** or **Background**. A drawing keeps one page that is not a background.
- **Background**: the background page shown behind this page's shapes, or **None**.
- **Measurement units**: the units the rulers, Size & Position and the page's measurements show. They do not change the scale. See [Choose the units a page measures in](topic:page-measurement-units).

**Open page in new window** is greyed: DiaCraft shows a drawing in one window. See [Page backgrounds, borders and titles](topic:page-backgrounds-and-borders#add-a-background-page).

## Layout and Routing {#layout-and-routing}

**Routing** sets how the page's connectors run: **Style** (such as Right Angle, Straight, Flowchart or Tree), **Direction** for the styles that have one, **Separate** and **Overlap** (which lines may run apart or on top of one another) and **Appearance**, **Straight** or **Curved**. A new style routes again the connectors that follow the page.

**Line jumps** sets where one line hops over another: **Add line jumps to** (such as Horizontal Lines or None), **Line jump style** (Arc, Gap, Square, or 2 to 7 Sides), and **Vertical size** and **Horizontal size**, from 0 to 10. See [Connector styles and line jumps](topic:connectors-and-line-jumps#jumps).

Under **Other**, **Enable connector splitting** lets a shape dropped onto a connector split it in two; see [Drop a shape on a connector to split it](topic:connector-splitting#off). **Move other shapes away on drop** is kept with the page, but DiaCraft does not move shapes aside yet.

The picture beside the lists routes a connector round a shape with your choices, so you can see a style before **OK**.

### The Spacing dialog {#spacing}

**Spacing...** opens **Layout and Routing Spacing**: a **Horizontal** and a **Vertical** length for each of **Space between shapes**, **Connector to connector**, **Average shape size** and **Connector to shape**. The lengths are on paper. **Defaults** fills in DiaCraft's own values. Its **OK** keeps the lengths for Page Setup, whose **OK** applies them.

## Alt Text {#alt-text}

A **Title** and a **Description** for the page: what a screen reader says in place of the page. Each takes at most 255 characters; a count under the Title says how many it holds. **OK** writes both texts to the page. See also [Format shapes in the Format Shape pane](topic:format-shape#alt-text) for the alt text of shapes.
