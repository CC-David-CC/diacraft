---
id: page-tabs
title: Work with pages and the page tabs
summary: The page tabs under the drawing area: go to a page, add, insert, delete, rename and duplicate pages, put them in order, and reach every page with All.
keywords: page tabs, pages, page, add page, insert page, delete page, rename page, duplicate page, reorder pages, move page, all pages, background page, shift+f11, tab, move shapes to another page, copy shapes to another page
description: Use DiaCraft's page tabs to go to a page, add, insert, rename, duplicate and delete pages, drag them into order or use Reorder Pages, and find every page.
---
A drawing has one page or more, and each page has a tab in the row under the drawing area. The tabs are how you move between the pages and how you add, name and order them.

## Go to a page {#go}

Click a page's tab to show its page. The tab of the page on view stands out from the others.

When there are more tabs than the row can show, choose **All** after the last tab: it lists every page, and a click on one shows it.

Background pages have their tabs after the others, set apart by a line, and their tip says they are background pages. A background page is drawn behind the pages that name it: see [Page backgrounds, borders and titles](topic:page-backgrounds-and-borders).

## Add a page {#add}

Choose **Insert Page**, the plus after **All**: a new page comes after the last page that is not a background, set up like the page on view, and shows at once. Undo takes it away, as one step called New Page. [Shift+F11](key:Shift+F11) does the same while the page on view is not a background page. The Insert tab's Pages group adds pages too: see [Add a page](topic:add-pages).

## The menu of a tab {#menu}

Right-click a tab for its menu:

- **Insert** adds a page set up like this one, with the background page this one has, right after this tab's page, whichever page is on view. It shows the new page and opens Page Setup on its Page Properties, so that you can name it and choose its type. **Cancel** there keeps the new page; [Undo](cmd:edit.undo) takes it away, as one step called Insert Page.
- **Delete** deletes the page and its shapes. A drawing keeps one page that is not a background, so Delete is greyed on the last one. When you delete a background page, the status bar says how many pages had it as their background.
- **Rename** opens a box over the tab. Type the name and press [Enter](key:Enter), or click elsewhere; [Esc](key:Escape) keeps the old name. A name has at most 31 characters, and is not the name of another page or *Page* followed by a number.
- **Duplicate** adds a copy of the page, with its shapes, right after it, and shows it. The copy is called by the next name a new page would have, such as Page-5 when Page-1 to Page-4 are taken. Undo takes it away, as one step called Duplicate Page.
- **Copy Page as Picture** puts a picture of the whole page on the clipboard, for another program. See [Copy a page as a picture](topic:copy-and-paste#page-picture).
- **Page Setup...** opens Page Setup on Page Size for this page: see [The Page Setup dialog](topic:page-setup-dialog).
- **Reorder Pages...** opens the dialog below.

A row that cannot be used now is greyed, and its tip says why. Each change of a page is one step that [Undo](cmd:edit.undo) takes back.

## Put the pages in order {#reorder}

Drag a tab along the row: a mark shows where it will go. The tab of a background page cannot be dragged.

Or choose **Reorder Pages...** in a tab's menu. The dialog lists **Pages, in the order of the tabs**, without the background pages:

1. Choose a page in the list.
2. Choose **Move Up** or **Move Down**. Each press moves the page one place.
3. Choose **Close** when the order is right.

With **Update page names** ticked, the pages that still have a name DiaCraft gave them, such as Page-1 and Page-2, are renamed for their new places. Reorder Pages needs two pages that are not backgrounds.

## Move shapes to another page {#transfer}

Drag selected shapes onto another page's tab to move them to that page. While you rest on the tab, the drawing area shows that page. Let go there to move the shapes. To make an ordinary move instead, go back over the drawing before you let go. Hold Ctrl as you start the drag to copy the shapes and keep the originals.

The shapes keep their places on paper. When the new page has another drawing scale, the shapes keep their sizes and the distances between them in drawing units, so they look bigger or smaller on paper. A page with [Auto Size](ctl:AutoSizePage) on grows to take the shapes in. A container goes with its members, and a shape goes with its callouts and data graphics.

A shape on a layer goes onto the new page's layer of the same name, which is made when the page has none. Comments go with the shapes you move. Connectors stay glued to shapes that go with them, and a connector left behind keeps a free end where it was. [Undo](cmd:edit.undo) puts everything back in one step.

Nothing changes when DiaCraft refuses a move or a copy:

- A move is refused when a lock keeps one of the shapes.
- Both are refused when the new page has a locked layer with the name of one of the shapes' layers.
- Both are refused when a shape holds an embedded object.

## From a program {#programs}

A program shows a page with [Go to Page](cmd:page.select) and adds one at the end with [Insert Page](cmd:window.insertPage). It moves or copies shapes to another page with [shape.transfer_page](cmd:shape.transfer_page), which leaves the clipboard alone.
