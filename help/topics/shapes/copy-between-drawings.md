---
id: copy-between-drawings
title: Copy shapes between drawings and windows
summary: Paste shapes in another drawing or DiaCraft window with their masters, styles and layers, copy and paste in the browser, and where copies cannot go.
keywords: copy, paste, another drawing, another window, system clipboard, masters, styles, layers, glue, browser, web app, tab, limits
site: no
---
Shapes you copy in one drawing paste in another drawing, or in another DiaCraft window, as shapes you can edit, with what they need to look the same.

## Another drawing or window {#between}

In the desktop app, Copy and Cut put the shapes on the system clipboard. Paste in another drawing or another DiaCraft window makes the same shapes, which you can edit, where they were on their first page:

- Glue between the copied shapes stays. An end glued to a shape you did not copy becomes a plain point.
- The masters, styles, colours, fonts and pictures the shapes use come with them. A master the drawing has already is used as it is.
- A shape joins the layer of the same name, which is made when the page has none. A locked layer takes no new shape.
- A formula that read a shape you did not copy holds its last value.

Themes are not copied: a themed colour follows the theme of the page you paste on.

In the desktop app, Cut takes the shapes off the page only once the system clipboard has them. If it does not take them, takes only their text, or has not answered within three seconds, the shapes stay on the page and DiaCraft says why.

## In the browser {#web}

In the web app, Copy and Cut put the shapes and their picture on the browser's clipboard, and Paste takes the first of DiaCraft shapes, a picture and text, in the order [Paste from other programs](topic:paste-from-other-programs) gives. A copy of shapes carries no plain text: the labels travel in the HTML and in DiaCraft's own format, and a text box's Copy carries its text, with the formatting of a shape's selected words as HTML.

- [Paste](key:Cmd+V) from the keyboard pastes what the clipboard holds without the browser asking. Shapes copied in another tab or in the desktop app are read from the browser's clipboard, and the browser may ask you first.
- [Paste](ctl:PasteMenu) on the ribbon or a menu always reads the browser's clipboard, and the browser may ask you first. If it refuses, DiaCraft says so, and the keyboard's Paste still works.
- Some browsers carry DiaCraft shapes only within the tab that copied them: another tab then gets their picture.
- A page opened over plain HTTP, and a browser without the newer clipboard, get the picture and the labels as HTML only; there the shapes paste in the tab they came from.

## Where shapes stay {#limits}

- A desktop whose system clipboard DiaCraft cannot reach pastes shapes only into the drawing they came from.
- A selection with an embedded object, and one too large for the system clipboard (64 MiB), stay in the window that copied them. DiaCraft says so, and another window is told when it tries to paste them.
- A copy or paste asked for over the control channel stays with the window's own copy and does not put shapes on the system clipboard. The copy asks for the labels' text on the system clipboard; on a Wayland desktop without data-control, and with no recent key or click, that request cannot set the system selection, so another program's text stays there. The shapes still paste inside DiaCraft.

For copies within one drawing, see [Copy and paste shapes](topic:copy-and-paste).
