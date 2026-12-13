---
id: the-ribbon
title: The ribbon and its tabs
summary: Open a tab, use the keys of the ribbon, fold it away to the tab row, and use the menu a right click opens on it.
keywords: ribbon, tab, tabs, collapse, fold, expand, quick access toolbar, customize, options, right click, menu, keytips, keyboard, alt, f10, access keys, language, display language, translation, german, french, spanish, italian, danish, swedish
site: no
---
The ribbon runs across the top of the window, under the title bar. Each tab opens a page of groups, and each group holds the controls for one kind of work.

## Open a tab
Click a tab to show its groups. The tab you open stays until you choose another. If the window is too narrow to show all the tabs, open **More tabs** to choose one of the hidden tabs. A double click on a tab other than File folds the ribbon away to the tab row. Click a tab or **Expand the Ribbon** to show the groups again.

## Show the tab names in another language {#language}
The names of the tabs, and the controls **More tabs**, **Expand the Ribbon**, **Comments** and **Share**, can show in Danish, French, German, Italian, Spanish or Swedish. English is the default. The window has no control for this yet: you change one setting in the settings file by hand.

1. Close DiaCraft.
2. Open `config.toml` in a text editor. It is in DiaCraft's settings folder: `~/.config/diacraft/` on Linux, `~/Library/Application Support/diacraft/` on a Mac and `%APPDATA%\diacraft\` on Windows.
3. Under `[interface]`, add the line `display_language` with the code of your language. If the file has no `[interface]` section, add the section too.
4. Save the file and start DiaCraft again.

```text
[interface]
display_language = "de"
```

The codes are `"da"` (Danish), `"fr"` (French), `"de"` (German), `"it"` (Italian), `"es"` (Spanish) and `"sv"` (Swedish). `"en"` is English, and `"auto"` follows the language of your system, with English when it is none of the six. Another language code shows English names. A value that is no language code, such as a word with a space in it, is set back to `"en"`, and the status bar says so once. The browser version reads the same line from the settings it keeps in the page's local storage, under the key `diacraft.config`.

Only these names change. The groups and controls on the tabs, the rest of the window, the text of your drawing and its language stay in English for now.

## Use the keyboard {#keytips}
KeyTips are small boxes of one or two characters on the tabs, on File, on the buttons of the Quick Access Toolbar, on Search, and on the account, Share and the arrow that folds the ribbon away. Show them, then type what a box shows. How you show them depends on where DiaCraft runs:

- **Windows and Linux:** tap Alt alone or press [F10](key:F10).
- **The browser version:** press Alt and the period key together, or Control and the period key on a Mac. The key to press is the one where a US keyboard has the period, whatever your keyboard types there. Alt alone and F10 stay with the browser: DiaCraft takes them only in browsers where that was measured to be safe, and none has been measured yet.
- **A Mac:** KeyTips are off until you turn them on. Choose File, Options, Advanced, Show KeyTips with, and pick Option or Shift+Option. Then tap that key. F10 does not show them on a Mac.

- A tab's key opens the tab and shows a box on each of its controls. `H` opens Home. While a container is selected, `JC` opens Container Format, and while the ShapeSheet window has the keyboard, `JS` opens ShapeSheet Design. A drawing with an org chart has `O` for Org Chart, and a page with swimlanes has `S` for Cross-Functional Flowchart.
- `L` opens the Developer tab and the boxes go: that tab has none, and what you type next goes to the drawing.
- `F` opens the File view and shows a box on each entry of its left column. A key does what a click on the entry does: `A` is Save As, `B` is About, `T` is Options. Esc leaves the File view. When the File view is already open, the key that shows KeyTips shows these boxes.
- `N`, `O` and `P` open the New, Open and Print pages, which then show boxes of their own: on New, `D` is a blank drawing; on Open, `O` is Browse and `Y3` to `Y9` open the first drawings listed; on Print, `P` prints, and `N`, `H` and `J` move to the plus button of Copies, Pages and to, where Space or Enter changes the number (at the highest value they move to the minus button). Esc goes back to the boxes of the left column.
- On the toolbar, `1` saves and `3` redoes. `Q` goes to [Search](cmd:window.search), the box in the title bar.
- A control's key does what a click on it does. A control with a menu opens the menu, with a box on each item that has a letter: type it to do what a click on the item does, or to open its sub-menu with boxes of its own. The arrow keys with Enter or Space reach and run every item too. The keys of Font and Font Size put the keyboard in the box.
- In a narrow window a group folded into one button has its own key on the button, such as `ZF` for Font. It opens the group, with a box on each of its controls.
- While the ribbon is folded away, a tab's key shows the tab over the page until you finish.
- A key of two characters is typed one character after the other. After the first, only the boxes that start with it stay.
- A greyed box is a control that cannot be used now. The keys of Undo (`2`), of the account (`ZP`, and `G` in the File view), of Share (`ZS`) and of the arrow that folds the ribbon away (`ZR`) are greyed: not available yet.
- [Esc](key:Escape) goes back one level, and on the first level hides the boxes. The key that shows them and a click hide them too.
- On Windows and Linux, Alt held with `H`, `F` or `Q` goes there at once.

[KeyTips](cmd:window.keyTips) shows or hides the first level for a program that drives the window, and on a Mac [Show KeyTips With](cmd:window.macKeyTips) makes the same choice as the row in Options.

Some controls have no letter: pictures and colour swatches in menus, and the controls of DiaCraft's own on the File view's pages.

## Fold the ribbon away {#fold}
The small control at the lower right of the ribbon body folds the ribbon to the tab row, and the control at the right end of the tab row unfolds it. [Collapse the Ribbon](cmd:window.ribbon) does the same from the ribbon's menu, and the command can also unfold it. [Ctrl+F1](key:Cmd+F1) folds and unfolds the ribbon too.

## The ribbon's menu {#the-ribbon-menu}
A right click on the tab row or on the ribbon body opens a menu with four rows:

- **Add to Quick Access Toolbar** is greyed: the toolbar cannot be changed yet.
- **Customize the Ribbon...** opens the Options dialog on Customize Ribbon.
- **Collapse the Ribbon** folds the ribbon to the tab row.
- **Hide Quick Access Toolbar** is greyed: the toolbar cannot be changed yet.

A right click on a tab opens the same menu.

## Customize the ribbon {#customize}
[Options](cmd:window.options) opens the Options dialog on Customize Ribbon when you choose **Customize the Ribbon...** in the ribbon's menu. The page lists the tabs and turns the Developer tab on or off for this window. The other sections of the dialog are listed and quiet.

## What the ribbon does not do yet
The Quick Access Toolbar holds Save, Undo and Redo. The tip of Undo names the step it would take back, such as Undo Drop On Page, and the tip of Redo the step it would put again. The toolbar cannot be changed: adding a command to it, hiding it and placing it below the ribbon are not built. The two menu rows that would do that are greyed. A control without a command is drawn quiet, and its tip says why.
