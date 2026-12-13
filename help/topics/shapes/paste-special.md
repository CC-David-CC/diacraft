---
id: paste-special
title: Choose what a paste takes with Paste Special
summary: Paste one form of what the clipboard holds, such as a picture instead of shapes, or text instead of HTML.
keywords: paste special, paste as, format, clipboard, picture, PNG, SVG, bitmap, text, unformatted, HTML, rich text, files, choose
site: no
---
A program that copies something often puts it on the clipboard in several forms at once: a drawing as SVG and as a PNG picture, a web page as HTML and as plain text. [Paste](ctl:PasteMenu) takes the first form DiaCraft reads. Paste Special lists every form DiaCraft reads and lets you choose one.

## Paste one form {#choose}

1. Copy something in another program, or in DiaCraft.
2. Choose [Paste Special...](ctl:PasteSpecialDialog) in the Paste menu, or press its key: Ctrl+Alt+V, and Shift+Command+V on a Mac. You can also right-click an empty part of the page, or a picture, and choose Paste Special....
3. In the **As** list, choose the form to paste. The **Result** line under it says what you get: shapes you can edit, a picture, or a text box.
4. Choose **OK**.

The list shows the forms in the order Paste tries them, and the first one is selected: it is the one Paste would take. A form is listed once however many names the clipboard gives it. The names you may see are DiaCraft Shapes, SVG, Enhanced Metafile, Windows Metafile, PNG, Bitmap, BMP, TIFF, JPEG, HTML, Rich Text, Unformatted Unicode Text and Files.

What you paste goes where Paste would put it: from the right-click menu, where you clicked, and after a click on an empty part of the page with nothing selected, at that click. It is one step of Undo, and it is selected afterwards.

## When nothing is pasted {#nothing}

- If the form you chose is broken or too large, DiaCraft says why and pastes nothing. It never pastes another form in its place, so choose another form yourself if you want one.
- If the clipboard changed after the dialog listed it, for example because you copied something else, nothing is pasted. The dialog says so and lists what the clipboard holds now.
- If the clipboard holds nothing DiaCraft reads, the list is empty and **OK** stays unavailable.

**Cancel**, or Esc, closes the dialog and changes nothing.

## What it does not do {#limits}

**Paste link** and **Display as icon** are shown and always unavailable: DiaCraft does not link to another program's data or embed it as an object.

Paste Special works in the desktop app. It is not available in the web app, and a program's call over the control channel does not read the system clipboard, so it never opens the dialog.

See [Paste from other programs](topic:paste-from-other-programs) for the forms Paste reads and their limits.
