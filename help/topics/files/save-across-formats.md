---
id: save-across-formats
title: Save in another format
summary: Save a drawing as another type than the one it came in, read the card that says what the new file keeps in DiaCraft's own way, and keep a working copy.
keywords: save as, convert, format, type, another format, other format, compatibility, keep, lost, carried, card, note, check, vsdx, odg, diacraft, drawio, export, share, working copy
description: Save a DiaCraft drawing as another type: .diacraft, VSDX, OpenDocument or .drawio. Learn what each keeps and how to read the card after the save.
---
A drawing can be saved as another type than the one it came in. [Save As](cmd:file.save_as) offers every type DiaCraft can write for the drawing, the drawing's own type first.

## The types Save As offers {#offers}

| The drawing | Save As offers |
|---|---|
| Any drawing or template | `.diacraft`, `.diacraft-template`, `.odg`, `.otg`, `.drawio`, `.drawio.svg`, `.drawio.png`, `.vsdx`, `.vsdm`, `.vssx`, `.vssm`, `.vstx` and `.vstm`, its own type first |
| A stencil | `.diacraft-stencil`, `.vssx` and `.vssm`, its own type first |

A flat `.fodg` is never offered: Save writes a `.fodg` back as one, and Save As writes another type. Pictures and PDF files are made by Export, not by Save As: see [Export a page as a picture or a PDF](topic:export-a-picture).

After Save As, the new file is the drawing's own: Save writes to it, in its type, from then on. The file the drawing came from stays as it was.

## What each type keeps {#keeps}

- **`.diacraft`** keeps everything, also what a VSDX file or an OpenDocument drawing held that DiaCraft has no place for of its own. See [DiaCraft's own files](topic:diacraft-files).
- **A VSDX type or an OpenDocument type** keeps the pages, shapes, connectors, text and data in the type's own way. What the type has no place for is kept inside the file in DiaCraft's own way, so DiaCraft reads it back. Another program that saves the file may leave that part out.
- **A `.drawio` type** keeps how the drawing looks, page by page, but not its formulas or its master shapes. See [Save a drawing as a .drawio diagram](topic:save-drawio-diagrams).

## Read the card after a save {#note}

After a save into another format, a card over the drawing may say what the file keeps in DiaCraft's own way. It says, in plain words:

- the kinds of data the type has no place for, such as line ends, gradients, style names or window settings, which DiaCraft keeps inside the file and reads back;
- that the file carries a macro project or embedded objects that other programs may not show;
- how many digital signatures in the file no longer match it.

DiaCraft also reads the new file back and compares it with the drawing. When a part differs, the card says which kinds of things differ and how many. Some things are written as the values a formula worked out, where the type has no place for the formula, and the card lists those under *Written as values the file format holds*. If DiaCraft could not read the file back, the card says that the file was written but not checked, and why.

The card does not stop the save: the file is written before the card shows. Read it, and close it with its button. The next save replaces it, and New or Open takes it away.

## Keep a working copy {#working-copy}

Every save into another type gives up some of what DiaCraft knows about the drawing, if only for other programs. Keep a `.diacraft` copy as your working copy, and save to the other type each time you share the drawing. Steps are in [DiaCraft's own files](topic:diacraft-files#working-copy).

## Check before a save {#check}

The window does not check a type before a save: the card comes after it. A program can ask first with the command `file.check_compatibility`, which makes the file in memory, says what it would keep and what differs, and writes nothing.

From the command line, `diacraft-cli convert` saves a drawing as another type without the window, and prints what the save kept. See [Run DiaCraft from the command line](topic:use-diacraft-cli#convert).
