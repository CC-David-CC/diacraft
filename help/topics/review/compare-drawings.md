---
id: compare-drawings
title: Compare two drawings
summary: See what changed between the drawing on view and another drawing file: a list of changes, outlines on the page, and a CSV file of the list.
keywords: compare, compare drawings, compare files, diff, difference, changes, what changed, versions, older, newer, review, compare organization data, compare org chart, csv, results
site: no
---
Compare Drawings lists what is different between the drawing you are looking at and another drawing file: shapes added or removed, shapes moved or resized, a changed text, a changed Shape Data value, a glue that was cut, a page that was renamed. Neither drawing is changed, and nothing is saved.

## Compare two drawings {#compare}

1. Open one of the two drawings. It is the drawing on view.
2. On the Review tab, choose [Compare Drawings](ctl:CompareDrawings).
3. In **Drawing to compare it with**, type the path of the other file, or choose **Browse** and pick it. Any drawing DiaCraft opens will do, even one of another type.
4. Under **Compare type**, say which of the two is the newer one. The first choice, *This drawing is newer*, shows the changes made to the drawing on view. *This drawing is older* shows the changes made to the other one.
5. Choose **OK**.

The comparison runs in the background, so the window stays usable, and the Compare pane opens when it is done. A file that does not open is said in the dialog and nothing is compared.

## The Compare pane {#pane}

The top of the pane names both drawings, says which is the newer and counts the changes. Under it:

- A legend explains the outlines on the page.
- A row of filters holds Added, Removed, Moved or resized, Text, Format, Data, Connections and Other, each with its count. A filter that is off hides its lines, and its outlines.
- The list gives one line for each change, under the page it is on, such as *Rectangle 3 · Cost: was 5, now 7*. *Was* is the older drawing's value and *now* the newer one's.

Choose a line to go to its page and select its shape. For a shape that only the other drawing has, the page is shown and nothing is selected, because the shape is not in the drawing on view.

**Compare Again** compares again after you have edited the drawing. **Save Results** writes the list as a CSV file that opens in a spreadsheet. **Close** closes the pane. The Compare pane docks like the other panes, and can share a space with one.

## The outlines on the page {#outlines}

While the pane is open, the page shows an outline round each shape that changed. A solid outline in the colour of *Added* is a shape only the newer drawing has, and one in the colour of *Removed* is a shape only the older drawing has. An outline in the colour of *Changed* is a shape that is in both and differs. A dashed outline shows where a shape stood that is only in the other drawing.

The outlines are only on the screen. They are never printed, exported or saved, and they go when you close the pane.

## What counts as a change {#rules}

- Shapes are paired by their number on the page, then by the identifier a file gives each shape. A shape that matches neither is shown as removed in one drawing and added in the other. DiaCraft never guesses that two shapes are one.
- Pages are paired by number, then by name, then by place.
- Values are compared as values: one inch is the same as 25.4 millimetres, and a colour is the same colour in any spelling. A formula that gives the same value is not a change.
- A cell that follows from another cell is not listed on its own: when a shape is resized, its width is listed, not every point that moves with it.
- A group that moved is one change, and its members are not listed.
- The date a file was saved, the view and the selection are not part of the drawing.

A comparison is held to the same limits as saving a drawing, and the list holds at most 10,000 lines. When it stops at a limit, the pane says so and the counts are still exact for what was walked.

## Compare the positions of an organization chart {#org}

On the Org Chart tab, **Compare** in the Organization Data group opens the same dialog, titled *Compare Organization Data*. It compares only the positions: the ones added or removed, a changed name or title, another Shape Data value, another manager, and another kind of position. The connectors themselves are not listed; a changed manager is told on the position that reports to it.

## From a program or a script {#commands}

[Compare Drawings](cmd:drawing.compare) answers the same list as data, for a program: the changes with their words, their old and new values and the counts of each kind. It can write the list as a CSV file. In a terminal, `diacraft-cli compare --changes OLDER NEWER` prints it as one line of JSON. The window's own command is `window.compareDrawings`.
