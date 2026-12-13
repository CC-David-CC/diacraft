---
id: options
title: Set DiaCraft's options
summary: The Options dialog: ScreenTips, recovery copies, the Developer tab, and the Advanced settings for selecting, connection points, recent drawings and the start.
keywords: options, settings, preferences, save, autorecover, recovery copies, customize ribbon, developer tab, developer mode, advanced, select shapes partially, minimum distance, connection points, screentips, tooltips, recent documents, new screen on launch, keytips, mac, screentip style, show other screentips, shortcut keys, collapse search box, general
description: The Options dialog of DiaCraft: choose what ScreenTips show, how often recovery copies are saved, show the Developer tab, and set selecting and the start.
---
The Options dialog holds the settings that are yours rather than a drawing's. Most are kept with your settings for the next time you start DiaCraft; the few that are not say so below.

## Open the dialog {#open}

Choose **File**, then **Options** at the foot of the File view's rail. The File view closes behind the dialog. You can also right-click the ribbon and choose [Customize the Ribbon...](ctl:RibbonCustomize), which opens the dialog on Customize Ribbon.

The list at the left names ten pages: General, Proofing, Save, Language, Accessibility, Advanced, Customize Ribbon, Quick Access Toolbar, Add-ins and Trust Center. General, Save, Customize Ribbon and Advanced work; the others are greyed and are not available yet. The browser version has no Save page, so there the list has one more greyed page.

## General {#general}

Under **User Interface options**:

- **ScreenTip style** chooses what the tips of the ribbon, the Quick Access Toolbar, menus and the File view show: **Show feature descriptions in ScreenTips** (the start: the name, the key, what the control does and **Learn more**), **Don't show feature descriptions in ScreenTips** (the name, the key and why a greyed control cannot be used) or **Don't show ScreenTips**. See [ScreenTips](topic:screentips).
- **Collapse the Search box by default**: on, the title bar shows a magnifier in place of the search box.

## Save {#save}

The desktop app writes **recovery copies** of a drawing that has unsaved changes, so that work is not lost when the program ends without saving. Under **Recovery copies**:

- **Save AutoRecover information every n minutes**: ticked at first, with ten minutes. Type a whole number from 1 to 120 in the box, or clear the check box to write no copies; the box is greyed while the check box is clear. A number outside 1 to 120 is refused in words, and the dialog stays open on this page. OK sends [AutoRecover Interval](cmd:window.recoveryInterval), and the choice is kept with your settings.

A copy is a file of its own in a folder of the program's, never your drawing's file, and a drawing you have not changed gets none. After an unexpected close the next start lists the copies, and File, [Recover Drawings](cmd:window.recover) lists them again: see [Reopen drawings](topic:reopen-drawings#recovery). The browser version writes no copies.

## Customize Ribbon {#customize-ribbon}

The **Main Tabs** list shows the ribbon's tabs in the order they stand. Tick **Developer** to show the Developer tab, where the ShapeSheet, Drawing Explorer, Protection and the shape operations are.

The Developer box is for this window only: it is not saved, so the next window starts with the tab off. The other tabs are ticked and greyed, because they always show.

## Advanced {#advanced}

Under **Editing options**:

- **Select shapes partially within area**: on, Area Select and Lasso Select also select the shapes they touch, not only the shapes wholly inside the area. This box is for this window only and is not saved.
- **Minimum distance between doubled connection points**: when you double a shape's connection points, no new point comes closer than this to another, and an edge with no room is left as it is. Type a length with its unit, or a number in millimetres. It is 3 mm at first, and it takes 0.254 mm to 50.8 mm.

Under **Display**:

- **Show Shapes window ScreenTips**: on, a shape in the Shapes window shows its name when the pointer rests on it. It is on at first.
- **Show other ScreenTips**: on (the start), the tips that neither the style nor the Shapes window's box governs show: those of the status bar, the panes, the page tabs, the dialogs and the prompt of a shape data field.
- **Show shortcut keys in ScreenTips**: on (the start), a tip's title says the key of its command.
- **Show this number of Recent Documents**: how many recent drawings the File view shows, from 0 to 50; Home shows ten at most. Type a number, or use **Less** and **More**. With 0 the File view shows none, but the list keeps them, so a larger number brings them back. See [Manage the list of recent drawings](topic:manage-the-recent-list).
- **Show New screen on launch**: on, DiaCraft starts on the File view's Home page, and **Back** shows the new drawing; off, it starts on the drawing. It takes effect the next time you start DiaCraft.
- **Show KeyTips with**, in the desktop app on a Mac only: what shows the letters over the ribbon, **Off**, **Option** or **Shift+Option**. See [The ribbon and its tabs](topic:the-ribbon#keytips).

Under **General**:

- **Run in developer mode**: off at first, and kept with your settings. It is not the Developer tab: the box that shows that tab is in Customize Ribbon. With it on, the Define Shape Data dialog shows the Name and Sort key boxes and Move Up and Move Down: see [Define a shape's data fields](topic:define-shape-data#developer-mode).

The rest of the Advanced page is not built yet. Two settings that belong on it have no box yet, and only a program can change them: [Enable AutoConnect](cmd:window.enableAutoConnect), which is on at first, and [Freeform Smoothing](cmd:window.freeformSmoothing), how much the Freeform tool smooths a stroke.

## OK and Cancel {#ok}

Nothing changes until you choose **OK**, which applies each setting you changed and leaves the others. **Cancel** or [Esc](key:Escape) closes the dialog and changes nothing. A distance outside the range is refused in words, and the dialog stays open so you can correct it.

The settings are kept in the same way in the desktop app and in the browser version. None of them is part of a drawing, so changing them never marks a drawing as changed.
