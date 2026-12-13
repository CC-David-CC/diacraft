---
id: troubleshooting
title: Troubleshooting
summary: What to do when a file does not open, a drawing looks different, a save is refused, a control is greyed, part of the window is gone or a key does nothing.
keywords: troubleshooting, problem, problems, error, not working, cannot open, does not open, damaged, newer version, save failed, changed on disk, unsaved, lost work, greyed, disabled, missing, gone, hidden, locked, keys, browser, notes
site: no
---
This topic lists the problems people meet most often, what DiaCraft says when they happen, and what to do. When yours is not here, see [Get help](topic:get-help).

## A file does not open {#open}

DiaCraft says in a message why it did not open a file, and the drawing you had open stays open. The message names the cause:

- **Not found:** the file was moved, renamed or deleted since you last saw it. Open it from its new place.
- **Not allowed to read it:** your account has no right to read the file. Copy it to a folder of yours, or ask its owner.
- **Not a drawing file DiaCraft can open:** the message lists the types DiaCraft opens. A picture is placed on a drawing instead: drop it on the page or use Insert, Pictures.
- **Made by a newer DiaCraft:** the file is not damaged. Install the newer version of DiaCraft to open it.
- **Damaged** or **too big to open safely:** DiaCraft could not read the file, or it holds more than DiaCraft will read. If another program made the file, save it again there and try once more.
- **An internal problem:** this is a fault in DiaCraft. Please report it, with the file if you may share it.

## A drawing looks different from the file {#looks}

DiaCraft tells you when it cannot show part of a drawing exactly as the file says. A small mark with a number appears in the status bar, such as *2 notes about how the drawing is shown*. Click it for the list: what is **Not shown**, what is **Drawn approximately**, and what it noticed **When the file was read**, such as pictures with no visible pixels, BMP pictures whose every pixel is see-through ([Add pictures](topic:pictures#insert)). A .drawio diagram opens as a new drawing, and a card over it says what was left out or drawn plainly ([Open a .drawio diagram](topic:open-drawio-diagrams)).

## A save is refused {#save}

- **Save is greyed:** no drawing is open, or a dialog that chooses a file is still open.
- **The file changed on the disk** since you opened or last saved it, perhaps in another program: DiaCraft asks before it writes. **Overwrite** replaces the file with your drawing, **Save As...** keeps both under two names, and **Cancel** writes nothing.
- **The type cannot hold something the drawing has,** such as macros: DiaCraft asks whether to leave it out or save in a type that holds it.
- **After a save across formats,** such as a .vsdx drawing saved as .odg, a card may say that part of the drawing is kept inside the file in DiaCraft's own way, where other programs may leave it out.

## Unsaved work {#unsaved}

DiaCraft does not save on its own. Save often with [Ctrl+S](key:Cmd+S). Before New, Open or closing the window throws changes away, DiaCraft asks: **Save**, **Don't Save** or **Cancel**. In the browser version, your drawing lives in the page until you save it: closing or reloading the tab loses changes that are not saved, so the browser asks first.

## A control is greyed {#greyed}

Rest the pointer on it: its tip says why, such as *no document open*, or that it is *not available yet* in DiaCraft. A greyed control does nothing until the reason goes.

## Part of the window is gone {#missing}

- **The ribbon shows only its tabs:** it is folded. Double-click a tab, or press [Ctrl+F1](key:Cmd+F1) ([Fold the ribbon away](topic:the-ribbon#fold)).
- **The Shapes window is a narrow strip:** it is minimised. Choose the arrow at its top, or [Shapes](ctl:ShapesWindow) in View, Task Panes.
- **A pane is gone:** open it again from View, Task Panes or from the place it belongs to ([The panes](topic:the-window#panes)).
- **A part of the status bar is gone:** right-click the bar and tick it again ([Customize the status bar](topic:customize-the-status-bar)).
- **The Developer tab is missing:** turn it on in File, Options, Customize Ribbon.

## A shape does not move or change {#locked}

A shape can be locked against moving, resizing, turning, deleting or formatting, and DiaCraft then leaves it as it is. See [Shapes locked against moving](topic:shapes-that-do-not-move), [Shapes locked against changes](topic:locked-shapes) and [Protect shapes from changes](topic:protect-shapes).

## A key does nothing {#keys}

- **While you type a label,** most keys type text. Press [Esc](key:Escape) to finish the text first.
- **In a browser tab,** the browser keeps some keys for itself, such as [Ctrl+N](key:Cmd+N) and [Ctrl+W](key:Cmd+W). Open DiaCraft in a window of its own (File, Home, under **In a window of its own**), or turn on [Full Screen](ctl:BrowserFullScreen) on the View tab and hold [Esc](key:Escape) to leave it.
- **KeyTips** do not show on a Mac until you turn them on, and in a browser Alt alone stays with the browser. See [The ribbon and its tabs](topic:the-ribbon#keytips).
