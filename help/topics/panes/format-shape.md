---
id: format-shape
title: Format shapes in the Format Shape pane
summary: The Format Shape pane sets the fill, the line, the effects and the alt text of the shapes selected, and shows each change on the page at once.
keywords: format shape, format pane, fill, line, gradient, pattern, transparency, weight, dash, arrows, rounding, compound, cap, effects, shadow, reflection, glow, soft edges, 3-d, alt text, f3
description: Use DiaCraft's Format Shape pane to set the fill, line, effects and alt text of the shapes you select, with each change shown on the page as you make it.
---
The Format Shape pane holds every setting of a shape's look in one place: its fill, its line, its effects and its alt text. It formats the shapes selected, and each change shows on the page at once.

## Open the pane {#open}

Select one or more shapes, then press [F3](key:F3) or choose **Format Shape** in a shape's right-click menu. The menus of the Home tab open it too: [Fill Options...](ctl:FillDialog) at the foot of the Fill menu, [Line Options...](ctl:LineDialog) at the foot of the Line menu, and the Options rows of the Effects menu, which open it on their section. With nothing selected, the pane says to select a shape.

The pane has three tabs along its top: **Fill & Line**, **Effects** and **Alt Text**. Choosing a tab changes nothing in the drawing.

## Fill & Line {#fill-line}

Under **Fill**, choose **No fill**, **Solid fill**, **Gradient fill** or **Pattern fill**:

- A solid fill has a colour and a **Transparency**.
- A gradient has a kind (Linear, Radial, Rectangular or Path) and its stops, each with a colour, a position and a transparency. **Add stop** and **Remove stop** change them.
- A pattern has one of 24 patterns, such as Grid or Light speckle, with a colour for its marks and one for between them.

Under **Line**, choose **No line**, **Solid line** or **Gradient line**, then:

- The colour and the **Transparency**.
- **Width**, the line's weight in points. The buttons beside the box make it thinner or thicker by a quarter point.
- **Dash type**, **Compound type** (such as Double or Thick-thin) and **Cap type** (Round, Flat or Square).
- **Begin arrow** and **End arrow**, with their sizes, from Very small to Colossal.
- **Rounding**, how round the corners are.

The colour buttons open the same palettes as the Home tab, with **More Colors...** at their foot: see [Choose any colour with More Colors](topic:more-colors).

## Effects {#effects}

Six sections, each under a heading you click to open or close it, such as Shadow with its Presets, Color, Transparency, Size, Blur, Angle and Distance: **Shadow**, **Reflection**, **Glow**, **Soft Edges**, **3-D Format** and **3-D Rotation**. Which sections are open belongs to DiaCraft, not to the drawing: a new drawing keeps them as they are, and DiaCraft starts with Shadow open. See [Shape effects](topic:shape-effects) for what each one does.

## Alt Text {#alt-text}

What a screen reader says in place of the shape: a short **Title** first, then a longer **Description**. Each takes at most 255 characters.

- A text the shape takes from its master shows in grey in the empty box, with a line that says where it comes from. Type to give the shape its own; **Use master's text** goes back to the master's.
- With several shapes selected, a box shows the text they share, or **(multiple values)** where they differ, and what you type goes to all of them.
- **Clear Alt Text** empties both texts of every shape selected.

A text is sent when you press [Enter](key:Enter) in the Title box or leave a box; [Esc](key:Escape) puts the old text back. The alt text of a page is on Page Setup's Alt Text tab: see [The Page Setup dialog](topic:page-setup-dialog#alt-text).

## Changes and undo {#undo}

Each change is one step that [Undo](cmd:edit.undo) takes back. A weight or a rounding you type goes to the shapes the box showed when you clicked it. A value out of range, such as a weight of nothing, is refused in words. A shape whose format is protected, or on a locked layer, is left as it is: see [Shapes locked against changes](topic:locked-shapes#format).
