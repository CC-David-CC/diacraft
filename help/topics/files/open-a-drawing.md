---
id: open-a-drawing
title: Open a drawing
summary: Open a drawing, a template or a stencil file with the Open page, the Open dialog or a drop, and see what each type of file opens as.
keywords: open, file, drawing, open dialog, browse, drop, drag, import, load, vsdx, vsdm, odg, otg, fodg, drawio, svg, diacraft, template, stencil, types, formats, ctrl+o, ctrl+f12
description: Open DiaCraft, VSDX, OpenDocument, .drawio and SVG files in DiaCraft from the Open page, the Open dialog or a drop, and see what each type opens as.
---
DiaCraft opens its own files and the files of other diagram programs. Opening reads a file and never changes it: the file changes only when you save.

## Open a file {#open}

1. Choose [Open](cmd:window.openView). The File view opens on its Open page, with your recent drawings.
2. Choose a drawing under **Recent**, or choose **Browse** to show the Open dialog.
3. In the dialog, choose the file and then **Open**.

[Open](cmd:file.open) shows the Open dialog at once, without the Open page. [Open a recent drawing](topic:reopen-drawings) says more about the Open page and its list.

If the drawing you have open has unsaved changes, DiaCraft asks about them once you have chosen a file: **Save**, **Don't Save** or **Cancel**. Cancel keeps your drawing as it was, and nothing is opened. The file you open then takes the place of the drawing in the window. In the browser version, the file opens after the browser has written the file you saved or started its download: see [Files in the browser version](topic:files-in-the-browser#save).

## The types DiaCraft opens {#types}

The Open dialog lists DiaCraft's own files first, then the VSDX and OpenDocument types, then `.drawio` and `.dio` diagrams, then SVG pictures, then scene JSON drawings, and last **All files**.

| The file | Opens as |
|---|---|
| A drawing: `.diacraft`, `.vsdx`, `.vsdm`, `.odg` or `.fodg` | The drawing itself. Save writes it back to the same file, in its own type. |
| A template: `.diacraft-template`, `.vstx`, `.vstm` or `.otg` | A new drawing made from the template, with no file yet. The template is not changed. |
| A stencil: `.diacraft-stencil`, `.vssx` or `.vssm` | The stencil file itself. To use its shapes in a drawing, open it in the Shapes window instead. |
| A diagram: `.drawio`, `.dio`, `.drawio.svg` or `.drawio.png` | A new drawing, with a card that says what was left out. |
| An SVG picture: `.svg` or `.svgz` | A new drawing with the picture in the middle of its page. |
| A scene JSON drawing: `.excalidraw` or `.json` | A new drawing of editable shapes, with a card that says what was approximated or left out. See [Open a scene JSON drawing](topic:open-scene-json). |

DiaCraft reads what is in a file, not its name. A drawing whose name ends in another type still opens as what it is, so a file that the dialog does not list can be opened from **All files**. A file that is no drawing is refused in words.

See [DiaCraft's own files](topic:diacraft-files), [VSDX drawings, stencils and templates](topic:vsdx-files), [OpenDocument drawings](topic:opendocument-drawings), [Open a .drawio diagram](topic:open-drawio-diagrams), [Open a scene JSON drawing](topic:open-scene-json), [Make and change a template](topic:make-a-template) and [Open and use stencil files](topic:stencil-files).

## Drop a file on the window {#drop}

In the desktop app, you can also drag a file from your file manager and drop it on the window. A drawing, a template, a stencil file or a diagram opens as it does from the Open dialog, after the same question about unsaved changes. A picture, a plain SVG drawing among them, is placed on the page on view instead, as one step you can undo: see [Add pictures and SVG drawings](topic:pictures). A picture that holds a diagram opens as the diagram.

In the browser version, drop the file on the page. See [Files in the browser version](topic:files-in-the-browser).

## While a file is read {#reading}

A large file takes a moment to read. A card says **Opening** and the file's name, and after two seconds how long it has taken. Your drawing stays in the window until the new one is ready. **Cancel**, or [Esc](key:Escape), stops waiting and keeps your drawing. If there is too little memory to open the file, DiaCraft says so and keeps the drawing you had open.

## When a file does not open {#refused}

DiaCraft says in a message why it did not open a file, and the drawing you had open stays open. The message names the cause: the file is not there, you may not read it, it is no drawing DiaCraft opens, it was made by a newer DiaCraft, or it is damaged or too big to open safely. [Troubleshooting](topic:troubleshooting#open) says what to do for each.

When DiaCraft opens a file but cannot show all of it exactly as the file says, a small mark with a number appears in the status bar. Click it for the notes. See [Troubleshooting](topic:troubleshooting#looks).

## Open a copy {#copy}

To start a new drawing from a file without touching the file, right-click it on the list of recent drawings and choose **Open a copy**. The copy has no file until you save it. See [Manage the list of recent drawings](topic:manage-the-recent-list#menu).

## From a program {#programs}

A program opens a file with `file.open` and its `path`. It can also open a template file itself, to change the template, with `edit_template` set to true: the window has no control for that. See [Run DiaCraft from the command line](topic:use-diacraft-cli).
