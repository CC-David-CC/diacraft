---
id: find-and-replace
title: Find and replace text
summary: The Find and Replace dialogs: look for words in shape text, data, names and user-defined cells, on a selection, a page or all pages, and replace them.
keywords: find, replace, search, find next, replace all, match case, whole words, shape text, shape data, shape name, user-defined cell, special, wildcard, tab character, line break, ctrl+f
description: Find words in DiaCraft's shape text, shape data, shape names and cells on a selection, a page or every page, and replace them one at a time or all at once.
---
The Find dialog looks for words in your drawing and shows each place it finds them. The Replace dialog also changes what it finds. Both float over the drawing area: you can move them, and you can click, scroll and edit the drawing while they are open.

## Open the dialogs {#open}

On the Home tab, in the Editing group, choose **Find**, then [Find...](ctl:FindDialog) or [Replace...](ctl:ReplaceDialog). Choosing the other one while a dialog is open changes it and keeps what you typed.

To close a dialog, choose **Close**, its close button, or press [Esc](key:Escape) in its text box.

## Find {#find}

1. Type the words in **Find what:**. The arrow beside the box lists what you looked for before.
2. Under **Search in**, choose where to look: **Selection**, **Current page** or **All pages**. Current page is chosen at first.
3. Tick what to look in: **Shape text**, **Shape data**, **Shape name** or **User-defined cell**. Shape text alone is ticked at first.
4. Choose **Find Next**.

DiaCraft shows the page of the match, selects its shape and moves the view to it when it is out of sight. The line **Found in:** says where the match is. Choose **Find Next** again for the next one: at the end, the search goes round to the start. When nothing matches, the line says so.

## Options {#options}

- **Match case** finds only text with the same capitals as you typed.
- **Find whole words only** skips a match inside a longer word.
- **Special** puts a code for a character you cannot type in the box into **Find what:**: **Tab character**, **Manual line break**, **Optional hyphen**, or **Any character**, which matches any one character.

## Replace {#replace}

The Replace dialog has **Find what:** and **Replace with:**, each with the earlier entries, the scope under **Search**, and the same options. It replaces shape text only.

- **Replace** changes the match the dialog is at, then finds the next one. With no match found yet, it finds one first.
- **Replace All** changes every match in the scope at once, as one step that [Undo](cmd:edit.undo) takes back. The line then says how many matches it replaced, in how many shapes.
- **Find Next** moves to the next match and changes nothing.

## What stops a search {#refused}

The dialog says in words why it cannot search: nothing is typed in **Find what:**, no box of **Search in** is ticked, or **Selection** is chosen with nothing selected. Replace leaves a match in a shape on a locked layer as it is, and when every match left is on a locked layer it says so and changes nothing.
