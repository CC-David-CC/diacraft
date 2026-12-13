---
id: quick-styles
title: Give shapes a Quick Style
summary: The Shape Styles group of the Home tab: Quick Styles from the page's theme, the Fill, Line and Effects menus, and the Format Shape pane.
keywords: quick styles, shape styles, style, theme style, variant styles, allow themes, remove theme, look, format object, format shape, pane, f3, fill, line, effects, design
description: Give shapes in DiaCraft a fill, line and shadow from the page's theme in one click with Quick Styles, or set each part in the Format Shape pane.
---
The Shape Styles group of the Home tab changes how the shapes selected are painted: [Quick Styles](ctl:ShapeStylesGallery) gives them a whole look from the page's theme at once, and [Fill](ctl:FillColorGallery), [Line](ctl:LineColorGallery) and [Effects](ctl:ShapeEffectsMenu) change one part of the look.

Each choice is one step of Undo. A shape locked against formatting is left as it is. With nothing selected, Fill and Line set the look of the next shapes you draw: see [Format the next shapes you draw](topic:next-shape-formatting).

## Quick Styles {#quick-styles}

A Quick Style is a fill, a line and a shadow that the page's theme defines, in one of the theme's colours. Choose [Quick Styles](ctl:ShapeStylesGallery) to open its two grids:

- **Variant Styles**, the four styles of the page's theme variant.
- **Theme Styles**, six rows of styles from plain to bold, each in the seven colours of the theme.

Each tile shows the first shape you selected in that style, and the style it has now is marked. Click a tile to give it to every shape selected.

Some things to know:

- A Quick Style needs a theme. On a page with no theme, choose one on the Design tab first.
- A Quick Style replaces a fill or line colour you gave the shapes yourself, and from then on the shapes follow the theme: when the page gets another theme or variant, they change with it.
- The font is not changed.
- On a page with no theme, Quick Styles is greyed.

## Allow Themes {#allow-themes}

**Allow Themes**, at the foot of the [Quick Styles](ctl:ShapeStylesGallery) menu, is ticked while a shape follows the theme of its page. Clear it for the shapes selected to keep them as they are: each keeps the theme it shows now and looks the same, and a theme, a variant or a set of colours that you choose later changes the other shapes of the page and not these.

- Clearing it is one step of Undo, named **Allow Themes**. The five boxes From theme colors, From theme effects, From theme connectors, From theme fonts and From theme index of [Protection](topic:protect-shapes) read ticked for the shapes afterwards.
- Choose it again to tick it: the shapes follow the page's theme again, and take its look at once.
- A shape locked against formatting is left as it is.
- Allow Themes is greyed with nothing selected. It works on a page with no theme too: the shapes then keep their own look when a theme is chosen later.

## Remove Theme {#remove-theme}

**Remove Theme**, under Allow Themes at the foot of the [Quick Styles](ctl:ShapeStylesGallery) menu, takes the theme off the shapes selected. They take the plain look of a drawing with no theme, and the page and its other shapes keep theirs.

- It is one step of Undo, named **Remove Theme**.
- A line weight that you gave the shapes yourself is taken off too.
- The theme is not shut out for good: when you choose a theme, a variant or a set of colours for the page, the shapes take it with the others. A line weight that was taken off does not come back.
- To keep shapes as they look while the page changes its theme, clear [Allow Themes](#allow-themes) instead.
- A shape locked against formatting is left as it is.
- Remove Theme is greyed when no shape selected has a theme to take off: after you used it, and while Allow Themes is cleared.

## Fill, Line and Effects {#parts}

- [Fill](ctl:FillColorGallery) sets the inside of the shapes: a colour, a gradient, a pattern or a transparency. See [Fill shapes with colour, gradients and patterns](topic:fill-shapes).
- [Line](ctl:LineColorGallery) sets the outline, and the line of a connector: a colour, a weight, dashes and arrows. See [Format lines and arrows](topic:format-lines).
- [Effects](ctl:ShapeEffectsMenu) adds a shadow, a reflection, a glow, soft edges, a bevel or a 3-D rotation. See [Shape effects](topic:shape-effects).

To copy the whole look of one shape to others, use [Copy a shape's look with Format Painter](topic:format-painter).

## The Format Shape pane {#format-shape}

The small button in the corner of the group, [Format Object](ctl:ObjectFormatDialog), opens the Format Shape pane for the shapes selected. [F3](key:F3) and **Format Shape** on a shape's right-click menu open it too.

The pane holds every setting of the menus, and more:

- **Fill:** no fill, a solid colour, a gradient with up to ten stops of its own, or a pattern with the colour of its marks and of the ground between them, each with its transparency.
- **Line:** no line, a solid line or a gradient line, with its colour, transparency, width, compound type, dashes, cap, rounded corners and ends.
- **Effects:** the settings of each effect.

A slider shows its value on the page while you drag it, and the whole drag is one step of Undo. The rows at the foot of the Fill, Line and Effects menus and their sub-menus, such as **Fill Options...**, **More Arrows...** and **Shadow Options...**, open the pane at the right place.
