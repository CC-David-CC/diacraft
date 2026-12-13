---
id: copy-and-paste
title: Copy and paste shapes
summary: Copy, cut and paste shapes, put a copy where you click, paste a diagram copied as diagram text, and copy a whole page as a picture.
keywords: copy, cut, paste, clipboard, duplicate, paste duplicate, shapes, place, step, diagram, diagram text, drawio, XML, other editor, ctrl+c, ctrl+x, ctrl+v, copy page as picture, page picture, page tab
site: no
---
Copy or cut the shapes you select, and paste them where you want them. A diagram copied in another editor as diagram text pastes as shapes too.

## Copy and paste {#copy}

1. Select the shapes.
2. Choose [Copy](ctl:Copy) or [Cut](ctl:Cut).
3. Choose [Paste](ctl:PasteMenu).

With nothing selected, [Copy](ctl:Copy) copies every shape of the page you see. Cut needs a selection.

While you edit a shape's text, the two buttons take the words you select instead: see [The text of a label](topic:copy-to-other-programs#label-text).

[Undo](cmd:edit.undo) after a cut or a delete gives the shapes back and selects what was selected before it, in place of anything you have selected since. If you went to another page, DiaCraft shows the page of those shapes again.

In the drawing the shapes came from, a paste puts the copies a step right and down, and each further paste a step right and down of the copies before. The step is 3 % of the page's width. Paste on the right-click menu puts them where you click. Select the original again before you paste, and the copy goes a step from the original, not two. [Duplicate](ctl:PasteDuplicate), in the Paste menu, copies what is selected without the clipboard, a step right and down.

You can duplicate a shape while you are typing its text. Choose [Duplicate](ctl:PasteDuplicate) in the Paste menu, or press its key: DiaCraft keeps what you typed, closes the text and copies the shape. One [Undo](cmd:edit.undo) takes the copy away and opens the text of the shape again, so you can go on typing.

To put a copy at a particular spot, click an empty part of the page and paste: with nothing selected, [Paste](key:Cmd+V) or Paste on the ribbon puts the middle of the copies where you clicked. Selecting something, or going to another page, forgets the click, and so does the paste that used it: the next paste goes a step right and down of the copy at the click.

A right click on a blank part of the page has Cut, Copy, Paste and **Paste Special...** too, after a **Grid** menu for the grid (see [Use the drawing grid](topic:use-the-grid)). See [Choose what a paste takes with Paste Special](topic:paste-special).

## Diagram text {#diagram-text}

A diagram copied in draw.io pastes as shapes you can edit. DiaCraft reads the diagram's text in the encoded form such a copy writes, as plain XML, and in HTML that holds it:

- Each shape keeps its size, its label, its colours and its link. Groups stay groups, and connectors stay glued to the shapes they join.
- A copy made in the editor's desktop app pastes as shapes too, on Windows as on the other systems: the app puts the diagram on the clipboard as HTML and as text, and DiaCraft reads its shapes from the HTML, up to 16 MiB.
- Only the first page of a diagram of several pages is pasted, and DiaCraft says how many pages it left out.
- What DiaCraft draws in another way is said in the same words as when such a diagram is opened as a file.
- Text that only looks like a diagram is pasted as text. A diagram that is broken, or larger than 16 MiB or 50,000 shapes, is refused, and nothing is pasted.

[Copy as draw.io Diagram](ctl:CanvasCopyDrawio), on the right-click menu of the shapes, puts the shapes you selected, or the page you see when none is selected, on the clipboard as diagram text. Paste it in that editor. It holds:

- Rectangles, ellipses, diamonds, triangles, text boxes, pictures (PNG, JPEG, GIF, BMP, WebP and SVG), groups and connectors, with their labels, colours, line widths, dashes, shadows, protection (a locked aspect ratio too), connection points, links and glue. A text that is not in the middle of its shape keeps its place.
- The labels with their formats (bold, italic, size, colour, alignment and bullets), the shape data, the tooltip, and fields of data, page and file names as the other editor's own placeholders. Only a shape's first link is copied, and only when it is a web or email address. DiaCraft says how many links it left out.
- Any other outline as a shape drawn from its own path.
- A picture of another kind, and an outline too large to write, as a rectangle. DiaCraft says how many.
- A connector with a route too long to write as a straight or shortened one. DiaCraft says how many.

Your shapes copy in DiaCraft is not changed, but the clipboard now holds the diagram text: Paste in DiaCraft makes the same shapes from it.

To paste another of the forms the clipboard holds, such as the picture instead of the shapes, use [Paste Special](topic:paste-special). To make a link to a copied address, or to the saved drawing you copied shapes from, use [Paste as Hyperlink](topic:paste-as-hyperlink).

## Copy a page as a picture {#page-picture}

[Copy Page as Picture](cmd:window.copyPagePicture) puts a picture of a whole page on the clipboard, for a word processor, a slide or an image editor. Right-click the page's tab and choose **Copy Page as Picture**.

- It copies the page of the tab you right-clicked. A background page can be copied too, and so can a page with no shapes, which gives a white page.
- The picture is the whole page on white paper, with the backgrounds the page shows behind it. It has no guides and no grid, and shapes on a layer that does not print are left out, as in an exported picture.
- Only the picture goes on the clipboard, whatever is selected: SVG and PNG, with an EMF picture and a bitmap on Windows and PDF and TIFF on macOS, as [Copy shapes and text to other programs](topic:copy-to-other-programs) says. The shapes do not go, so a paste in DiaCraft makes one picture shape the size of the page, and not the shapes.
- The picture is the page as it is now, at 96 pixels to the inch. A page that is past 16,384 pixels a side gets no bitmap, and the status bar says so; its SVG and EMF are still copied.
- The drawing does not change, and there is no step for Undo to take back. The status bar says "Copied page" and the page's name.

A program that drives DiaCraft runs the command on a window that is open. To write the picture of a page to a file instead, use [Export](cmd:file.export) with the page.

## More about the clipboard {#more}

See [Copy shapes between drawings and windows](topic:copy-between-drawings), [Copy shapes and text to other programs](topic:copy-to-other-programs) and [Paste from other programs](topic:paste-from-other-programs).
