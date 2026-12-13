---
id: save-a-drawing
title: Save a drawing
summary: Save a drawing to its file or under a new name and type, and answer the questions DiaCraft asks before it replaces a file or throws changes away.
keywords: save, save as, file, type, format, name, keep, store, write, unsaved, changes, replace, overwrite, changed on the disk, macros, ctrl+s, ctrl+shift+s
description: Save a drawing in DiaCraft with Save or Save As, choose its file type, and answer the questions about unsaved changes, replaced files and macros.
---
DiaCraft does not save on its own. A star in front of the drawing's name in the title bar means it has changes that are not saved yet. Save often.

## Save {#save}

[Save](cmd:file.save) writes the drawing to its own file, in the type the file already has. It is the first button of the Quick Access Toolbar, and **Save** in the File view runs it too. When the save is done, the star goes and the status bar says *Saved* and the file's name.

A drawing that has no file yet asks for a name and a type first, as Save As does. That is a new drawing, a drawing made from a template, a diagram or an SVG drawing you opened, and a copy opened from the list of recent drawings.

## Save As {#save-as}

[Save As](cmd:file.save_as) always asks for a name and a type, also for a drawing that has a file. It is in the File view too.

1. Choose Save As.
2. Choose the folder and type a name.
3. Choose the type in the list of types. The name's ending follows the type you choose.
4. Choose **Save**.

The list starts with the drawing's own type, the one it was opened as or last saved as. A new drawing's own type is `.diacraft`. Then come the other types DiaCraft can write for this drawing: DiaCraft's own, the OpenDocument types, the `.drawio` types and the VSDX types. A stencil is offered only the stencil types.

After Save As, the new file is the drawing's own file: Save writes to it from then on, and the file you had stays as it was. A name typed with no ending gets the drawing's own type. If DiaCraft adds the ending and a file of that name is already there, it asks before it replaces it: **Replace** or **Cancel**.

Which type to choose:

| Type | Use it to |
|---|---|
| `.diacraft` | Keep working in DiaCraft. It keeps everything. See [DiaCraft's own files](topic:diacraft-files). |
| `.vsdx` and the other VSDX types | Share with programs that read VSDX files. See [VSDX drawings, stencils and templates](topic:vsdx-files). |
| `.odg` or `.otg` | Share as an OpenDocument drawing or template. See [OpenDocument drawings](topic:opendocument-drawings). |
| `.drawio`, `.drawio.svg` or `.drawio.png` | Share as a diagram. See [Save a drawing as a .drawio diagram](topic:save-drawio-diagrams). |
| `.diacraft-template`, `.vstx`, `.vstm` or `.otg` | Make a template. See [Make and change a template](topic:make-a-template). |

A picture or a PDF is not a Save As type: use [Export a page as a picture or a PDF](topic:export-a-picture). [Save in another format](topic:save-across-formats) says what a type keeps of a drawing that came from another one.

## Unsaved changes {#unsaved}

Before [New](cmd:file.new), Open or closing the window would throw changes away, DiaCraft asks *Do you want to save changes to* and the drawing's name:

- **Save** saves first, and then goes on. If the save does not happen, for example when you cancel the Save dialog, nothing else happens either.
- **Don't Save** goes on and leaves the file as it was on the disk.
- **Cancel**, or [Esc](key:Escape), goes back to your drawing as it was.

A label you are typing counts as part of the drawing when DiaCraft asks.

## When the file changed on the disk {#changed}

DiaCraft notes the file as it opens or saves it. If something else has changed the file since, perhaps another program or another copy of DiaCraft, Save does not write over it at once. It says that the file has changed on the disk, and asks:

- **Overwrite** replaces the file with your drawing, and the other changes are lost.
- **Save As...** keeps both: give your drawing another name.
- **Cancel** writes nothing.

A file that is no longer there is simply written again.

## Macros {#macros}

A drawing from a `.vsdm`, `.vssm` or `.vstm` file can hold a macro project. DiaCraft keeps it and never runs it. When you save such a drawing as a type that cannot hold macros, DiaCraft asks *Leave the macros out?*:

- **Save without macros** writes the file without them. The drawing keeps them.
- **Save as .vsdm** (or `.vssm`, `.vstm`) writes the type that holds them instead.
- **Cancel** writes nothing.

## When a save does not work {#refused}

A file is written whole or not at all: DiaCraft writes a new file beside the old one and puts it in its place only when it is complete. When a save cannot be made, a message says why, and the file that was there stays as it was. Your drawing stays open with its changes, so you can save it under another name or type. [Troubleshooting](topic:troubleshooting#save) lists the common causes.

After some saves into another format, a card over the drawing says what the file keeps in DiaCraft's own way. Close it with its button. See [Save in another format](topic:save-across-formats#note).
