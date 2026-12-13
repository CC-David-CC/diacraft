---
id: stencil-files
title: Open and use stencil files
summary: Open a stencil file in the Shapes window, drag its shapes onto the page, close it, and save a drawing's masters as a stencil.
keywords: stencil, stencil file, open stencil, more shapes, vssx, vssm, diacraft-stencil, masters, shapes, library, close stencil, new stencil, edit stencil, save stencil
description: Open .diacraft-stencil, .vssx and .vssm stencil files in DiaCraft's Shapes window, drag their shapes onto the page, and save a drawing's masters as a stencil.
---
A stencil file holds shapes, called masters, for the Shapes window. DiaCraft opens its own stencils (`.diacraft-stencil`) and VSDX stencils (`.vssx` and `.vssm`). The stencils DiaCraft comes with are under More Shapes already: see [Use the Shapes window](topic:shapes-window).

## Open a stencil file {#open}

1. At the top of the Shapes window, choose **More Shapes**.
2. Choose [Open Stencil](cmd:shapes.openStencil), at the foot of the menu.
3. Choose the stencil file and then **Open**.

The stencil gets a title row of its own in the Shapes window, named by the stencil's title or by its file's name, and the Shapes window shows its shapes. Opening the same file again shows the stencil that is open.

A stencil file is read as it is opened, so a very large one holds the window for a moment. If DiaCraft cannot open the file, the status bar says why and nothing changes. At most 16 stencil files are open at once.

In the browser version, Open Stencil shows your browser's file chooser. See [Files in the browser version](topic:files-in-the-browser).

## Use its shapes {#use}

Drag a shape from the stencil onto the page, or select it and press [Ctrl+Enter](key:Cmd+Enter), as you do with the shapes of the built-in stencils. Each shape's picture is drawn from the stencil's own icon for it, or else from the shape's outline.

The first time a drawing takes a shape of the stencil, DiaCraft copies its master into the drawing, with the styles and colours it needs. The drawing then keeps the master, so it does not need the stencil file afterwards.

DiaCraft cannot yet copy a master that holds a picture or another part of the file it cannot carry across. Then the status bar says why, and the drawing stays as it was.

## Close a stencil {#close}

Right-click the stencil's title in the Shapes window and choose **Close**. The shapes you took from it stay in the drawing.

Stencil files stay open when you open or start another drawing. If a stencil's file was moved or changed into something else in the meantime, it is closed, and the status bar names it.

## Save shapes as a stencil {#save}

[Save As](cmd:file.save_as) offers the stencil types `.vssx` and `.vssm` for a drawing too. The new file offers other drawings the masters the drawing holds, such as those of the shapes it took from stencils. Its pages are kept in the file, but a stencil does not offer them.

A stencil file opened with [Open](cmd:file.open) is opened as the stencil itself. Save writes it back as a stencil, and Save As offers only `.diacraft-stencil`, `.vssx` and `.vssm` for it.

## What is not available yet {#not-yet}

These are shown but greyed, and their tips say why:

- **New Stencil (Metric)** and **New Stencil (US Units)** at the foot of More Shapes, and [New Stencil (US Units)](ctl:NewBlankStencilUS) and [New Stencil (Metric)](ctl:NewBlankStencilMetric) on the Developer tab.
- **Show Document Stencil** in More Shapes.
- **Edit Stencil**, **Save**, **Save As...** and **Properties...** on a stencil title's menu.

So you cannot yet change the masters of a stencil in the Shapes window, or make an empty stencil there.
