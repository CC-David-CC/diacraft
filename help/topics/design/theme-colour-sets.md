---
id: theme-colour-sets
title: Choose a theme colour set
summary: Give a page one of 24 colour sets or one of your own, keep the theme's formats and fonts, preview a set under the pointer, and undo.
keywords: theme, colour, color, palette, set, scheme, accent, background, design, variant, colors, custom, new theme colors
site: no
---
A theme has two parts that you can choose apart. A **theme** gives a page its formats and fonts, and its own colours. A **colour set** gives the page colours only: six accents, a light and a dark background, and the text colour that goes on each.

## Choose a theme first

The [Variants](ctl:ThemeVariantsGallery) gallery, and the colour sets under its Colors menu, work only on a page that has a theme. On a page with no theme the gallery is greyed: apply a theme from the [Themes](ctl:ThemesGallery) gallery first.

A set then changes the page's colours and keeps the theme's line weights, shadows, corners and fonts.

## Give a page a colour set

1. Open the **Design** tab.
2. Open the arrow at the end of the [Variants](ctl:ThemeVariantsGallery) gallery.
3. Choose [Colors](ctl:ThemeColorsGallery).
4. Under **Built-In**, choose a set. Each row shows the set's name, a small landscape in its colours, its six accents, and its two text and background pairs.

The page takes the set in one step, and [Undo](cmd:edit.undo) takes it back. The set of the page is marked in the list.

A set begins on the page's first colour variant. The [Variants](ctl:ThemeVariantsGallery) gallery and the colour variants at the top of its Colors menu still pick among the set's four variants, as they do for a built-in theme.

## See a set before you choose it

Move the pointer over a row. The page shows what a press would make, and goes back when the pointer leaves. A preview changes nothing: no undo step and no unsaved mark. A page with very many shapes has no preview, and a note says why.

## What stays as you set it

A colour that you chose from the standard colours, or as a fixed colour, stays. A colour picked from the theme's colours follows the set. On a themed page, a shape that does not follow the theme keeps its look. A shape from a master that you made with [Apply Theme to New Shapes](topic:theme-new-shapes) off does take the set. A shape on a locked layer is not changed. When the locks leave a change nothing to do, DiaCraft refuses it and the status bar says why. A shape that holds a colour scheme of its own takes the page's, unless its theme colour lock is on.

## Go back to the theme's colours

Choose the theme again in the [Themes](ctl:ThemesGallery) gallery. That also sets the theme's first style variant.

## Your own colours

A drawing can hold colour sets of your own, with six accents, a dark colour, a light colour and a background. They are listed under **Custom**, above **Built-In**, in the [Colors](ctl:ThemeColorsGallery) menu of the drawing that holds them.

### Make a set

1. Give the page a theme. Start from a theme close to the colours you want.
2. Open the **Design** tab, the arrow at the end of the [Variants](ctl:ThemeVariantsGallery) gallery, and [Colors](ctl:ThemeColorsGallery).
3. Choose [Create New Theme Colors...](ctl:ThemeColorsCreateNew). The **New Theme Colors** dialog opens with a name, such as Custom Colors 1, and the colours the page has now.
4. Type a name of 1 to 64 characters. The name of another set or master is refused, whatever its letter case.
5. Press a colour button, for **Accent 1** to **Accent 6**, **Dark**, **Light** or **Background**. Choose a swatch, or **More Colors...** for an exact colour. The **Preview** shows all nine together.
6. Press **OK**. The set is made, and the page takes it.

**Apply** does the same and keeps the dialog open, so you can see the page and change the colours again. Each Apply or OK that changes something is one undo step. **Cancel** or Escape closes the dialog and keeps what **Apply** made.

A swatch of the theme gives the button that colour as it is now, and not a link to the theme.

### Use, change and remove a set

Press a set under **Custom** to give it to the page. The pointer on it shows it on the page first. Right-click a set for its rows:

- **Apply to All Pages** and **Apply to Current Page**. A tick shows that the page has the set.
- **Edit...** opens the **Edit Theme Colors** dialog. **OK** changes the set, and every page that uses it follows. The page on view also takes the set.
- **Duplicate** copies the set under the next free number.
- **Delete** removes the set. DiaCraft refuses while a page, a shape, a master or a style uses it, and the status bar says why.

The commands do the same work: [New Theme Colors](cmd:theme.colors_new), [Edit Theme Colors](cmd:theme.colors_edit), [Duplicate Theme Colors](cmd:theme.colors_duplicate), [Delete Theme Colors](cmd:theme.colors_delete), and [Theme Color Set](cmd:theme.color_set) with `custom:` and the set's name. The [Create New Theme Colors](cmd:window.themeColors) window command opens the dialog. A drawing that names a set it does not hold opens with a warning and shows the theme's own colours.

## What is not available yet

- Choosing one of the 24 built-in sets for every page at once from the window is not available yet. The [Theme Color Set](cmd:theme.color_set) command takes a scope for all pages.
- A set of your own belongs to the drawing that holds it. DiaCraft does not offer it in other drawings.
- The dark background and its text colour of a built-in set are held in the drawing. Switching a page to the dark pair is not available yet.

A saved drawing keeps the set: its colours and the page's choice, in a DiaCraft, VSDX or OpenDocument drawing.
