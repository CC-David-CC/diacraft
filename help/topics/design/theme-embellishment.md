---
id: theme-embellishment
title: Change a page's theme embellishment
summary: Set how much detail a page's theme asks of shapes that read it: automatic, low, medium or high.
keywords: theme, embellishment, level, automatic, low, medium, high, variant, design, variants, uml, class
site: no
---
A themed page has an **embellishment level**. It says how much detail the theme asks of a shape. The levels are `automatic`, `low`, `medium` and `high`. Automatic takes the level of the page's style variant, and every page starts there.

This is not the **Embellishments** stencil of ornaments in the [Shapes window](topic:shapes-window#embellishments).

## In the window

1. Open the menu of the [Variants](ctl:ThemeVariantsGallery) gallery with the arrow at its end.
2. Choose [Embellishment](ctl:EmbellishmentGallery).
3. Click **Automatic**, **Low**, **Medium** or **High**.

The page's level is marked. The entry is greyed while the page has no theme.

## With a command

[Embellishment](cmd:theme.embellishment) takes a `level`. The `scope` is the page, or `all` for every page that has a theme. The page must have a theme: apply one from the [Themes](ctl:ThemesGallery) gallery first.

The command is one step, and [Undo](cmd:edit.undo) takes it back. A page that already has the level is not changed.

## Which shapes change

Only a shape whose own formulas read the level looks different. Among DiaCraft's stencils, these are the classifier shapes of UML Class, such as Class, Interface and Enumeration:

- **Low** paints the body and the template parameter box white, dashes the box's outline and draws a heavier separator.
- **High** darkens the header band and draws a thinner separator.

Other shapes keep their look. A shape that holds a level of its own keeps it.

## In a saved drawing

A DiaCraft or VSDX drawing keeps the page's level.
