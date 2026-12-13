---
id: vsdx-files
title: VSDX drawings, stencils and templates
summary: Open and save the six VSDX types: drawings, stencils and templates, with and without macros, and what DiaCraft keeps of them.
keywords: vsdx, vsdm, vssx, vssm, vstx, vstm, drawing, stencil, template, macros, macro-enabled, signature, signed, open, save, keep, parts, check, types
description: DiaCraft opens and saves VSDX drawings, stencils and templates, with and without macros, and keeps the parts of a file that your edits do not touch.
---
DiaCraft opens and saves six VSDX types. They are drawings, stencils and templates, each with a type that can hold macros and one that cannot.

## The six types {#types}

| Kind | Without macros | With macros | Opens as |
|---|---|---|---|
| Drawing | `.vsdx` | `.vsdm` | The drawing itself |
| Stencil | `.vssx` | `.vssm` | The stencil file itself |
| Template | `.vstx` | `.vstm` | A new drawing made from the template, with no file yet |

DiaCraft tells the kind of a file by what is in it, not by its name, so a drawing with the wrong ending still opens as a drawing. Save keeps the kind a file has. Save As takes the kind from the type you choose.

## Open and save {#save}

Open a VSDX file with [Open](cmd:file.open), and save it with [Save](cmd:file.save). Save writes your changes into the file and keeps every part of it that your changes did not touch, so what DiaCraft does not show stays in the file as it was. After the save, DiaCraft reads the file back and compares it with the drawing.

To keep the file as it was, use [Save As](cmd:file.save_as) and give a new name. Save As offers all six VSDX types for a drawing, beside DiaCraft's own and the OpenDocument types, and the two stencil types for a stencil.

## Macros {#macros}

A `.vsdm`, `.vssm` or `.vstm` file can hold a macro project. DiaCraft keeps the project in the file, saves it again with the drawing, and never runs it. It does not show or change the macros.

Saving such a drawing as `.vsdx`, `.vssx` or `.vstx`, which cannot hold macros, asks *Leave the macros out?*: **Save without macros**, **Save as .vsdm** (the type of the same kind that holds them) or **Cancel**. Leaving them out changes only the new file: the drawing you have open keeps them. See [Save a drawing](topic:save-a-drawing#macros).

## Signed files {#signatures}

A file can carry a digital signature. DiaCraft keeps the signature as it is, and does not sign files itself. Once you change the drawing and save it, the signature no longer matches the file. Have the file signed again with the program that signed it.

## Stencils {#stencils}

To use the shapes of a `.vssx` or `.vssm` stencil in a drawing, open it in the Shapes window: see [Open and use stencil files](topic:stencil-files).

A stencil file opened with Open is the stencil itself, and Save writes it as a stencil. Its title is kept by every save. Quick Shapes have no place in a VSDX stencil: the drawing keeps your choice, and a save of a stencil leaves it out of the file.

A drawing saved as a stencil type keeps its pages in the file, but a stencil offers other drawings its masters, not its pages.

## Templates {#templates}

Opening a `.vstx` or `.vstm` starts a new drawing made from it, and the template file is not changed. To make a template, save a drawing as `.vstx`, or as `.vstm` when it holds macros. See [Make and change a template](topic:make-a-template).

## Saving from another type {#across}

A drawing that came from a `.diacraft` file, an OpenDocument drawing or a diagram is written as a whole new VSDX file. Where the drawing holds something a VSDX file has no place for, DiaCraft keeps it inside the file in its own way, and a card says so after the save. Another program that saves the file may leave that part out. See [Save in another format](topic:save-across-formats).
