---
id: the-window
title: The DiaCraft window
summary: The parts of the window: the title bar, the ribbon, the Shapes window, the drawing area, the page tabs, the status bar, the panes and the File view.
keywords: window, layout, parts, screen, tour, title bar, search, find a command, quick access toolbar, save, undo, redo, ribbon, shapes window, drawing area, page, canvas, page tabs, status bar, panes, task panes, shapesheet, file view, backstage
site: no
---
The window has the same parts in the desktop app and in the browser version. From the top: the title bar, the ribbon, the drawing area with the Shapes window at its left and the panes at its right, the page tabs and the status bar. The File view takes the whole window when you open it.

## The title bar {#title-bar}

The strip at the top holds, from the left:

- The Quick Access Toolbar, described below.
- The drawing's name and then DiaCraft's, such as *Drawing1 - DiaCraft*. A star in front of the name means the drawing has changes that are not saved yet.
- **Search**, a box that finds commands and leads into help. See [The Search box](#search).
- **Comments**, which opens and closes the Comments pane. A number on it says how many comments the drawing holds.
- **Account**, which is not available yet.

When DiaCraft draws the window's frame itself, the window's own buttons are at one end of the bar. Then drag an empty part of the bar to move the window, and double-click it to fill the screen or bring the window back.

## The Search box {#search}

Type a few words and choose what DiaCraft finds. Click the box, or use [Search](cmd:window.search). In a window too narrow for the box, a magnifier at the right of the title bar takes its place, and it opens the box over the bar.

### What the list shows {#search-list}

Before you type, the list shows up to five commands you last ran from the box, newest first, then up to five of your recent drawings. As you type, it shows up to five commands, then **Search help for** your words, then the recent drawings whose names hold every word.

A command matches when each word you type starts a word of its name, of its tab or group, or of one of its keywords, so *add image* finds Pictures. Commands of tabs that are not showing are found too. A control that does nothing yet, and a command that needs a value typed, are not listed.

A greyed row cannot run now: point at it to see why. A row with an arrow at its end holds more. A menu opens its items at the side; a gallery or a colour menu opens its tab and drops there.

### Use the keys {#search-keys}

- [Down](key:Down) and [Up](key:Up) move through the rows. [Enter](key:Enter) runs the row reached, or with none reached the first command.
- On a split button's row the box runs the button, unless you moved to the row with the arrows: then [Enter](key:Enter) or [Right](key:Right) opens its list.
- [Right](key:Right) opens a menu row's list, and [Left](key:Left) closes it.
- [Escape](key:Escape) closes the list and keeps your words. Press it again to empty the box and go back to where you were.
- [Tab](key:Tab) moves the keyboard on to the next control, and [Shift+Tab](key:Shift+Tab) to the one before.
- [F1](key:F1) on a row opens the help of its command, and the list stays open.

### What a command acts on {#search-context}

The box keeps your selection, and the text you are editing with its selected characters. A command you run from the box acts on them, so [Bold](ctl:Bold) from the box makes the selected words bold and the text edit goes on. Choosing **Search help for** your words opens the Help pane's search.

## The Quick Access Toolbar {#quick-access-toolbar}

Three buttons at the left of the title bar, whatever tab is open:

- [Save](cmd:file.save) saves the drawing to its file. A drawing that has no file yet asks for a name and a type first.
- [Undo](cmd:edit.undo) takes back your last change, and [Redo](cmd:edit.redo) makes it again ([Ctrl+Y](key:Cmd+Y) too). Each names its step, such as Undo Drop On Page.

The arrow after them, **Customize Quick Access Toolbar**, is not available yet: the toolbar cannot be changed. Its KeyTips are in [The ribbon and its tabs](topic:the-ribbon#keytips).

## The ribbon {#ribbon}

Under the title bar, **File** and the tabs, from Home to Help. Some tabs come only while they are needed, such as Org Chart while the drawing holds an organization chart. **Share** and **Comments** at the right end of the tab row are not available yet: use the Comments button of the title bar. See [The ribbon and its tabs](topic:the-ribbon).

## The Shapes window {#shapes}

At the left of the drawing area, the Shapes window holds the open stencils and their shapes, which you drag onto the page. [Shapes](ctl:ShapesWindow) in View, Task Panes minimises it to a narrow strip and brings it back. See [Use the Shapes window](topic:shapes-window).

## The drawing area {#drawing-area}

The page you draw on, with rulers along its top and left and the grid behind the shapes. Right-click the page or a shape for its menu. From the keyboard, [Shift+F10](key:Shift+F10) or the Menu key opens the menu of the first shape selected, at its middle, or, when nothing is selected, the page's menu just below where you last clicked the drawing area. [Escape](key:Escape) closes it. See [Zoom and move around the page](topic:zoom-and-pan) and [Set the grid and the rulers](topic:ruler-and-grid).

## The page tabs {#page-tabs}

Under the drawing area, one tab for each page: click a tab to show its page, and drag it to move the page. Background pages come last, after a line. **All** lists every page, and **Insert Page**, the plus after it, adds one set up like the page on view and shows it. Right-click a tab to insert, delete, rename or duplicate a page, or to reorder the pages. See [Work with pages and the page tabs](topic:page-tabs).

## The status bar {#status-bar}

The strip at the foot of the window shows the page number, the size of the one shape selected and the zoom. **Snap on** or **Snap off** says whether shapes snap as you drag them: click it to change it. A small mark with a number means DiaCraft could not show part of the drawing exactly as the file says: click it for the notes. See [Read and use the status bar](topic:status-bar).

## The panes {#panes}

The panes open at the right of the drawing area: Size & Position, Format Shape, Pan & Zoom, Drawing Explorer, Shape Data, Comments, Accessibility and Help. View, Task Panes opens Size & Position, Pan & Zoom and Shape Data, and [F3](key:F3) opens Format Shape. See [Open and arrange the task panes](topic:task-panes).

Panes stack one above another. Each has a title, a close button and a menu: share a space with another pane, with tabs along the bottom, or take a space of its own. Drag the edge of the panes to change their width.

## The ShapeSheet window {#shapesheet}

[Show ShapeSheet](ctl:ShowShapeSheet) on the Developer tab, or the shape's menu, opens the cells of a shape, a page or the drawing in a tab under the drawing area. While it has the keyboard, the ShapeSheet Design tab shows. See [The ShapeSheet window](topic:shapesheet-window).

## The File view {#file-view}

**File** opens the File view. Its rail at the left has **Home**, **New**, **Open**, **Info**, **Save**, **Save As**, **Print** and **Export**, and at its foot **Account** (not available yet), **About**, which shows DiaCraft's version, **Feedback**, which opens a new issue in your browser ([Get help](topic:get-help#report)), and **Options**. **Back**, or [Esc](key:Escape), returns to the drawing. See [The File view](topic:the-file-view).
