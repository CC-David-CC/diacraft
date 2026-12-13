---
id: page-backgrounds-and-borders
title: Page backgrounds, borders and titles
summary: Put one of 25 backgrounds and one of 24 borders with titles on a page, colour the background, type a title, and change or remove the design.
keywords: background, border, title, frame, page design, header, banner, watermark, decoration, footer, page number, date, hide footer, background colour, ground, background page, new page, paper, sketch paper, texture, fibres, hand-drawn
site: no
---
A page design is a background, a border with a title area, or both. DiaCraft draws it as ordinary shapes, grouped as one shape as large as the page, on a background page that your page shows behind its own shapes. You can edit those shapes on the background page.

A background is locked: it does not move, resize, turn or take typing. A border holds the title, and a footer with the page number and the date.

## Put a design on a page

1. Show the page.
2. On the Design tab, choose [Backgrounds](ctl:BackgroundsGallery) or [Borders & Titles](ctl:BordersAndTitlesGallery).
3. Choose a design. The design that the page shows has a mark.

With the keyboard, Down moves through the tiles and Enter chooses the tile that has the focus. The focused tile is outlined, and the design the page shows keeps its own mark while the focus is on another tile.

Each choice is one step that [Cmd+Z](key:Cmd+Z) takes back. A page can have one background and one border. They share one background page.

## Sketch Paper {#sketch-paper}

The last tile of [Backgrounds](ctl:BackgroundsGallery) is Sketch Paper: a warm off-white sheet with faint fibres and fine specks, made to go under a hand-drawn look. You put it on a page and remove it as you do any other background design, and it resizes with the page.

The paper itself is never sketched. Each of its shapes holds `SketchEnabled` 0, so its fibres and specks stay as they are when the shapes over it are drawn hand-drawn. Every page of one size gets the same paper, and a save keeps it as ordinary shapes.

A program or a script can add the paper to the page on view, or take it off, with [format.paper](cmd:format.paper).

## Change or remove a design

- Choose another design in the same gallery. It replaces the old one. A border keeps the words of the title.
- Choose the same design again to draw it afresh, which undoes your changes to its shapes.
- Choose the blank tile at the top of the gallery to remove that design.
- A change for one page, a design or its title, leaves other pages that use the same background page as they are.

## Colour the background

Every background design stands on a ground: plain paper, a pale tint, or a gradient of two colours. You can give the ground another colour.

1. Show a page that has a background design.
2. On the Design tab, open [Backgrounds](ctl:BackgroundsGallery), then point at [Background Color](ctl:BackgroundColor) at the foot of the menu.
3. Choose a colour, or choose More Colors... to type one.

A plain ground takes the colour. A gradient ground takes it as its first colour and keeps its second. The other shapes of the design keep their colours. A theme colour changes when the theme of the background page changes, for example when you give a theme to all pages; a standard or typed colour stays. Use Default gives the design its own colour back, and so does choosing a design again.

[Background Color](ctl:BackgroundColor) is greyed while the page shows no background design. It is also greyed when the design lies over a background page of your own, because the design then has no ground. Each choice is one step that [Cmd+Z](key:Cmd+Z) takes back. If another page uses the same background page, that page keeps its colour.

## Type the title

1. Choose the tab of the background page. Its name starts with `VBackground`. The tabs of background pages come after the tabs of the other pages, and the page number in the status bar counts them after the other pages too.
2. Double-click the title area.
3. Type the words, then press [Escape](key:Escape).

A program or a script can set the words with [page.design_title](cmd:page.design_title).

## Hide the footer

The footer of a border shows "Page" and the number of the page at the left, and the date at the right.

1. Choose the tab of the background page.
2. Right-click the border and choose Hide Footer. The item is ticked while the footer is hidden.
3. Choose Hide Footer again to show the footer.

Each choice is one step that [Cmd+Z](key:Cmd+Z) takes back. The date is the day the border was put on the page. To bring it up to date, update the fields of the drawing. The page number is the number of the page the border was put on, also on other pages that share the same background page.

## Your own background

If the page already shows a background page that you made, the design page keeps it behind the design. A design with a plain paper colour leaves that colour out, so that your page shows. When you remove the design, the page shows your background page again.

## Add a background page of your own {#add-a-background-page}

1. On the Insert tab, choose [New Page](ctl:BlankPageInsertMenu), then [Background Page...](ctl:BackgroundPageInsert).
2. Page Setup opens on Page Properties for the new page. Type is Background, the name is `Background-1` (or the next number that no page has), and Background is None. The page takes the size, scale and units of the page you were looking at.
3. Change the name, the Measurement units (see [the units a page measures in](topic:page-measurement-units)), or anything on the other tabs, if you like. The name stays as it is when you choose Foreground or Background for Type: only typing in the Name box changes it.
4. Choose OK to add the page. DiaCraft shows it, so what you draw next goes on it. Choose Cancel, or press [Escape](key:Escape), to add nothing.

The new page and everything you set in the dialog are one step that [Cmd+Z](key:Cmd+Z) takes back. Open page in new window is greyed: DiaCraft shows a drawing in one window.

To show the background behind a page, show that page, open Page Setup on Page Properties and choose the background page in the Background box.

## What a saved file keeps

- A DiaCraft drawing and a `.vsdx` drawing keep the design. It resizes with the page.
- An `.odg` drawing keeps the design and every background page. Other programs show the background behind the pages that use it. A page of another size gets a copy that is made for its size. A page with other margins than its background keeps its own in DiaCraft only: other programs show the margins of the background.
- In an `.odg` drawing that you open again, the design still resizes with the page. Other programs show the design where it was drawn, and they do not resize it.
- Other programs show only the first background of a background page that has a background page of its own. DiaCraft keeps the others, and shows them again when it opens the drawing. LibreOffice does not keep them when it saves the drawing again.
- An `.odg` save refuses a new background page that holds comments, and it writes nothing. Delete the comments, or save the drawing as a DiaCraft drawing or as `.vsdx`.
- A background page of an `.odg` drawing that you opened cannot be renamed in that file. Use Save As to save the drawing as a DiaCraft drawing.

## Not available yet

A new page does not take the latest design by itself.
