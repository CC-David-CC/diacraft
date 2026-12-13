---
id: containers
title: Containers
summary: Put a frame with a heading round shapes, choose one of 14 styles or 15 designs, type its title, and manage what it holds.
keywords: container, frame, group shapes, heading, title, lane, design, style, margin, lock, disband, members, box, swimlane, cross-functional flowchart, title bar, class, interface, enumeration, member, separator, list
site: no
---
A container is a frame with a heading that holds shapes. Moving, copying or deleting the container does the same to what it holds, but a shape [locked against deletion](topic:locked-shapes#delete) stays on the page when you delete or cut the container. A shape dropped inside the frame joins it, and a shape moved out leaves it.

## Add a container {#add}

1. Select the shapes the container should hold, or select nothing for an empty one.
2. On the Insert tab, choose [Container](ctl:ContainerGallery).
3. Choose a style or a design. With the keyboard, press the down arrow to move through the tiles and press Enter. The tile that has the focus has a ring inside it.

The container is the box that holds the shapes you selected, with room round them. An empty container is placed in the middle of the view. Each choice is one step that [Cmd+Z](key:Cmd+Z) takes back.

A container of a style keeps the room that style gives round its shapes, has three connection points on each side and goes on the layer **Container**, which is made when the page has none. An empty one is 75 by 50 millimetres.

## Styles and designs

The gallery lists the styles first, then the designs. A style is one shape with a plain, tinted, dashed or bracketed frame. A design draws the container with colored parts, such as a header band, a tab or a pair of rails. Designs are groups of shapes, so you can change the fill or line of one part after you click the part a second time.

Quarry Lane, Reed Sleeve and Harbor Hinge put the title up the left side. The others put it along the top. Use [Heading Style](ctl:ContainerHeadingStyles) to put it on any side.

## Type the title {#title}

Select the container and type, or press F2, then type and press Escape. A script sets the title with [shape.set_text](cmd:shape.set_text) on the container.

## Change the look {#change}

1. Select the container. The Container Format tab opens.
2. Choose [Container Styles](ctl:ContainerStyles) and pick another style or design.

The title, its formatting, the size, the members and the settings stay. A change draws the colored parts again, so a color you gave one part is replaced. If you typed words on one of those parts, the change is refused until you remove them. If the title of a design holds a field that reads the title's own size, an older style is refused until you change the field. A side you chose for the heading stays. A style of a swimlane can change, but a design cannot be put on a swimlane.

## Size and members {#members}

- [Margins](ctl:ContainerMargins) sets the room kept round the shapes inside. Its menu lists nine lengths, in millimetres on a metric page (0 to 40 mm) or in inches on a US page (0 to 1 in), and marks the length the container has.
- [Automatic Resize](ctl:AutomaticResize) decides whether the container grows or shrinks with its shapes, and [Fit to Contents](ctl:FitToContents) fits it now.
- [Lock Container](ctl:ContainerLock) keeps shapes from joining or leaving. While it is on, a shape in the container cannot be moved out of it, deleted or cut, not even along with another container that also holds it: DiaCraft says why and changes nothing. The frame of a cross-functional flowchart is always locked, and Lock Container is unavailable while it is selected. Its lock holds none of the flowchart's lanes, phases and lists, or the shapes in the lanes: you can delete, cut and move them as usual. A shape you drop over the frame outside the lanes does not join it. A drawing keeps the lock when another program opens it, and a container that program locked opens locked.
- [Select Contents](ctl:SelectContents) selects what the container holds. It and [Fit to Contents](ctl:FitToContents) are quiet while the container holds nothing.
- [Disband Container](ctl:ContainerDisband) removes the frame and keeps the shapes.

A design is not ungrouped into separate parts. Use [Disband Container](ctl:ContainerDisband) instead.

## Containers without the tab {#lists-without-tab}

Some containers have no Container Format tab. These are the parts of a cross-functional flowchart (its frame, the list that holds the lanes, a lane, the list that holds the phases, a phase and a separator), a pool and its lane, the containers of a UML activity diagram, and the lists and the field container of a legend. A container from a file that asks for no tab has none either. The commands still work on them: The container commands still work on them from a script, and the right-click row Add to Underlying Container is there. Select a container of your own beside one of these parts and the tab shows. A script reads which containers bring the tab with [container.info](cmd:container.info).

## UML classes {#classifier-lists}

A UML Class, Interface and Enumeration are lists. Their attributes and operations are separate Member and Separator shapes that the list holds in order, under its header. A Crow's Foot Entity and Entity With Attributes are lists in the same way: their Attribute, Primary Key Attribute and Primary Key Separator shapes join and leave them as the members of a class do ([Build a Crow's Foot entity](topic:uml-and-database#entity)).

- Drop or move a Member or a Separator so that its middle is inside the class, and it joins at that place. Let its middle go just under the class (within 10 mm, between its sides), and it joins at the end. The others make room, and the class grows.
- While you drag a Member or a Separator over a class, a bar across the class shows where it would join. A shape that cannot join shows no bar: a connector, a callout, a shape a lock holds where it is, or an item of a class with Lock Container on. A shape that a lock holds where it is does not join when you move it together with other shapes.
- Move an item out of the class, and it leaves and goes back to the width of its stencil shape. The items below close up.
- Take the last item out of a class, and the class keeps its height until an item joins again.
- Move an item inside the class to change its place.
- Move, copy or delete the class, and its items go with it. A class in a container takes its items with it.
- Type more lines into a Member, and it grows. The items below move down and the class grows with them.

A class has no Container Format tab: its header items are on its right-click menu, and its Resize List handle sets its width. Items always take the width of the class. A script reads the list with [list.info](cmd:list.info), puts shapes in it with [list.insert](cmd:list.insert), and changes the order with [list.reorder](cmd:list.reorder).

A shape pasted just under a UML class, interface or enumeration, rather than inside it, does not join the list; one you drag or duplicate there does. A duplicate of a member or separator of the list goes into the list right after the one you duplicated.

## Swimlane styles {#swimlane-styles}

A cross-functional flowchart's lanes sit in a frame with a title bar, and change their look together:

1. Select a lane or the frame, or nothing for the first flowchart on the page.
2. On the Cross-Functional Flowchart tab, choose [Style](ctl:SwimlaneStyles) and pick one of the twelve tiles.

The Side Title styles put the title bar down the left side; the others put it across the top. The title bar is 0.5 in thick on a US page and 10 mm on a metric page, and the lanes sit below or beside it. The styles with Fill color the lanes blue gray, and the No Fill styles leave them white. Lane labels are white on a dark band, and so is a title you type on the frame's title bar, unless you give it a color of your own. A new flowchart starts with Style No Fill 1, and the current style's tile is marked. Each choice is one step that [Cmd+Z](key:Cmd+Z) takes back. A flowchart saved by an earlier version keeps its look until you pick a style. A flowchart you dropped on a page with a drawing scale keeps the size of its lane labels when you pick another style.

The tab's [Page](ctl:InsertPage) adds a page with a copy of the flowchart's lanes, their titles and sizes, its style and its margin, but none of your shapes. The new page is the size of the printer paper, turned the way the paper is held, and the copied flowchart is made narrower when it would not fit on the page you were on or on the paper. The new frame and lanes keep the margin, and the Margins menu marks it on the new page.

The tab's [Margins](ctl:ContainerMargins) sets the room inside the lanes. With the frame selected, the length you choose goes to the frame and to every lane at once, except a lane on a locked layer, which keeps its own, and the menu marks the frame's length. With one lane selected, only that lane changes. A new flowchart starts at 0.25 in on a US page and 7.5 mm on a metric page. A lane you add later takes the flowchart's margin as it stands, not that starting one. Each choice is one step that [Cmd+Z](key:Cmd+Z) takes back, and choosing the length already marked changes nothing.

## What a saved file keeps

A DiaCraft drawing, a `.vsdx` drawing and an `.odg` drawing keep containers, their styles, designs and members. In an `.odg` drawing that you opened from a file, some changes cannot be saved over that file yet, such as a different design or heading side for a design, and some title changes. A shape that you drop into a container is saved over the file. Saving then says so and writes nothing; save a copy as a DiaCraft drawing to keep the change. Other programs see a design as an ordinary group of shapes.

## Not available yet

A theme does not recolor a design. There is no preview on the page while the pointer is over a tile.
