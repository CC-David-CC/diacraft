---
id: theme-effect-choices
title: Change a theme's effects or connectors
summary: Give a themed page the effects or the connectors of another scheme, and keep the page's theme, colours and fonts.
keywords: theme, effects, connectors, scheme, shadow, glow, bevel, reflection, soft edges, fill, line, variant, design, variants, tile
site: no
---
A theme has parts that a drawing selects one by one. The **effects** are how a theme paints shapes: their fills, their line styles and their shadows. The **connectors** are how it paints connectors. You can give a themed page the effects or the connectors of another scheme, and keep everything else of its own theme.

## In the window

1. Open the menu of the [Variants](ctl:ThemeVariantsGallery) gallery with the arrow at its end.
2. Choose [Effects](ctl:ThemeEffectsGallery) or [Connectors](ctl:ThemeConnectorsGallery).
3. Click a tile.

Each tile is a small drawing in the page's own colours: a rectangle for effects, and two squares with a connector for connectors. The tile of the page's own scheme is marked. A page whose scheme is not in the list marks none. Point at another tile to see it on the page before you choose it. The click is one step.

Both entries are greyed while the page has no theme.

## With a command

- [Theme Effects](cmd:theme.effects) takes a `scheme` and gives the page that scheme's effects.
- [Theme Connectors](cmd:theme.connectors) takes a `scheme` and gives the page that scheme's connectors.

The schemes are those of the five built-in themes (`tidepool`, `fernwood`, `cinderglow`, `inkstone` and `plumline`) and twelve more that are not themes: `moonhalo`, `barkprint`, `mistpane`, `thistledown`, `fenlight`, `brookpebble`, `riverglass`, `fogmeadow`, `switchback`, `honeydusk`, `pewtermark` and `dewbead`. The `scope` is the page, or `all` for every page that has a theme. The page must have a theme: apply one from the [Themes](ctl:ThemesGallery) gallery first.

DiaCraft draws the glow of Fenlight, the reflection of Riverglass and the soft edges of Fogmeadow on the page, in PNG, SVG and PDF files and in print, but not in an EMF picture. DiaCraft draws the bevels of Brookpebble, Pewtermark and Dewbead too, lit with the light and the material the theme gives them.

Each command is one step, and [Undo](cmd:edit.undo) takes it back. A page that already has the scheme is not changed.

## What stays as you set it

The page keeps its theme, its colours, its fonts and its variant. A fill, a line or a shadow that you set on a shape stays. A shape that does not follow the theme keeps its look. A shape on a locked layer is not changed, and neither is a number that a theme effects lock or a theme connectors lock keeps.

## In a saved drawing

A DiaCraft or VSDX drawing keeps the choice. DiaCraft stores it as one theme in the file: a copy of the page's theme that carries the effects or the connectors you chose. Choose the theme again in the [Themes](ctl:ThemesGallery) gallery to go back to its own.
