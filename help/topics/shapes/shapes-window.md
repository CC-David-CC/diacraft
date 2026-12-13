---
id: shapes-window
title: Use the Shapes window
summary: Choose stencils, select and place shapes, keep Quick Shapes, and minimise or float the Shapes window.
keywords: shapes, stencil, stencils, master, masters, quick shapes, drag, insert, float, dock, minimise, more shapes, categories, folders, search, more results, stop search, no matches, embellishments, ornament, divider, workflow, department, work flow, 3-D
site: no
---
The Shapes window at the left of the drawing area holds your stencils. It has the heading **Shapes**, a search box, **More Shapes**, a title for each open stencil, and the shapes of one stencil as tiles. A tile shows only its shape; rest the pointer on it to see its name.

## Choose a stencil {#stencils}

- Click a title to show its shapes. The title on view is bold in a rounded border.
- Drag a title up or down to reorder the stencils, or use **Order** on the title's right-click menu.
- In **More Shapes**, point to a category and choose a built-in stencil to open it and show its shapes. A check mark means the stencil is open. Choose the checked stencil to close it. Choose it again to reopen it. The menu stays open, so you can open or close several stencils; click outside it or press [Esc](key:Escape) to close it. Shapes you placed stay on the drawing.
- Right-click a title and choose **Close** to close its stencil. When the last stencil closes, **Quick Shapes** can still appear in the title list. Choose **More Shapes** to reopen a built-in stencil.
- For a stencil file, choose [Open Stencil](cmd:shapes.openStencil) in **More Shapes**. See the next section.
- Drag the line under the titles down to see more titles.

## When a stencil does not load {#browser}

In the browser version, the shapes of a stencil other than Basic Shapes and Basic Flowchart Shapes come from a file that the page fetches the first time you open the stencil. Nothing is sent with the request.

- Its title appears at once, with **Loading…** where the tiles will be. There is nothing to drag until the file has come. This is so for the crop and electrical clip art stencils too.
- If it could not be had, the title stays and one sentence says why, for example that the server answered 404 or that the network is not reachable. Choose [Try Again](cmd:shapes.retryStencil) to ask once more, or **Close** to take the stencil away.
- A shape from a search result, a Change Shape or a menu action that needs the file shows **Loading** and the stencil's name in the status bar, and is done when the file has come. A shape you dragged onto the page is then selected, and asks for its data if it asks on a drop. If the stencil fails, the status bar gives the reason and nothing changes.
- Basic Shapes, Basic Flowchart Shapes and the drawing itself keep working with no network. A stencil already fetched in this tab stays loaded.
- A drawing you open needs no stencil file: its shapes are drawn at once. The page then fetches the files of its stencils in the background, one at a time and after anything you ask for, so that their shapes are ready when you show them. A crop or clip art stencil that the drawing lists shows **Loading…** until its file has come, and then its shapes.
- A template waits for its stencils before it makes the drawing. See [Start a drawing from a template](topic:start-from-template#browser).

The desktop programs read the same files from the install folder and never wait.

## Find a stencil in More Shapes {#more}

**More Shapes** lists the categories of stencils in alphabetical order, such as **General** and **Flowchart**.

1. Choose **More Shapes**. In the minimised window, choose its icon.
2. Point at a category to see its stencils. A folder inside a category opens the same way.
3. Choose a stencil. It opens if it is not open, and its shapes show. Choose it again to close it.
4. Choose more stencils, or click outside the menu or press [Esc](key:Escape) to close it. The menu stays open until you do.

A check mark is on each stencil that is open. A dot is on each category and folder that holds an open stencil, however deep, so you can find the open stencils without opening every list. While the menu stays open, its rows stay where they are; the next time it opens, the open stencils come first. A stencil can be in more than one folder: **Arrow Shapes** is under **Flowchart** and under **Business**, **Business Process**, and either one shows the same stencil. Only categories and folders that hold a stencil are listed. Stencil files you opened are in the title list, not in **More Shapes**.

With the keys, [F6](key:F6) goes into the Shapes window and [Tab](key:Tab) moves to **More Shapes**. [Enter](key:Enter) opens the menu. [Down](key:Down) and [Up](key:Up) move between its rows, [Right](key:Right) opens a category or a folder, [Left](key:Left) goes back, and [Enter](key:Enter) or [Space](key:Space) opens or closes the stencil you are on and keeps the menu open. [Esc](key:Escape) closes the menu. The row you are on has a ring.

## Select and place shapes {#place}

A click selects a shape and places nothing. Hold Ctrl (Command on a Mac) and click to add or remove a shape; hold Shift and click to add one.

To put shapes on the page:

1. Drag a tile onto the page, and let it go where the shape should be.
2. Or select up to 256 tiles and press [Ctrl+Enter](key:Cmd+Enter). The shapes go to the middle of the view in one undo step. If more tiles are selected, reduce the selection and try again.

If a shape asks for data, enter its values and choose **OK**, or choose **Cancel** to keep its values as placed. When several shapes ask, their questions appear in selection order.

From the keyboard, [F6](key:F6) goes into the window, and [Tab](key:Tab) moves from the arrow at the top to the search box, **More Shapes**, the titles and the tiles, and in search results (which stand where the titles and the tiles do) on to each **More results...**. In the tiles the arrow keys, [Home](key:Home), [End](key:End), [Page Up](key:PageUp) and [Page Down](key:PageDown) move between shapes, [Shift+Enter](key:Shift+Enter) selects or deselects the shape you are on, [Ctrl+A](key:Cmd+A) selects all, and [Esc](key:Escape) cancels. [Shift+F10](key:Shift+F10) opens a menu.

## Copy a shape from a stencil {#copy}

1. Click a tile, or select several tiles.
2. Choose [Copy](cmd:shapes.copy) on a tile's right-click menu, or press [Ctrl+C](key:Cmd+C).
3. Click the drawing where the shapes should go, and paste with [Ctrl+V](key:Cmd+V).

The paste puts on the page the shapes a drag of those tiles would make. The copy does not change the drawing. **Copy** on one of the selected tiles copies them all; on another tile it copies that one alone. A shape that runs a report places nothing on an empty page, so it cannot be copied.

## Help on a shape of a stencil {#help}

Right-click a tile and choose **Help**. The Help pane opens on this topic. When the shape names a help file of its own, the pane says which, and DiaCraft does not open it. The name stays in the drawing and in every file you save.

## Quick Shapes {#quick}

The shapes above the thin line in a stencil are its Quick Shapes. The **Quick Shapes** title gathers those of every open stencil.

- Right-click a tile and choose [Add to Quick Shapes](cmd:stencil.add_quick) or [Remove from Quick Shapes](cmd:stencil.remove_quick), or drag the tile across the line.
- A built-in stencil starts with its own Quick Shapes. A stencil file starts with none, and shows **Drop Quick Shapes here**.
- [Reset Stencil](cmd:stencil.reset) on the title's menu gives the stencil its first Quick Shapes again.

Your choice is kept in the drawing, not in the stencil file. A stencil file is known by its name and its folder.

## Basic Shapes and the General stencils {#general}

**Basic Shapes** holds 58 figures, and **Decorative Shapes** holds faces, ribbons, scrolls, waves, stars and other decorations. **Blocks**, **Blocks Raised**, **Blocks With Perspective**, **Graph and Math Shapes** and **Venn Diagram Shapes** are under **General** in **More Shapes**. A new drawing keeps those five closed. On a page measured in millimetres, a shape that has a metric size drops at that size.

- Each region of a Venn set diagram is a shape of its own. Click it a second time to select it, and type its text.
- A shape in **Blocks With Perspective** has the Shape Data field **Depth**. Its sides run toward one point, and the depth sets how far they go.
- Some shapes keep a corner size, a bar width or that point in the ShapeSheet. Change the cell there. The window does not drag these control handles yet.
- Some right-click items of these shapes are grey: they do not run yet.

The 5-Point Star, the 6-Point Star and the Cross are in **Basic Shapes** now. The Ribbon is the **Up Ribbon**.

## Embellishments {#embellishments}

**Embellishments**, under General in **More Shapes**, holds 41 ornaments, including dividers, corner marks and small figures. Search for Quill Comma to find a curved mark, or Harbor Spool for a horizontal divider. A new drawing keeps it closed. Its default Quick Shapes are Copper Wake and Tide Spandrel.

1. Choose **More Shapes**, then **General**, then **Embellishments**. Or type `divider`, `ornament` or a name in the search box and press [Enter](key:Enter).
2. Drag an ornament onto the page.
3. Drag its handles to make it wider or taller. Its lines keep their thickness.

An ornament keeps its own colours. Change them as you change the fill and line of any shape. Some ornaments, such as Folio Seal, are groups: the colour of the group changes all its parts, and a second click picks one part.

Nine designs drop as page-sized frames with space in the centre for the drawing. Dune Keystone, Vellum Turn, Frost Panes and Ink Comb have a Thickness row in the ShapeSheet. Its X cell changes the depth of the border.

Paper Burr and Nacre Clasp drop at an angle. Save as a DiaCraft drawing or VSDX to keep these groups at that angle. To save them in ODG, turn each group upright first.

## Workflow stencils {#workflow}

**Flowchart** in **More Shapes** also holds twelve stencils for workflows, closed in a new drawing:

- **Department**, **Work Flow Objects** and **Work Flow Steps** hold pictures of departments, things and steps. Each also has a **3-D** stencil of its own.
- **Workflow Actions**, **Workflow Conditions** and **Workflow Stages and Steps** hold the boxes of an automated workflow. The first two also come as **(Classic)** stencils.
- **Workflow Terminators (Classic)** holds a start and an end.

To use them:

1. Choose **More Shapes**, then **Flowchart**, then a stencil. Or type a shape's name in the search box and press [Enter](key:Enter).
2. Drag a shape onto the page.
3. Type to name it. A picture shows its name below itself, and the name stays level when you turn the shape. A box shows its name inside.
4. To move a picture's name, choose Home › Tools › [Text Block](ctl:TextBlockTool), then drag the name.

A stage, a step and a loop are containers: drop shapes inside them. A 3-D picture has no connection points; its stencil holds a connector.

## Search {#search}

Type in the box to narrow the stencil on view by name. Press [Enter](key:Enter), or choose **Start search** (the magnifier), to search every stencil. Stencils you have not opened are searched too, the crop stencils and **Residential Electrical Clipart** among them: `flower` finds the shapes of the **Flowers** stencil. Dragging a shape from the results does not open its stencil.

A shape is found by its own name and by its search words, which are other names for it. The shapes that come with DiaCraft also carry words for what their stencil is about, so `plumbing` finds the shapes of the **Plumbing** stencil, and `valve` finds the valves of every valve stencil. The search matches whole words, and every word you type must be found. The name of a stencil is not searched: a stencil file you opened is found only by its shapes' own names and search words.

While a search is on, its results take the place of the stencil titles and of the tiles under them. They stand under a heading for each stencil, in alphabetical order. Each heading shows its first four shapes, also in alphabetical order.

- Choose **More results...** under a heading to see up to 20 of its shapes. Choose it again to see the rest. From the keyboard, [Tab](key:Tab) reaches it from the shapes, and [Enter](key:Enter) or [Space](key:Space) chooses it.
- Drag a shape onto the page, as from any stencil.
- If nothing is found, the window says **No matches**. Try fewer words.
- A search lists at most 500 shapes. If more match, every place goes first to a shape found by its own name or search words, and shapes found only by what their stencil is about fill the places left. Add a word to narrow the search.

While a search is on, a cross takes the magnifier's place: **Stop search**. Choose it to take the results away, empty the box and bring back the stencil titles and the stencil you had before, as they were. Emptying the box ends the search too, and so does showing or opening another stencil with **More Shapes**.

Dragging a tile onto the page, or a shape on the page, gives the keyboard to the drawing. The search box keeps its words and results, and [Ctrl+Z](key:Cmd+Z) or [Delete](key:Delete) acts on the drawing with no click.

## Minimise, resize and float {#window}

- The arrow at the top minimises the window to a strip of shapes you can still drag. The arrow at the top of the strip brings it back at the same width.
- Drag the window's right edge to make it wider or narrower.
- Drag the heading **Shapes** onto the drawing, or choose **Float Window** on a title's menu, to float the window. Double-click its heading to dock it again. With the Shapes window or its minimised strip focused, [Alt+Space](key:Alt+Space) opens its menu.
- Turn tile tips off in File, Options, Advanced, with **Show Shapes window ScreenTips**.

## Not available yet

Cut and Paste of shapes in a stencil, My Shapes, editing and saving stencils, the Document Stencil, new stencils and help from a shape's menu are drawn but do nothing yet.
