---
id: task-panes
title: Open and arrange the task panes
summary: Open and close the panes at the right of the drawing area, stack them, let two share a space with tabs, move a space and change the width.
keywords: task panes, panes, pane, dock, docking, stack, share, tabs, space, move up, move down, width, close, open, view, size & position, format shape, pan & zoom, drawing explorer, shape data, shape data sets, comments, accessibility, help, f3
description: Open DiaCraft's task panes at the right of the drawing, stack them or let two share a space with tabs, move a space up or down, and set their width.
---
The task panes stand at the right of the drawing area. Each shows one thing about your drawing, such as the size of the shape selected or the comments, and you keep it open while you work on the page.

## The panes and where they open {#open}

| Pane | Opens from |
|---|---|
| Size & Position | View, Task Panes, [Size & Position](ctl:SizeAndPositionWindow) |
| Format Shape | [F3](key:F3), or **Format Shape** in a shape's right-click menu, with a shape selected |
| Pan & Zoom | View, Task Panes, [Pan & Zoom](ctl:PanAndZoomWindow), or the status bar's Pan & Zoom Window button once ticked |
| Drawing Explorer | [Drawing Explorer](ctl:DrawingExplorer) on the Developer tab |
| Shape Data | View, Task Panes, [Shape Data](ctl:ShapeDataWindowShowHide), or [Shape Data Window](ctl:ShapeDataWindow) on the Data tab |
| Shape Data Sets | **Shape Data Sets...** in the Shape Data window's right-click menu |
| Comments | [Comments Pane](ctl:CommentsPaneSplitButton) on the Review tab, or **Comments** in the title bar |
| Accessibility Assistant | [Check Accessibility](ctl:AccessibilityChecker) on the Review tab |
| Help | [Help](ctl:Help) on the Help tab |
| External Data | **Dock at Right** in the menu of [the External Data window](topic:external-data-window), which sits below the drawing until you choose that |

A box in the Task Panes menu is ticked while its pane is open: choose it again to close the pane. **Navigation**, the last row of that menu, is not available yet. The Developer tab shows once you tick it in File, Options, Customize Ribbon: see [Set DiaCraft's options](topic:options#customize-ribbon).

To close a pane, choose the cross at the right of its title. The title of Size & Position holds the name of the shape selected.

## Stack the panes {#stack}

A pane that opens takes a space of its own at the bottom of the stack. Several panes stand one above another, and they share the height of the dock equally. A pane that is already open stays where it is.

## Let two panes share a space {#share}

Each pane's title has a menu, the button with three dots named after the pane, such as **Size & Position options**. It holds:

- **Share a space with**, followed by the name of each other pane that is open. The pane joins that pane's space, and the space shows tabs along its bottom, one for each pane. Choose a tab to bring its pane to the top.
- **Take a space of its own**, which takes the pane out of a shared space into a space at the bottom of the stack. It is greyed while the pane has a space to itself.
- **Move the space up** and **Move the space down**, which move the pane's whole space one place in the stack. Each is greyed at the end of the stack.

## Change the width {#width}

Drag the left edge of the panes. The dock is 280 points wide when it first opens, and it can be from 200 points up to 45% of the window's width, and no more than 460 points. The panes keep the width you leave them at while the window is open.

Panes cannot float apart from the window. To make room for the drawing, close the panes you do not need, or let two of them share a space.

## What DiaCraft keeps {#kept}

Which panes are open, how they share spaces and which tab is on top belong to the window, not to the drawing: opening or moving a pane does not mark the drawing as changed and adds nothing to the undo list. The changes you make in a pane are edits like any other, and [Undo](cmd:edit.undo) takes them back one at a time.

A program that drives DiaCraft arranges the panes with [Dock a Pane](cmd:window.paneDock), [Show a Pane's Tab](cmd:window.paneTab) and [Move a Pane's Space](cmd:window.paneMove), the commands the pane's menu and its tabs run.
