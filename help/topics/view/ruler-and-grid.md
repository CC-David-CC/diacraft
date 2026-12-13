---
id: ruler-and-grid
title: Set the grid and the rulers
summary: Use the Ruler & Grid dialog to set the rulers' tick marks and zero and the grid's spacing and origin, across and down.
keywords: ruler and grid, ruler, rulers, subdivisions, tick marks, ruler zero, zero point, grid, grid spacing, minimum spacing, fixed grid, fine, normal, coarse, grid origin, units
site: no
---
The Ruler & Grid dialog sets how the rulers and the grid of a page look. These settings belong to the page and are saved with the drawing. They never move a shape, and exported pictures show no grid and no rulers.

## Open the dialog

1. Open the View tab.
2. Choose the small arrow at the corner of the Show group, [Ruler & Grid](ctl:RulerAndGridDialog). The dialog shows the settings of the page on view.
3. Change what you need, then choose OK.

You can also right-click a blank part of the drawing area and choose **Grid** > [Grid Settings...](ctl:CanvasGridSettings).

## The settings

Each setting has a Horizontal and a Vertical column, so the two directions can differ.

| Setting | What it does |
|---|---|
| Subdivisions | How many tick marks a ruler shows: Fine, Normal or Coarse. |
| Ruler zero | Where a ruler reads 0, from the page's left edge, or up from its bottom edge. |
| Grid spacing | Fine, Normal and Coarse change the lines as you zoom. Fixed keeps them the same distance apart at every zoom. |
| Minimum spacing | The smallest gap between two lines. For a fixed grid it is the gap itself, and it must be more than 0. |
| Grid origin | Where the grid starts, from the page's left edge, or up from its bottom edge. |

A blank drawing starts with Fine grids, Fine rulers and every length at 0, and some templates start with a fixed grid. Lengths are shown in the page's units. Type a number alone to use those units, or add a unit such as in, mm or cm. Moving the ruler zero here does not move the grid origin: set each one.

## What OK does

OK changes only the settings you changed, in one step that Undo takes back, and the grid and the rulers are drawn again at once. When you changed nothing, OK changes nothing.

A value the dialog cannot use, such as a negative spacing, a word that is not a length, or a fixed grid with no spacing, is explained in the dialog, which stays open so that you can put it right. Cancel, or [Escape](key:Escape), closes the dialog with nothing changed.

A script sets the same values with [page.ruler_grid](cmd:page.ruler_grid), and reads them with [page.ruler_grid_settings](cmd:page.ruler_grid_settings). See [Use the drawing grid](topic:use-the-grid) for how the lines are drawn and how shapes snap to them.
