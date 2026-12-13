---
id: use-help
title: Use help
summary: Open the Help pane, find a topic from the help home or by search, follow its links, and move back and forth with the buttons and the keys.
keywords: help, help pane, use, open, navigate, search, find, links, back, forward, home, keys, keyboard, f1, copy, print, offline, browser, loading
site: no
---
Help is a set of short topics, each about one task. A topic says what DiaCraft does and, where you would look for something it does not do, that it is not available yet.

## Open help {#open}

Choose [Help](ctl:Help) on the Help tab. The Help pane opens at the right of the drawing area, at the help home, and your drawing stays as it was, so you can follow the steps as you read. [F1](key:F1) opens it at the topic about what you are doing: see [Help on what you are doing](topic:use-help#context).

The top of the help home shows the version of DiaCraft you run, with links to DiaCraft on GitHub and to report a problem or suggest a feature. The report link does what [Feedback](ctl:OfficeFeedbackHelpTab) does.

The Help tab also has [Contact Support](ctl:ContactUs), [Show Training](ctl:ShowTraining), [What's New](ctl:WhatsNewRecentUpdates) and [About DiaCraft](ctl:AboutDiaCraft).

The Help pane is a pane like the others: it opens in a space of its own at the bottom of the stack, its menu lets it share a space with another pane, and its close button closes it. See [The DiaCraft window](topic:the-window#panes).

## Help on what you are doing {#context}

[F1](key:F1) opens the topic about where you are:

- In a dialog, the topic of the dialog, and of the page or tab you are looking at.
- With the keyboard or the pointer on a control of the ribbon, that control's topic.
- Over a pane, the Shapes window, the ShapeSheet, the page tabs, the status bar or a page of the File view, the topic about it.
- Anywhere else, the help home.

A text you are typing on a shape stays open.

Every dialog has a Help button too, a round **?** at its bottom left. The dialog stays open with what you chose in it, and the Help pane works beside it: you can scroll it and follow its links. A click in the pane gives it the keyboard, and a click in the dialog gives it back. [Esc](key:Escape) in the pane gives it back too, and does not close the dialog.

## The parts of the pane {#parts}

Under the pane's title is a bar with:

- **Back** and **Forward**, which walk through the places you have been.
- **Home**, which returns to the help home.
- **Search help**, a box for the words you look for.
- **Open on diacraft.dev**, a button shown when the topic is also a page of DiaCraft's website. It opens that page in your browser.

The topic is under the bar. Its title is at the top, and the pane scrolls when the topic is long. You can select text in a topic and copy it. A block of commands has a **Copy** button that puts its text on the clipboard. Where the website's page has a picture, the pane shows the words that say what the picture shows.

## Find a topic {#find}

The help home lists the topics in sections, by what you are doing. Choose a topic to read it.

To look for something, type a few words in **Search help**. The topic gives way to a list of up to 50 topics, the best match first, each with its title and summary. A word you type matches the start of a word in a topic, so *conn* finds *connector*. A match in a title comes first, then one in a heading, the keywords, the summary and the text. [Enter](key:Enter) opens the first topic of the list, and Back returns to the list. When no topic matches, the pane says so, with a link to the help home.

Two topics are made by DiaCraft as you open them: [Keyboard shortcuts](topic:keyboard-shortcuts), the keys of your system, and [All commands](topic:all-commands), the commands of the ribbon by tab and group, with their keys and, where help has one, what each does.

## Follow a link {#links}

A link in a topic is one of four kinds:

- A link to a topic, or to a place in a topic, goes there.
- A link to a control or a command shows its name and its key as they are in your window now, so the topic stays right when a key changes. Click a link to a control to see where the control is: its tab opens and the control is outlined for two seconds. When that tab is not showing, the status bar says where the control is instead. The link never runs the command.
- A key is written the way your system writes it. The main modifier is Command on a Mac and Ctrl on Windows and Linux.
- A link to DiaCraft's website, the web app or the public repository opens your browser. Help links to no other site.

## Move back and forth {#history}

Help remembers the last 64 places you went to. **Back** and **Forward** walk through them. When you go back and then follow a link, the places you had gone forward to are forgotten. [Alt+Left](key:Alt+Left) goes to the help home.

## Use the keyboard {#keys}

- [Tab](key:Tab) and [Shift+Tab](key:Shift+Tab) move between the pane's buttons and links, and [Enter](key:Enter) follows the link that has the focus.
- [Up](key:Up) and [Down](key:Down) scroll a line, [Page Up](key:PageUp) and [Page Down](key:PageDown) a page.
- [Ctrl+P](key:Cmd+P) prints your drawing, not the topic, also while the pane has the keyboard.

## Help with no network {#offline}

In the desktop app every topic is part of the program, so help works with no network connection. Only a link to the website needs one.

The browser version fetches help from DiaCraft's site the first time you open it. Until help has come, the pane says **Loading help...**. If it cannot be had, the pane says why and offers **Try again**, and the rest of the window works on.
