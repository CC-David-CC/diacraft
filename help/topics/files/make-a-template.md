---
id: make-a-template
title: Make and change a template
summary: Save a drawing as a template, start new drawings from your template file, and change a template you made.
keywords: template, own template, custom template, make, create, save as template, diacraft-template, vstx, vstm, otg, change template, edit template, start, new drawing
description: Make your own template in DiaCraft: save a drawing as a .diacraft-template, .vstx, .vstm or .otg file, start new drawings from it, and change it later.
---
A template is a drawing to start others from: its pages, page setup, theme, stencils and any shapes it holds. Opening a template never changes it: it starts a new drawing made from it. The templates DiaCraft comes with are in File, New: see [Start a drawing from a template](topic:start-from-template).

## Make a template {#make}

1. Set up a drawing the way new drawings should start: the pages and their size, the theme, a title block or a frame, and the shapes every drawing needs.
2. Choose [Save As](cmd:file.save_as).
3. Choose a template type:
  - **DiaCraft template (.diacraft-template)** keeps everything DiaCraft knows about the drawing.
  - `.vstx`, or `.vstm` when the drawing holds macros, makes a VSDX template.
  - **OpenDocument drawing template (.otg)** makes an OpenDocument template.
4. Give it a name and save.

The drawing you have open is now that template file. Save writes to the template, so start your next drawing from it as below.

## Start a drawing from your template {#use}

1. Choose [Open](cmd:file.open), or press [Ctrl+O](key:Cmd+O) and choose **Browse**.
2. Choose the template file.

DiaCraft makes a new drawing from it. The new drawing has no file yet: the first Save asks for a name, with `.diacraft` first among the types. The template stays as it was.

You can also drop a template file on the window.

## Change a template {#change}

The window opens a template only as a new drawing. To change the template itself:

1. Open the template. A new drawing is made from it.
2. Make your changes.
3. Choose Save As, choose the template's type, and give the template's own name in its folder.
4. When the Save dialog asks whether to replace the file, say yes.

A program can open the template file itself instead, with the command `file.open` and `edit_template` set to true. Then Save writes the template.

## What is not available yet {#not-yet}

**Personal** on the New page is greyed: DiaCraft has no folder of your own templates yet, so your templates are not listed there with the built-in ones. Open them with Open. The search box of the New page finds the built-in templates only: see [Find a template](topic:start-from-template#search).
