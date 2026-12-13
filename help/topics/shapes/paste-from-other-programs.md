---
id: paste-from-other-programs
title: Paste from other programs
summary: What Paste makes of what you copied elsewhere: shapes from SVG, a picture from EMF or a bitmap, a text box from text, and pictures from copied files.
keywords: paste, other programs, clipboard, picture, image, screenshot, SVG, EMF, WMF, PNG, JPEG, BMP, TIFF, HTML, text, files, file manager, limits
site: no
---
Paste puts on the page what you copied in another program: a drawing, a picture, text or files. DiaCraft picks the form it reads best from what the clipboard holds.

## Paste from other programs {#from-other}

In the desktop app, Paste also puts on the page what you copied in another program. DiaCraft takes the first of these that the clipboard holds:

1. DiaCraft shapes.
2. An SVG drawing, as shapes you can edit, at its size. One that uses something DiaCraft cannot make into shapes, such as a picture, a filter or a mask, is passed over, and the next form on the clipboard is pasted, such as the picture beside it.
3. A vector picture: EMF or WMF, as a picture shape at its size. On Windows this includes the EMF picture that other programs put on the clipboard, which is pasted in place of the PNG beside it.
4. A bitmap: PNG, a Windows bitmap, BMP, TIFF or JPEG, as a picture shape at its size at 96 pixels to the inch, kept within the page.
5. HTML: the picture inside it, else a diagram its text holds (see [Copy and paste shapes](topic:copy-and-paste#diagram-text)), else its text in a text box. DiaCraft does not fetch a picture from the web or from a file the HTML names.
6. Rich text or plain text: a diagram the text holds, as shapes, else a text box with the text, without its formatting.
7. Files copied in a file manager: each picture among them, an SVG file as a picture too (SVG that a program offers pastes as shapes, as in 2). A paste does not open a drawing; when the files hold no picture, DiaCraft asks whether to open the first drawing. A file manager on macOS or Linux may put the names of the files there as text too, and then Paste makes a text box of them.

What you paste with the right-click menu goes where you click, as does a paste after a click on an empty part of the page; otherwise it goes to the middle of the page, a step further for each paste of the same thing. Each paste is one step of Undo.

DiaCraft refuses a format that is broken or too large, says why and pastes nothing, even if the clipboard holds the same thing in another form. The one exception is the EMF picture that Windows programs offer: when DiaCraft cannot read it, or it is too large, the next form on the clipboard is pasted instead, such as the PNG beside it. When no form on the clipboard can be pasted, DiaCraft says why for the first one it tried. A picture may be at most 64 MiB and 64 megapixels, a bitmap at most 40 megapixels, and text at most 100,000 characters. A list may name at most 64 files on this computer; network addresses are not read.

On Windows, an older Windows metafile that a program offers alone, without an EMF picture, is not read, and files copied in the file manager are read.

To paste another of the forms the clipboard holds, such as the picture instead of the shapes, use [Paste Special](topic:paste-special). To make a link to a copied address, or to the saved drawing you copied shapes from, use [Paste as Hyperlink](topic:paste-as-hyperlink).
