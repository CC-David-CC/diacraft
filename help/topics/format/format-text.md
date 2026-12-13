---
id: format-text
title: Format text with the Text dialog
summary: The Text dialog's six tabs: font, character spacing, paragraphs, the text block, tab stops and bullets, all in one undo step.
keywords: text dialog, font, size, case, superscript, subscript, language, transparency, scale, spacing, indent, line spacing, margins, tab stops, bullets
site: no
---
The Text dialog sets every property of the text of the shapes you selected, or of the characters you selected in the text box that is open. Nothing changes until you choose **OK**, and then everything you changed is one step that one undo takes back. **Cancel** and Escape change nothing.

## Open the dialog {#open}

1. Select one or more shapes, or select some characters in a text box.
2. Choose the launcher at the corner of the Font group ([Font](ctl:FontDialog)) or of the Paragraph group ([Paragraph](ctl:ParagraphDialog)), or press F11 (Command+T on a Mac).

Each box shows what the selection has. A box is blank when the shapes differ in it, and a blank box that you leave alone changes nothing.

## Font {#font}

- **Font**: type part of a name to narrow the list, then choose a face. The desktop app carries **Caveat**, a handwriting face, so that one is in the list on every computer; the web app does not have it. A drawing keeps the name of a face, so another program shows Caveat only on a computer that has it. Caveat's letters are small for their size and its lines are thin, so give a label set in it a larger size than usual. Every DiaCraft app, the web app too, carries **DejaVu Sans**, the face of the themes the BPMN Diagram, Basic Flowchart and other templates start with, so their words break into lines the same way on every computer.
- **Size**: type a size in points, or choose one from the list beside the box (6 to 60 points).
- **Bold**, **Italic**, **Underline** and **Strikethrough**.
- **Case**: Normal, All Caps, Initial Caps or Small Caps. Case changes how the letters show, never the text itself.
- **Position**: Normal, Superscript or Subscript.
- **Language**: the language of the text. Type part of a name or a tag such as fr-FR to narrow the list.
- **Transparency**: from 0% (opaque) to 100% (clear). Type a percentage or move the slider.
- **Color**: a colour of the palette, or **Other** for a colour written as #RRGGBB.

## Character {#character}

- **Scale**: how wide the characters are, from 1% to 600%. Type a value or choose one from the list.
- **Spacing**: Normal, Expanded or Condensed, by the amount in **By**, in points. By is greyed while the spacing is Normal.

## Paragraph {#paragraph}

- **Alignment**: Left, Centered, Right, Justified or Distributed.
- **Before text**, **After text** and **First line**: the indents. A negative First line makes a hanging indent.
- **Space before**, **Space after**: the space around each paragraph, in points.
- **Line spacing**: a percentage of the text's size, such as 120%, or an exact height, such as 14 pt.

Indents are shown in millimetres on a page with metric rulers and in inches on any other. You may type any unit, such as 6 mm or 0.25 in.

## Text Block {#text-block}

- **Vertical alignment**: Top, Middle or Bottom.
- **Margins**: the space between the edges of the text block and the text, in points.

The text background is not available yet.

## Tabs {#tabs}

The list shows the tab stops of the whole text, with their alignment. A text with several paragraphs on different stops shows the stops of its first paragraph when you select the shape, and those of the paragraph the caret is in when you edit the text. **OK** leaves the text one set of stops, which every paragraph uses.

1. Type a place in **Tab stop position** and choose Left, Center, Right or Decimal.
2. Choose **Add**. To change a stop, select it in the list, change the place or the alignment and choose **Modify**.
3. **Remove** takes out the stop selected, and **Remove All** every stop.

When the shapes selected have different tab stops, the list shows the stops of the first shape you selected, or of the one at the back when you dragged a box round them. Number the stops of the list from the left: the first, the second, and so on. **OK** compares the list with how it opened, stop by stop in that order. Every shape selected takes the stop you see in each place where you changed a stop or added one, has no stop in each place the list lost one, and keeps its own stop in every other place. So a shape with 1 inch, and a list that opened as 2 inches and ended as 0.5 inch and 2 inches, ends with 0.5 inch and 2 inches. The stops are then in order of place, and a stop never sits at a place another already holds. A list that ends as it opened changes nothing, except that **Remove All** on an empty list still takes every shape's stops away. A selected group counts as one shape. The list shows the group's own stops, which are none unless you gave it some, and **OK** gives the group and every shape inside it the same change. Select a shape inside the group to see its own. **OK** makes one step. If a shape's stops cannot be written back, **OK** says so and nothing changes.

**Default tab stops** is the distance between the stops a tab goes to past the last stop of the list. A text holds at most 60 stops.

## Bullets {#bullets}

Choose a style, or **None** to take the bullets away. The boxes below are greyed while None is chosen.

- **Bullet characters**: characters that stand in for the mark.
- **Bullet font size**: a percentage of the paragraph's first character, such as 80%, or a size, such as 14 pt.
- **Text position**: where the text after the bullet starts.
