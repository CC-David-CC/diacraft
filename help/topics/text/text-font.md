---
id: text-font
title: Change the font, size and style of text
summary: The Font group of the Home tab: the font and its size, bold, italic, underline and strikethrough, the case of the letters and the colour of the text.
keywords: font, typeface, font size, size, bigger, smaller, bold, italic, underline, strikethrough, case, all caps, small caps, capitals, font color, text colour, ctrl+b, ctrl+i, ctrl+u
description: Change the font, size, style, case and colour of text in DiaCraft from the Home tab's Font group, for whole shapes or for the characters you select.
---
The Font group of the Home tab changes how the text of shapes looks. It works on the shapes you select, or on the characters you select while you type in a shape.

- **Shapes selected:** each control changes the whole text of every shape selected, in one step of Undo.
- **Typing in a shape:** a control changes the characters you selected, and goes on with the text open so that you can keep typing. With the cursor in the text and no characters selected, it changes the whole text of the shape.
- **Nothing selected:** the controls set the text of the next shapes you draw. See [Format the next shapes you draw](topic:next-shape-formatting).

## Font and size {#font}

- [Font](ctl:Font) lists the fonts of your computer. The list is read the first time you open it, and says **Loading fonts** until it is ready. You can also type the name of a font in its box.
- [Font Size](ctl:FontSize) lists the sizes from 6 to 72 points. Type any size from more than 0 to 1,000 points in its box.
- [Increase Font Size](ctl:FontSizeIncrease) and [Decrease Font Size](ctl:FontSizeDecrease) go to the next size of the list, up or down, from the size of the shape you selected first. Every shape selected takes that size. Past the end of the list the step is 12 points up, to at most 1,000, or one point down, to at least 1.

## Bold, italic, underline and strikethrough {#style}

[Bold](ctl:Bold), [Italic](ctl:Italic), [Underline](ctl:Underline) and [Strikethrough](ctl:Strikethrough) turn a style on or off. Each button shows the state of what is selected:

- **Pressed** when all the text has the style. A click takes it away from all of it.
- **Half pressed**, an outline with no fill, when only some of the text has it. A click gives it to all of it.
- **Not pressed** when none of the text has it. A click gives it to all of it.

The Font and Font Size boxes are empty when the text selected uses more than one font or size.

## Change the case {#case}

[Change Case](ctl:ChangeCaseDialogClassic) shows the letters in another case without changing what you typed: **Normal**, **All Caps**, **Capitalize Each Word** or **Small Caps**. The case the text has is marked. [Ctrl+Shift+K](key:Cmd+Shift+K) turns Small Caps on and off. All Caps has a key too: Ctrl+Shift+A on Windows and Linux, Option+Command+A on a Mac.

## The colour of the text {#colour}

[Font Color](ctl:FontColorGallery) opens the colours:

- **Use Default** gives the text the colour of the page's theme again.
- **Theme Colors**, ten columns, each a colour and five lighter and darker shades of it. A theme colour follows the theme: when the page gets another theme, the text takes that theme's colour.
- **Variant Colors**, the colours of the theme's variant.
- **Standard Colors**, ten colours that stay as they are whatever the theme.
- **Recent Colors**, the last colours you chose with More Colors. They are kept until you close the window.
- **More Colors...** opens the Colors dialog, to choose any colour by its red, green and blue, its hue, saturation and lightness, or its hex value.

## More settings {#dialog}

The small button in the corner of the group, [Font](ctl:FontDialog), opens the Text dialog on its Font tab, which adds superscript and subscript, the language and the transparency of the text, and on its other tabs the spacing of the letters. See [Format text with the Text dialog](topic:format-text).

To align the text, indent it or give it bullets, see [Align, indent and list text](topic:text-paragraph).
