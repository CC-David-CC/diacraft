---
id: opendocument-drawings
title: OpenDocument drawings
summary: Open and save OpenDocument drawings (.odg), drawing templates (.otg) and flat drawings (.fodg), and what to do when a change cannot be saved into one.
keywords: odg, otg, fodg, opendocument, odf, open document, drawing, template, flat, xml, open, save, refused, cannot save, undo, signature
description: DiaCraft opens and saves OpenDocument drawings (.odg), templates (.otg) and flat drawings (.fodg). See what Save keeps and what to do when a save is refused.
---
DiaCraft opens and saves OpenDocument drawings. Save writes your changes into the drawing's own file and keeps the rest of the file as it was.

## The three types {#types}

| Type | What it is | Opens as |
|---|---|---|
| `.odg` | An OpenDocument drawing, a package of several parts | The drawing itself. Save writes it back as an `.odg`. |
| `.otg` | An OpenDocument drawing template | A new drawing made from the template, with no file yet |
| `.fodg` | A flat OpenDocument drawing: the whole drawing in one XML file | The drawing itself. Save writes it back as a flat file. |

DiaCraft tells the type of a file by what is in it, not by its name.

## Save an OpenDocument drawing {#save}

[Save](cmd:file.save) writes only what you changed into the file: a shape you moved, a text you typed, a shape you added. The parts of the file that your changes did not touch keep their bytes. After the save, DiaCraft reads the file back and compares it with the drawing.

A drawing opened from an `.odg` is saved as an `.odg` by Save, whatever you do to it. To save it as another type, use [Save As](cmd:file.save_as): it offers `.odg`, `.otg`, DiaCraft's own types, the `.drawio` types and the VSDX types.

## When a change cannot be saved {#refused}

Some changes cannot be written into an OpenDocument file yet. Then Save writes nothing, a message names the change that cannot be written, and your drawing keeps all its changes. Choose one way out:

1. Undo that change with [Undo](cmd:edit.undo), then save again, or
2. Save the drawing with Save As as a `.diacraft` file, which keeps every change.

The file on the disk stays as it was until a save works.

## Flat drawings {#flat}

A `.fodg` holds the drawing in one XML file. Save writes your changes back into that file, as a flat file, whatever it is called. Save As does not offer the flat type: it writes a `.diacraft` file, an `.odg` or `.otg` package, a diagram or a VSDX type, and leaves the `.fodg` as it was.

## Templates {#templates}

Opening an `.otg` starts a new drawing made from it, and the template file is not changed. To make an OpenDocument template, save a drawing with Save As as an `.otg`. See [Make and change a template](topic:make-a-template).

## Another program's save {#other-programs}

After you save a drawing as an `.odg`, a message may say that it holds behaviour that another program's save of the file would drop, such as shapes with formulas that read other shapes, or shapes with data rows. DiaCraft keeps them in the file, but another program that saves the file can drop them, give the shapes new numbers and route the connectors again. Keep a `.diacraft` copy of a drawing that other people edit elsewhere.

A drawing that came from a VSDX file or a `.diacraft` file is written as a whole new `.odg`. What it holds that an OpenDocument drawing has no place for is kept inside the file in DiaCraft's own way, and a card says so after the save. See [Save in another format](topic:save-across-formats).

## Signed drawings {#signatures}

DiaCraft keeps the signature of a signed drawing as it is, and does not sign files itself. Once you change the drawing and save it, the signature no longer matches the file.

A stencil is never saved as an OpenDocument file.
