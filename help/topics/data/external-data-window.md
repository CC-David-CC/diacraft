---
id: external-data-window
title: The External Data window
summary: The External Data window shows the rows of the data sets a drawing holds, one tab each, which rows are linked to shapes, and how the columns are set.
keywords: external data, external data window, data set, data sets, rows, tabs, dock, import, link icon, linked row, show linked row, select rows, arrange by, sort rows, column settings, rename column, hide column, column width, data type, types and units, measurement units, currency, row menu, right click, link to selected shapes, unlink, linked shapes, data source, source properties, drag a row, quick link data to shapes, create shapes from rows
site: no
---
The External Data window shows the tables a drawing keeps, called data sets, one tab for each. To bring a table in from a file, choose **Quick Import** on the Data tab, or **Custom Import**, which opens the Data Selector: see [Import data from a file](topic:import-data). A script or an agent can [import a file into a data set](topic:data-sets#import) too.

## Open and close the window {#open}

On the Data tab, tick [External Data Window](ctl:ExternalDataWindow). The box is ticked while the window is open, and clearing it closes the window. You can also choose the **Close** button, the X at the top of the strip at the left of the window, or **Close** from the menu of the window. Either way the box on the Data tab is cleared.

DiaCraft opens the window by itself when a data set is added to the drawing, with the new tab in front. Opening a drawing does not open it.

## What it shows {#shows}

- A tab for each data set along the bottom edge, named by the data set. Choose a tab to see its rows.
- A line for each row, under the names of the columns that are set to show. Each value is written by the type of its column, such as a date, an amount of money or TRUE and FALSE.
- A link icon at the left of each row that is linked to a shape. Point at it to see how many shapes the row is linked to.
- Only a button, **Quick Link Data to Shapes...**, when the drawing has no data set. It opens Quick Import, so you can bring a table in: see [Import data from a file](topic:import-data). The window shows no grid and no tab until a data set exists.

You cannot type in the window: it is for reading. A value too long for its column is cut short, and pointing at it shows it whole. Scroll to see the rows and columns that do not fit.

Which tab is in front, and the order of the tabs, belong to the drawing. Choosing a tab marks the drawing as changed, but it is not a step of Undo. Save the drawing to keep them: a `.diacraft`, `.vsdx` or `.odg` file holds the data sets, the order of their tabs and the tab in front.

## Select rows {#select}

- Click a row to select it alone.
- Hold Ctrl and click to add a row, or to take it out. On a Mac, hold Command.
- Hold Shift and click to select all the rows from the one you clicked first.
- Click a row with the right mouse button to keep the rows you selected, or to select that row if it was not one of them.

Each tab keeps its own selected rows. While you work in the window, typing and the [Delete](key:Delete) key leave your drawing alone. Click the drawing or press [Esc](key:Escape) to go back to it.

## Drag rows onto shapes and onto the page {#drag}

Press a row and drag it out of the window to link it to a shape, or to make shapes from rows. While you hold the button, the pointer says what letting go will do, and a note beside it says it in words.

- **Onto a shape**: the shape is outlined while the pointer is over it. Let go and the row is linked to the shape, which takes the row's values as Shape Data. It is one step of Undo, called Link Row to Shape. Dropped on one shape, several rows link the first of them, the one at the top.
- **Onto empty space of the page**: let go and DiaCraft makes one shape for each row, each linked to its row. The first is centred where you let go, and each of the others is a little down and to the right of the one before. They are of the master selected in the Shapes window, or rectangles when none is, and they are selected when they are made. They show a data graphic named after the data set: a flag for the value of its first text column and a progress bar of its last number column, unless another shape of the page is linked to the same row, whose data graphic they take. It is one step of Undo, called Drop On Page for one row and Drop Many Linked Shapes for more.
- **Anywhere else**, over this window, the ribbon or outside the drawing: nothing happens.

A drag that starts on a row that is not selected takes that row alone. A drag that starts on a selected row takes all the selected rows. Press [Esc](key:Escape) while you drag to cancel it: when you let go, nothing happens. Dragging never changes the data set.

If the shape is already linked to another row of the same data set, the rule of the data set decides:

- **Never replace**: the shape keeps its link, and the status bar says so. Nothing changes.
- **Always replace**: the dropped row takes the place of the old one.
- **Prompt on existing link**, which is what a new data set has: a question names the data set and asks whether to replace the link. **Yes** links the row and **No** changes nothing.

Choose the rule in [Source Properties](#source-properties). A script or an agent sets it with [Data Set Settings](cmd:data.set). See also [When a shape has a link already](topic:link-data#replace).

## Find the row of a shape {#linked-row}

Click a linked shape with the right mouse button and choose **Data**, [Show Linked Row](cmd:window.showLinkedRow). The window opens if it is closed, brings the tab of the row's data set to the front, selects the row and scrolls to it. For a shape linked to rows in several data sets, Show Linked Row opens a list of those data sets: choose one to go to its row. The choice is greyed for a shape that is linked to no row.

## The menu of a row {#menus}

Right-click a row to open its menu. A right click on a row that is not selected selects it first, and a right click on a selected row keeps the selection. A right click on the empty space under the rows, or on the name of a column, opens the same menu with no row selected, and the entries that need a row are greyed. The entries are in groups with a line between each two. Press [Esc](key:Escape) to close it.

- **Select All** selects every row of the tab. A script or an agent uses [Select External Data Rows](cmd:window.externalDataSelect).
- **Data Graphic Fields** shows the Data Graphic Fields pane and is ticked while the pane shows. Choose it again to close the pane.
- **Link to Selected Shapes** links the row in focus to every shape selected in the drawing, as one step of Undo. It is greyed while no shape is selected. If a shape already holds another row of the data set, you are asked whether to replace the link, unless the data set's rule says otherwise: see [Source Properties](#source-properties).
- **Unlink** takes the links away from every selected row. The rows and the shapes stay, and so does the shape data. It is one step of Undo, and greyed when no selected row is linked.
- **Linked Shapes** lists the shapes the row in focus is linked to, by the shape's name and its page. Choose one to go to its page and select it. After the first 64, **More...** selects all the row's shapes on the page you are looking at. A script or an agent uses [Linked Shapes](cmd:window.showLinkedShapes).
- **Link Data...** opens the wizard that links many rows to shapes: see [Link shapes to rows of data](topic:link-data). It is greyed while the page has no shape.
- **Refresh Data...** opens the [Refresh Data box](topic:refresh-data#dialog) with the data set of the tab selected, and **Configure Refresh...** opens [Configure Refresh](topic:refresh-data#configure) for it. Both are greyed while the drawing holds no data set. To refresh every data set, use [Refresh All](ctl:RefreshMenu) on the Data tab.
- **Column Settings...** and **Arrange by** are described below.
- **Data Source** works on the data set in front: **Add...** starts Custom Import, **Rename** lets you type a new name in the tab, **Remove** takes the data set away, and **Properties...** opens Source Properties.
- **Help** opens this topic.

## Rename and remove a data set {#data-source}

**Rename** lets you type over the name in the tab. [Enter](key:Enter), or a click elsewhere, keeps the new name and [Esc](key:Escape) puts the old one back. The name cannot be empty, and no other data set can have it, whatever the capitals. DiaCraft says so over the tab, and the old name stands. A script or an agent starts this with [Rename Data Source](cmd:window.renameDataSet).

**Remove** takes the data set out of the drawing, with its rows, columns and links, and asks nothing: Undo brings it all back. The shapes it was linked to stay, with their shape data. The tab to the right comes to the front, or the tab to the left when you removed the last one. The name of a removed data set can be used again.

## Source Properties {#source-properties}

**Data Source**, **Properties...** opens a dialog about the data set in front:

- **Type** is **Workbook (.xlsx)** or **Delimited text (.csv)**.
- **Location** is where the file is. A long path loses its middle, and pointing at it shows it whole.
- **Refreshed** is when the data was last read, in your time zone, or **Never**.
- **Total Rows** and **Linked Rows** count the rows, and the rows linked to at least one shape.
- **Source display name** is the name of the data set, the label of its tab. It follows the rules of Rename.
- Three choices say what linking a row does to a shape that already holds another row of this data set: **Prompt on existing link** asks first and is the choice until you change it, **Always replace existing links** replaces without asking, and **Never replace existing links** keeps the old link.

Nothing changes until you choose **OK**, which is one step of Undo, called Data Properties, or Rename Data Set when only the name changed. **Cancel** drops what you did. A script or an agent opens the dialog with [Source Properties](cmd:window.sourceProperties).

## Arrange the rows {#arrange}

The rows can be arranged by a column, one way or the other, or put back in their first order. Click the name of a column to arrange the rows by it, from the lowest value up. Click it again to turn the order round, and once more to turn it back. Or right-click a row and choose **Arrange by**, then **Original Order** or a column, which is ticked while the rows are arranged by it, whichever way you arranged them. Choose the column again to turn the order round. Dragging the right edge of a name changes the width of the column and does not arrange the rows. A script or an agent does this with [Arrange External Data](cmd:window.externalDataArrange). Numbers and dates go by their value, text goes by the alphabet with no regard to capitals, and empty cells come last.

## Change the columns {#column-settings}

**Column Settings** changes how the data set in front shows its columns. Right-click a row, the empty space under the rows or the name of a column and choose **Column Settings...**. A script or an agent opens it with [Column Settings](cmd:window.columnSettings).

- Tick a column to show it, or clear its box to hide it. Hiding a column also removes the field it added to linked shapes. A field a shape already had stays.
- **Move Up** and **Move Down** change the order of the columns.
- **Rename** lets you type over the name of the column you selected. [Enter](key:Enter) keeps the new name and [Esc](key:Escape) puts the old one back. A name cannot be empty, and two columns cannot have the same name. The fields of linked shapes take the new name.
- **Reset Name** gives back the name the column has in its source.
- **Data Type...** opens Types and Units for that column.
- **Width in pixels** sets how wide the column is, from 16 to 2,000.

Nothing changes until you press **OK**, which is one step of Undo. **Cancel** drops your changes.

You can also drag the right edge of a column's heading to make the column wider or narrower.

## Types and Units {#types-and-units}

**Types and Units** says what a column's values are, so linked shapes hold them the right way. Choose **Type** first: the list starts with the type the column has now, marked "(default)", and goes on by name. The boxes that fit the type become available.

| Type | What you can also choose |
|---|---|
| Boolean (true or false) | nothing more |
| Currency | **Currency** |
| Date | **Calendar** and **Language** |
| Duration | **Duration units**: days, weeks, hours, minutes or seconds |
| Number | **Measurement units**: none for a plain number, or a unit of length or angle |
| String | **Language**, and **Hyperlink** to mark the values as links |

Deg-Min-Sec, Min-Sec and the angle in seconds are listed but not available yet. DiaCraft keeps the Hyperlink mark but does not make a link of the value yet.

**OK** takes your choice back to Column Settings, which applies it when you press **OK** there.

## Where it sits {#dock}

At first the window sits below the drawing, across its width, with its name running up its left side. Drag its top edge to make it taller or shorter: it opens eight lines high, and can be from three lines to half the height of the middle of the window.

At the top of its name are the **Close** button, an X, and under it the menu, three dots. The menu has:

- **Dock at Bottom**: below the drawing.
- **Dock at Right**: as a pane at the right of the drawing area, with the other panes. It can take a space of its own or share one with another pane: see [Open and arrange the task panes](topic:task-panes).
- **Close**: closes the window.

The choice that is ticked is where it is now. The next window you open puts it where you left it. How tall or wide it is, and whether it is open, are the window's own and are not saved with the drawing.

## Not available yet {#not-yet}

Two things are not available yet. **Stop** in the [Refresh Data box](topic:refresh-data#dialog) is greyed, because a refresh is done when its press returns. The types Deg-Min-Sec, Min-Sec and the angle in seconds in [Types and Units](#types-and-units) are listed and do not work yet.
