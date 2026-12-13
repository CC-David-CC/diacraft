---
id: diacraft-files
title: DiaCraft's own files
summary: The .diacraft drawing, the .diacraft-template and the .diacraft-stencil: what they keep, when to use them, and how to keep a working copy.
keywords: diacraft, .diacraft, own format, native, file, working copy, keep, template, diacraft-template, stencil, diacraft-stencil, zip, package, format, open, documented, newer version
description: DiaCraft's own .diacraft files keep everything a drawing holds, even data from VSDX and OpenDocument files. Learn their three kinds and working copies.
---
DiaCraft has a file type of its own, `.diacraft`. A new drawing is saved as one unless you choose another type. It keeps everything DiaCraft knows about a drawing, so it is the type to work in.

## The three kinds {#kinds}

| Ending | Holds | Opens as |
|---|---|---|
| `.diacraft` | A drawing: its pages, shapes, connectors, text, data, styles and themes | The drawing, which Save writes back to the same file |
| `.diacraft-template` | A drawing to start others from | A new drawing made from it, with no file yet |
| `.diacraft-stencil` | Shapes for the Shapes window | The stencil file itself. Open it from the Shapes window to use its shapes |

Save As offers `.diacraft` and `.diacraft-template` for a drawing, and `.diacraft-stencil` for a stencil. DiaCraft tells the kind of a file by what is in it, not by its name.

## What a .diacraft file keeps {#keeps}

- Every page, with its shapes, connectors, groups, layers, text, shape data, links, comments and pictures.
- Every formula of every shape, with the value it last worked out, so the shapes behave the same when you open the file again.
- The masters the drawing's shapes come from, its styles, themes and colour sets.
- Whether the drawing shows its rulers, grid, guides and connection points.
- What a VSDX file or an OpenDocument drawing held that DiaCraft has no place for of its own. It is kept beside the shapes it belongs to, so a drawing that came from one of those types can be saved back to it later with the same content.

It does not keep your undo history, the selection or the zoom: those belong to the window while you work.

## Keep a working copy {#working-copy}

To work on a drawing that came in another type, keep a `.diacraft` copy and save to the other type when you share it:

1. Open the drawing, for example a `.vsdx` or an `.odg` file.
2. Choose [Save As](cmd:file.save_as), choose the type **DiaCraft drawing (.diacraft)** and give a name.
3. Work on the copy. The title bar shows its name, and Save writes to it.
4. To share, choose Save As again and choose the type the other person needs.

A `.diacraft` file holds no copy of the file it came from, only the drawing. [Save in another format](topic:save-across-formats) says what each type keeps.

## A file made by a newer DiaCraft {#newer}

A file written by a newer DiaCraft may hold things an older one cannot read. Then DiaCraft says the file was made by a newer DiaCraft, and does not open it. The file is not damaged: install the newer version to open it.

## The format is open {#format}

A `.diacraft` file is a ZIP package of XML parts and pictures, with a small picture of the first page for file managers. Its layout is described in full on DiaCraft's public repository, so other programs can read and write it: [The .diacraft file format](https://github.com/intergrado/diacraft/blob/HEAD/docs/diacraft-format.md).

From the command line, `diacraft-cli convert` turns a drawing of another type into a `.diacraft` file and back without the window. See [Run DiaCraft from the command line](topic:use-diacraft-cli#convert).
