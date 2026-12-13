---
id: the-data-tab
title: The Data tab
summary: What the Data tab does: importing, linking and refreshing data from a file, data graphics, their fields and a legend, Auto Space and the Shape Data window.
keywords: data tab, data, data graphics, data graphic fields, position, configure, auto space, spacing, shape data window, import, quick import, custom import, external data, link data, refresh, legend, create from data, not available
description: The Data tab imports data from a file, shows shapes' data as graphics, spaces shapes evenly with Auto Space and opens the Shape Data window.
---
The Data tab is about the data shapes hold: bringing it in from a file, showing it on the page and keeping the shapes that show it in order. Its groups, from the left:

## Create from Data and External Data {#import}

[Quick Import](ctl:QuickDataLinkDataToShapes) brings a workbook or a text file into the drawing in one step, and [Custom Import](ctl:DataLinkDataToShapes) lets you choose the sheet, the columns and the rows. See [Import data from a file](topic:import-data). [Refresh All](ctl:RefreshMenu) reads the files of the data sets again and updates the linked shapes: see [Refresh data from its file](topic:refresh-data). **Create** is not available yet: DiaCraft does not build a drawing from data or read a database. A script or an agent can [refresh a data set](topic:data-sets#refresh) from its file too. You can also type the data into shapes yourself: see [Keep data in a shape](topic:shape-data). To build an organization chart from a list of people, use the **Organization Chart Wizard** in File, New, which reads a file of employees: see [Start a drawing from a template](topic:start-from-template#template-setup).

## Data Graphics {#data-graphics}

[Data Graphics](ctl:DataGraphicCalloutsGallery) puts a graphic under the shapes selected: one of 16 styles, five of which show a field of the shape and change as the field changes. **No Data Graphic** takes it off. It is greyed while the page has no shapes. See [Show a shape's data as a graphic](topic:data-graphics).

[Position](ctl:DataGraphicPosition) moves the item of the field you chose in [Data Graphic Fields](ctl:DataOptionsPane) on the shapes selected, and [Configure](ctl:DataGraphicsConfigure) opens its settings in the **Edit Item** dialog. Both are greyed while no shape is selected. See [Change a field's item](topic:data-graphics#configure).

## Auto Space {#auto-space}

[Auto Space](ctl:SmartSpace) evens out the gaps between shapes, so that a diagram reads cleanly.

- With nothing selected, it spaces the shapes that connectors join, and loose shapes stay where they are. A gap up to four times the spacing closes to the spacing, and a wider gap is kept.
- With shapes selected that no connector joins, every gap between them closes to the spacing.
- With a joined shape selected, it works on that shape's whole chain: the gaps next to the shapes you selected close, and the rest of the chain moves along with them.
- The shapes keep their rows and columns: the first column and the top row stay where they are.
- A data graphic counts as part of its shape, so graphics do not run into the next shape.

Connectors follow the shapes and are routed again. Auto Space is greyed while the drawing has no shapes. It is one step, and it is no step when nothing moves. The spacing is the page's: set it with [Spacing Options...](ctl:SpacingOptionsDialog) in Home, Arrange, Position.

## Display Data {#display-data}

[Insert Legend](ctl:LegendInsertGallery) puts a legend on the page for the data graphics of your own that its shapes show. Choose **Horizontal** to lay its fields side by side, or **Vertical** to lay them one under the next. It is one undo step.

- The legend is titled **Legend**. It has a box for each field that a data graphic shows, with the field's name on top. The fields of colour items come first.
- A fill colour item gives a square of each colour, with its value or its range. An icon item gives an icon for each rule in use, with the rule in words, such as "greater than 50". A text item gives one line with its style. A data bar gives a sample that reads 75.
- The legend stands to the right of everything on the page. It shows the data graphics as they are when you insert it and does not change with them: insert a new legend to show a change. A second legend leaves the first as it is.
- Its parts are ordinary shapes. Select, move, edit or delete any of them.

A page with no data graphic of your own has nothing for a legend to show, and Insert Legend says so. The 16 styles are not in a legend. See [Show a shape's data as a graphic](topic:data-graphics).

## Show/Hide {#show-hide}

[Shape Data Window](ctl:ShapeDataWindow) opens and closes the Shape Data window, where you see and type the data of the shape selected. The box is ticked while the window is open. See [Keep data in a shape](topic:shape-data#window).

[External Data Window](ctl:ExternalDataWindow) opens and closes the window that lists the rows of the data sets a drawing holds. The box is ticked while the window is open. See [The External Data window](topic:external-data-window).

[Data Graphic Fields](ctl:DataOptionsPane) opens and closes the Data Graphic Fields pane, where you choose which columns of your data and which fields of your shapes show as data graphics. See [Choose which fields show](topic:data-graphics#fields).

## Advanced Data Linking {#linking}

[Link Data](ctl:DataAutomaticallyLink) links the rows of a data set to shapes by what the shapes say: see [Link shapes to rows of data](topic:link-data). It is greyed until the drawing holds a data set: to make one, see [Import data from a file](topic:import-data). [Advanced Data Graphics](ctl:DataGraphicsGallery) opens the data graphics gallery above three rows. **Create New Data Graphic...** and **Edit Data Graphic...** open the dialog that makes or changes a data graphic of your own: see [Edit or make a data graphic of your own](topic:edit-data-graphic). **Apply after Linking Data to Shapes** is a check mark: while it is on, a shape you link to a row of data gets a data graphic.
