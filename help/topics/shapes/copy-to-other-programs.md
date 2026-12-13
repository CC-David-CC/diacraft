---
id: copy-to-other-programs
title: Copy shapes and text to other programs
summary: What another program gets when you copy shapes, as a picture in SVG, PNG, HTML or EMF, and how a label's words keep their formatting.
keywords: copy, other programs, word processor, image editor, picture, image, PNG, SVG, EMF, metafile, PDF, TIFF, HTML, rich text, RTF, labels, text, formatting, clipboard
site: no
---
When you copy shapes in DiaCraft, other programs get a picture of them, and the words of their labels where a program reads them. When you copy words of a label, a word processor gets them with their formatting.

## Other programs {#other}

In the desktop app, other programs get a picture of what you copied. The shapes' labels travel in the picture's HTML and in DiaCraft's own copy, not as plain text: a program that asks for text gets none from a copy of shapes, so it takes the picture. Shapes with no label have none in the HTML either. Copying selected words in a shape's text box copies them with their formatting ([The text of a label](#label-text)).

- The picture holds only the shapes you copied, on a clear background, even when other shapes lie between or over them. A copy with nothing selected gives a picture of the whole page.
- The picture is of the shapes as they were when you copied them, whatever you change afterwards.
- It is offered as SVG, as PNG and as HTML; on Windows also as an EMF vector picture, just after the SVG, and as a bitmap, and on macOS also as PDF and TIFF. The program you paste into takes the form it knows best.
- The EMF picture holds two sets of drawing instructions, EMF+ and plain EMF, and a program draws the set it knows. In a program that reads EMF+, each line keeps its exact width, ends, corners and dashes, and a see-through fill stays see-through. Labels are text in both sets. In a program that reads only plain EMF, a see-through fill is drawn in solid pieces, each in its colour mixed with what lies under it, and a label that shows under it is drawn again over it, tinted (a label that opaque shapes hide stays hidden), so the picture is not see-through where it is pasted. There, too, a line with round ends and corners and no dashes stays a line, and any other line, a dashed one included, is the filled shape of the area it covers: when such a program breaks the picture into shapes, that line becomes a filled shape whose width, ends and dashes no longer change as a line's.
- [Copy Page as Picture](cmd:window.copyPagePicture) puts the picture of a whole page there, in the same forms, with no shapes and no labels: see [Copy a page as a picture](topic:copy-and-paste#page-picture).
- A very large picture is left out in some forms, and DiaCraft names the forms it left out and why. When the EMF is left out, the status bar says "The EMF picture was left out:" and the reason. The shapes are still copied.

Paste takes what the system clipboard holds: shapes you copied before are not pasted in place of what you copied last in another program. If the system clipboard does not take a copy, or does not answer, or changes while DiaCraft reads it, DiaCraft says so.

## The text of a label {#label-text}

While you edit a shape's text, select some of it and press [Copy](key:Cmd+C) or [Cut](key:Cmd+X), or choose [Copy](ctl:Copy) or [Cut](ctl:Cut) on the Home tab. The text stays open for you to go on typing. With no words selected, the two buttons are greyed. DiaCraft puts the words on the clipboard with their formatting, and as plain text beside it, so that a word processor keeps the formatting and a plain editor takes the words. The desktop app writes Rich Text Format; the web app writes HTML, because browsers carry no rich text format.

- The formatting kept is each run's font, size, colour, bold, italic and underline, and each line's alignment and reading direction. Bullets, indents, tab stops, strikethrough and the letter case are not kept.
- A field's value is copied when your selection covers its place. Selecting the whole text copies what the label shows.
- Cut takes the words out of the text you are editing. Undo brings them back with the rest of what you changed in that edit.
- For a very long selection, or one with very many formats, only the plain text is copied, and DiaCraft says why.
- A text box you are drawing, which is not a shape yet, and other boxes you type in, copy plain text.
- Where the system clipboard cannot hold more than one form, the plain text is copied.

The [Copy Text](cmd:text.copy) command, which programs that drive DiaCraft call, gives the characters you name of a shape's label in the same three forms: plain text, Rich Text Format and HTML. It changes nothing and puts nothing on the system clipboard.

To copy shapes into another DiaCraft drawing or window, see [Copy shapes between drawings and windows](topic:copy-between-drawings).
