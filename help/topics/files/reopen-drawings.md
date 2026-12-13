---
id: reopen-drawings
title: Open a recent drawing
summary: Reopen a drawing you worked on lately from Home or the Open page, with the mouse or the keyboard, and recover a drawing after an unexpected close.
keywords: recent, open, reopen, drawings, list, history, home, favorites, browse, file, moved, missing, keyboard, privacy, recover, autorecover, crash, unsaved, recovery copy
site: no
---
DiaCraft remembers the drawings you open and save in its window, newest first, so that one click opens one again.

## Open a drawing from Home {#home}

1. Open the File view. It starts on Home.
2. Under **Open**, the **Recent** tab lists your last ten drawings, or fewer when Options says so.
3. Choose a drawing. If the drawing you have open has unsaved changes, DiaCraft asks about them first.

Each row shows the file's name, its folder and when you last opened or saved it: the time for today, Yesterday, or the date. The times are your computer's local time. **More drawings** shows the whole list on the Open page. The **Favorites** tab beside Recent lists the drawings you keep there, by name. Opening a drawing again brings its row to the top of both lists.

## The Open page {#open-page}

[Open](cmd:window.openView) ([Ctrl+O](key:Cmd+O)) opens the File view on its Open page. Its places are:

- **Recent**: the **Drawings** tab, with your favourites by name at the top and then the recent drawings, newest first, as many as Options says (fifty at first).
- **This PC**: open a drawing from a folder on this computer.
- **Browse**: the Open dialog, to choose any file.

[Ctrl+F12](key:Cmd+F12) shows the Open dialog at once, without the Open page.

## Use the keyboard {#keys}

[Ctrl+O](key:Cmd+O) puts the focus on the newest drawing. [Down](key:Down) and [Up](key:Up) move from row to row, [Home](key:Home) and [End](key:End) go to the first and the last, and [Enter](key:Enter) opens the drawing. [Escape](key:Escape) leaves the File view.

## A drawing that was moved or deleted {#moved}

The list does not follow a file. DiaCraft does not look at the files while it shows the list, so a row stays as it was even when its file is gone. When you open such a row, DiaCraft says that the file is no longer in its folder and offers **Remove from list**. The file itself is never touched. Open the drawing from its new place to put that place on the list.

Choosing the row of the drawing you have open only closes the File view.

Right-click a row for its menu: favourites, removing drawings from the list, clearing it, moving a file to the bin and opening a copy are in [Manage the list of recent drawings](topic:manage-the-recent-list).

## What goes on the list {#what}

A drawing goes to the top of the list when you open it in the window, from the Open dialog, the Open page or the command line, and when you save it or save it under another name. A new drawing that was never saved, a picture or PDF you export, a print and a stencil do not. A drawing that a program opens or saves through DiaCraft's control channel or its MCP server is never put on the list.

## Where the list is kept {#where}

The list is yours, and stays on this computer. DiaCraft sends it nowhere and writes no path from it into a drawing, an export or its log. It is kept in a file of its own, `recent.toml`, apart from your settings:

| System | Folder |
|---|---|
| Linux | `~/.local/state/diacraft`, or `$XDG_STATE_HOME/diacraft` |
| Windows | `diacraft` in `%LOCALAPPDATA%` |
| macOS | `~/Library/Application Support/diacraft` |

A portable copy of DiaCraft keeps it beside its settings, and so does a run with `DIACRAFT_CONFIG_DIR`. With `DIACRAFT_NO_PREFS` set, DiaCraft keeps no list at all. Delete `recent.toml` to clear the list.

DiaCraft writes to no list of the operating system. A system file dialog may remember the files it chose on its own.

> The browser version keeps no list of recent drawings, and Home says so. Open there is the browser's own file chooser.

## Edit the drawing's properties {#properties}

In the File view, choose **Info**. The page shows the drawing's title, subject, author, manager, company, category, keywords and comments, and you edit each one in place. Leaving a box applies what you typed as one undo step, and Escape in a box puts back what the drawing has.

**Custom Properties...** opens a dialog for the custom list, which accepts text, numbers, dates and yes/no values. An unsupported custom property is shown read-only. OK applies the edits in one undo step; Cancel leaves the drawing unchanged.

Saving a drawing keeps its properties. Automation can read them with [document.properties](cmd:document.properties), change them with [document.set_properties](cmd:document.set_properties) and open the dialog with [window.customProperties](cmd:window.customProperties).

## Recover work after an unexpected close {#recovery}

The desktop app writes local recovery copies of drawings with unsaved changes, ten minutes apart by default. In File > Options > Save, [Save AutoRecover information every n minutes](cmd:window.recoveryInterval) changes the number of minutes, from 1 to 120, and clearing its check box turns the copies off. A recovery copy never changes your drawing file.

After an unexpected close, a list shows each copy with its drawing's name, its file and when the copy was written. Choose **Open** to recover a copy as an unsaved drawing, **Discard** to remove a copy or **Later** to review the list afterward in File > [Recover Drawings](cmd:window.recover). Save As to give the recovered drawing its own file. Saving normally or intentionally closing a drawing retires its recovery copy. The browser does not write these copies.
