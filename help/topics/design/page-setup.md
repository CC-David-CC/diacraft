---
id: page-setup
title: Set a page's size and printer paper
summary: Choose how big a page is, which paper it prints on and the way each is held, and see the page on its paper before you choose OK.
keywords: page setup, page size, paper, printer paper, letter, a4, legal, tabloid, ansi, architectural, custom size, orientation, landscape, portrait, auto size, preview, print zoom, sheets, fit to drawing, fit page, shrink page, trim page, margins
site: no
---
Page Setup holds the settings of the page you are looking at: its size, the paper it prints on, its drawing scale, its name and type, its connector routing and its alternative text. This topic covers the size and the paper. Each page has its own settings, and a background page is set up on its own: show it, then open Page Setup.

## Open Page Setup

1. Show the page.
2. On the Design tab, choose [Page Setup](ctl:PageSetupDialog).
3. Choose the **Page Size** tab, or the **Print Setup** tab for the paper.

Nothing changes until you choose OK. Then everything you changed on every tab is sent as one step, so [Cmd+Z](key:Cmd+Z) takes it all back. Cancel or [Escape](key:Escape) closes the dialog and changes nothing.

## Choose the page's size {#size}

The Page Size tab has five choices, one under the other.

- **Let DiaCraft expand the page as needed**: the page grows by whole sheets of its paper when you put a shape past its edge. This is the same as [Auto Size](ctl:AutoSizePage).
- **Pre-defined size**: choose a family in the first box, then a size in the second box. Choosing a family fills the second box with its sizes; the page keeps the size it had until you choose one. On a page with no named size, if you change the family and leave the second box empty, OK asks you to choose a size.
- **Custom size**: type a width and a height. The unit is named beside the boxes: the units the page measures in when they are inches, millimeters, centimeters, points, picas, ciceros or didots, and otherwise inches on a page measured in feet, yards or miles, or millimeters on a page measured in meters or kilometers. A number with no unit is in that unit, so 250 on a metric page is 250 mm. To use another unit, type it after the number: 10 in, 250 mm or 25 cm. If you choose other measurement units on the Page Properties tab, the boxes show the same size in the new unit.
- **Same as printer paper size**: the page takes the size of its paper, held the way the paper is held. Choose the paper on the Print Setup tab first, in the same dialog, if you want another one.
- **Size to fit drawing contents**: the page takes the size of its shapes, with the page's margins round them. See [Fit the page to its drawing](#fit). This choice is greyed on a page with no shapes.

Choosing a size turns Auto Size off. Under the choices, **Page orientation** turns the page upright (Portrait) or on its side (Landscape).

### The families {#families}

| Family | Sizes |
|---|---|
| Standard | Letter, Legal, Tabloid, Folio, Executive and Statement |
| Metric (ISO) | A0 to A6 |
| JIS | B4 and B5 |
| ANSI Engineering | A to E |
| ANSI Architectural | 9 by 12 inches up to 36 by 48 inches |

The second box writes each size width first while the page is upright, and height first while it is on its side. When you open the tab, it shows the family that holds the page's size, with that size chosen. A page whose size is in no family opens on Custom size, and a page that grows by itself opens on the first choice.

A size that is also a paper, such as Letter or A4, sets the printer paper too, so the page prints on one sheet of it.

## Resize with the pointer {#drag}

With the Pointer Tool active, hold Ctrl and point at a page edge or corner. On a Mac, use Command. When the resize cursor appears, drag to change the paper size. The preview shows its width and height in inches. Release to keep the size and turn off [Auto Size](ctl:AutoSizePage), or press Esc to cancel.

The opposite edge stays put. Dragging the left or bottom edge moves the page origin without moving the shapes on screen. Undo restores the previous size and Auto Size setting. A shape that lies across the edge keeps the press: Ctrl and a drag that starts on the shape copies the shape, and the page keeps its size. The handles of the selected shapes keep it too.

## Fit the page to its drawing {#fit}

To make the page just big enough for its shapes, on the Design tab choose [Size](ctl:PageSize), then [Fit to Drawing](ctl:PageFitToDrawing). Or choose **Size to fit drawing contents** on the Page Size tab of Page Setup, then OK.

- The page takes the size of the box round the shapes it shows, with the widths of their lines. Guides, and shapes on hidden layers, do not count.
- The page's print margins are kept as white space round the shapes. A new drawing's margins are 0, so its page fits the shapes exactly.
- The shapes move together so that they sit inside the margins. Nothing changes in the drawing itself: connectors keep their routes and stay glued.
- Auto Size turns off, so the page keeps the size it was given.
- A background page is not changed. To fit it to its own shapes, show it and fit it.

It is one step, so [Cmd+Z](key:Cmd+Z) puts the page and the shapes back. On a page with no shapes nothing changes, and the status bar says so.

## Choose the printer paper {#paper}

On the Print Setup tab, choose a paper in the list and the way it is held. The page keeps its own size. The print zoom, the margins, the centring and the grid are shown as the page holds them; they cannot be changed in the dialog yet.

## The preview {#preview}

The Print Setup, Page Size and Drawing Scale tabs show a preview: the printer paper, with the drawing page on it at the size it prints. When the page is larger than the part of the paper inside its margins, it takes several sheets, and lines show where one sheet ends and the next begins. The preview follows what you choose before you choose OK.

Under it, three lines say what the page will be after OK. On a page with no drawing scale they are in the page's measurement units; on a scaled page they give the size on paper, in the units of the scale's length on paper.

- **Printer paper**: the paper, its size and the way it is held.
- **Drawing page**: the page's size on paper and the way it is held.
- **Print zoom**: None when the page prints at its own size, the zoom when it prints larger or smaller, or the sheets it is fitted to.

## From a program

A program or a script sets the size with [page.size](cmd:page.size), the paper with [page.paper](cmd:page.paper), the way the page is held with [page.orientation](cmd:page.orientation) and Auto Size with [page.auto_size](cmd:page.auto_size), fits the page to its shapes with [page.fit_to_drawing](cmd:page.fit_to_drawing), and reads all of it with [page.setup](cmd:page.setup).
