---
id: snap-and-glue
title: Set what shapes snap and glue to
summary: The Snap & Glue dialog: turn snapping and gluing on or off, choose what shapes snap to and what connectors glue to, and set how strongly each pulls.
keywords: snap, glue, snap & glue, snap and glue, snap to grid, guides, connection points, vertices, shape outlines, alignment box, extensions, intersections, snap strength, pixels, alt+f9, dialog
description: The Snap & Glue dialog of DiaCraft: turn snapping and gluing on or off, choose what a shape snaps to and a connector glues to, and set each pull's strength.
---
As you drag a shape, it snaps: it jumps to a nearby line of the grid, a guide or a point of another shape, so that shapes line up. As you drag a connector's end onto a shape, it glues: the end stays on the shape when the shape moves. The Snap & Glue dialog says what does each.

## Open the dialog {#open}

Choose the launcher of the Visual Aids group on the View tab, [Snap & Glue](ctl:SnapAndGlueDialog). The dialog opens on its General tab with the drawing's settings.

The dialog changes nothing until you choose **OK**, which applies what you changed. **Cancel** or [Esc](key:Escape) closes it with no change. The settings are the drawing's own: they are saved with the drawing, and a change marks it as changed, but it is not a step of the undo list.

## General {#general}

Two columns, each headed by its switch:

- **Snap** turns snapping on or off for the whole drawing. Under it, **Snap to** lists what a shape snaps to: Ruler subdivisions, Grid, Guides, Selection handles, Vertices, Connection points, Shape outlines, Alignment box, Shape extensions and Intersections.
- **Glue** turns gluing on or off. Under it, **Glue to** lists what a connector's end glues to: Guides, Shape handles, Shape vertices, Connection points and Shape geometry.

Tick the boxes you want and clear the others. Some boxes are saved but not acted on yet, and a line under the columns says which: an end pulled to a shape handle, a vertex or a shape's geometry is left there without glue, and Shape extensions does nothing yet.

The **Snap** box of the Visual Aids group and the **Snap on** or **Snap off** mark of the status bar turn the same switch. See [Use the drawing grid](topic:use-the-grid) for the grid itself.

## Advanced {#advanced}

**Shape extension lines** lists the lines a shape could cast for others to snap to, such as Center axes, Segment midpoints and Isometric angle lines. They are saved with the drawing, but DiaCraft draws no extension lines yet, and the angles of the isometric lines have no setting.

**Snap strength** has six rows: Rulers, Grid, Guides, Points, Geometry and Extensions. Each has a slider from **Weak** to **Strong** and a box of **Pixels**: how far, in pixels of the screen, that kind of target pulls a shape. A low number lets a shape stick to whatever is near; a high number keeps it to that kind even when others are near. The slider and the box move together. The box takes a whole number from 0 to 999; past the slider's end, the slider stays at Strong.

Extensions also sets how far the alignment lines of the dynamic grid pull. A box that does not hold a whole number from 0 to 999 is marked, and **OK** says which row to correct.

## From a program {#program}

A program reads the settings with [Snap & Glue Settings](cmd:snap.settings) and changes them with the same command the dialog's **OK** sends, which opens no dialog.
