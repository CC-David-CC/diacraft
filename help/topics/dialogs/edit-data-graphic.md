---
id: edit-data-graphic
title: Edit or make a data graphic of your own
summary: Change the items of a data graphic, where they stand and whether they hide the shape's text, or make a new data graphic, in one dialog.
keywords: edit data graphic, new data graphic, create new data graphic, data graphic items, new item, edit item, delete item, move item, default position, show border, hide shape text, apply changes to, only selected shapes, apply after linking, advanced data graphics
site: no
---
A data graphic of your own is a list of items, each showing one field of a shape's data. The **Edit Data Graphic** dialog changes the list, and the **New Data Graphic** dialog makes a new one. Both are one dialog.

## Open it {#open}

1. Choose Data, then [Advanced Data Graphics](ctl:DataGraphicsGallery) in Advanced Data Linking.
2. Choose **Create New Data Graphic...** for a new one, or select a shape that has a data graphic and choose **Edit Data Graphic...**. Edit is greyed until a selected shape has one.

You can also right-click a shape that has a data graphic and choose Data, then **Edit Data Graphic...**. The commands are [Create New Data Graphic](cmd:window.newDataGraphic) and [Edit Data Graphic](cmd:window.editDataGraphic).

## The items {#items}

The table lists the items in the order the data graphic holds them, with the field each shows, how it is displayed (Text, Data Bar, Icon Set or Color by Value) and where it stands. **Default** means the item stands where the default position says.

- **New Item...** opens [Edit Item](topic:edit-data-graphic-item) for a new item. Its **OK** puts the item in the list, and nothing changes in the drawing until you choose OK or Apply here.
- **Edit Item...**, or a double click on a row, opens Edit Item for the row. The field of an item that exists is changed in the **Data Field** list of its row.
- **Delete** takes the row out.
- **Move Up** and **Move Down**, the arrows, move the row. An item that colours the shape by its value stands first once the data graphic is written. It draws nothing of its own, so the arrows do not move it, and no item moves past it.

## Where the items stand {#position}

**Default position** has a **Horizontal** list, from Far Left to Far Right, and a **Vertical** list, from Above Shape to Below Shape. Items that use the default position follow it. Under **Display options**, **Show border around items at default position** draws a border round them, and **Hide shape text when data graphic is applied** hides the text of the shapes.

## Which shapes change {#scope}

**Apply changes to** is in Edit Data Graphic only.

- **All shapes with this data graphic** changes the data graphic itself, and every shape that has it is drawn again.
- **Only selected shapes** gives the shapes selected when the dialog opened a copy of the data graphic with your changes, under a new name, and leaves the others as they were. It is greyed when no shape was selected.

## Finish {#finish}

- **OK** makes the change and closes the dialog.
- **Apply** makes the change and keeps the dialog open, as the Edit Data Graphic of what it made. It is greyed until something has changed.
- **Cancel** and [Esc](key:Escape) change nothing.

A change is one undo step. In **New Data Graphic**, OK and Apply wait until there is an item. With shapes selected they ask "Apply this data graphic to the selected shapes?". **Yes** makes the data graphic and gives it to the shapes, in place of any data graphic they have, in one undo step. **No** only makes it, and you can choose it in Available Data Graphics later. [Esc](key:Escape) goes back to the dialog and makes nothing.

## Apply after Linking Data to Shapes {#after-linking}

[Apply after Linking Data to Shapes](cmd:data_graphic.after_link) is a check mark under the same menu. While it is on, a shape you link to a row of data gets a data graphic if it has none: the same one as a shape that is already linked to that row, or else the design you used last on the page. Shapes you make by dragging rows onto the page get a data graphic named after the data set. It is on in a new drawing, and each drawing keeps its own setting.
