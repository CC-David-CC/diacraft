---
id: files-in-the-browser
title: Files in the browser version
summary: How the browser version opens, saves and exports files: your browser's file chooser, downloads, the name card, and closing the window.
keywords: browser, web, web app, online, download, downloads, upload, open, save, file chooser, name, drop, close window, own window, install, ctrl+w, ctrl+o, memory, tab
description: In DiaCraft's browser version, open files with your browser's chooser or a drop, save and export to your downloads or a file you choose, and keep your work.
---
The browser version of DiaCraft works on the same files as the desktop app. Your drawing stays on your own computer: it is in the page while you work, and nothing is sent anywhere.

## Open a file {#open}

Press [Ctrl+O](key:Cmd+O), or choose **Open** in the File view. Your browser's file chooser opens; choose a drawing, a template or a stencil file, and DiaCraft opens it as the desktop app does. The File view closes when you have chosen.

You can also drop files from your file manager onto the page. A drawing opens. A picture is placed where you let it go, on the page on view. One drop takes at most eight files.

The browser version has no Open page and keeps no list of recent drawings. [Open Stencil](cmd:shapes.openStencil) in the Shapes window also shows the browser's file chooser.

If the browser has too little memory for a file, DiaCraft says so and keeps your drawing. Close other tabs, or open a smaller file.

## Save a drawing {#save}

[Save](cmd:file.save) and [Save As](cmd:file.save_as) save the drawing in the same types as on the desktop, and ask the same questions.

- **Where your browser lets DiaCraft ask for a file,** its own Save dialog opens: choose the place, the name and the type there. Then the file is written where you chose.
- **Otherwise the browser downloads the file.** A card asks for the name and, where there is a choice, the type. Choosing a type changes the name's ending. Your browser saves the file to its downloads folder, under the name you give.

After the save, DiaCraft says what happened: the browser downloaded the file, or it was written to the file you chose. If the file could not be written where you chose, the browser downloads it instead, and DiaCraft says so.

The drawing counts as saved only when the browser has written the file or started the download. Until then it stays open with its changes.

While the browser is saving, DiaCraft starts no other Save, Save As, Open or New, and opens no dropped file. If you ask for one, it tells you to wait and ask again.

DiaCraft asks about unsaved changes before it opens another drawing, starts a new one or closes the window. If you choose **Save** there, that step follows when the save has finished.

If the save fails, or the browser gives no answer in 30 seconds, DiaCraft says so. Your drawing stays open with its changes, and you can save it again.

A save that DiaCraft has given up on writes nothing. If your browser asks about the file, for example *Save changes to ...?*, and you answer only after DiaCraft has said the save did not finish, the file stays as it was. A download that your browser has already started cannot be called back.

When you save a `.drawio` diagram you opened under the name of its own file, DiaCraft asks first: *Use the name ... again?* The browser may keep both files under that name, or replace the one you opened, and DiaCraft cannot tell which. Choose **Use this name** or **Cancel**.

## Export and print {#export}

[Export](cmd:file.export) and printing to a PDF hand the file over the same way: written where you choose, or downloaded. See [Export a page as a picture or a PDF](topic:export-a-picture) and [Print a drawing](topic:print-a-drawing).

## Keep your work {#unsaved}

A drawing in the page is lost when you close or reload the tab without saving it. The browser asks first when there are unsaved changes. Save often, and keep your files somewhere you can find them again.

## Close the window {#close}

[Close Window](cmd:app.closeWindow) asks about unsaved changes, as New and Open do, and then closes the window. It works in the File view and while you type a label too. A tab that the browser did not open for DiaCraft may stay open: then the status bar says to close it with the browser's own button or key.

## A window of its own {#own-window}

In a browser tab, the browser keeps some keys for itself. Some browsers can give DiaCraft a window of its own, where DiaCraft gets those keys. On the File view's Home page, under **In a window of its own**, choose [Open in Its Own Window](cmd:app.ownWindow). Where your browser does not offer it, the button is greyed, and its tip says how to do it in your browser.

Your settings are kept in the browser's own storage for this site. See also [Troubleshooting](topic:troubleshooting#keys).
