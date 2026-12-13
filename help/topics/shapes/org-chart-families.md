---
id: org-chart-families
title: Organization chart families
summary: Draw an organization chart with one of eleven families of shapes, drop each position on its manager, and change a whole chart to another family.
keywords: org chart, organization chart, organisation chart, family, position, executive, manager, assistant, consultant, vacancy, staff, team frame, change style, change family, position type, hierarchy, reporting, name
site: no
---
An organization chart is made of positions joined by reporting lines. DiaCraft has eleven families of position shapes. Each family is a stencil in **More Shapes**, **Business**, **Organization Chart**: Outline, Shaded, Compact, Round, Tab, Stack, Raised, Spacious, Side Bar, Split and Underline. Open a family from **More Shapes**.

Each family has the same positions by rank: Executive, Manager, Position, Assistant, Consultant, Vacancy and Staff. Compact has no Position. Each family except Compact also has a team frame, two shapes for several positions, two title blocks and three reporting lines.

## Build a chart by dropping

1. Drop an **Executive** on the page.
2. Drop a **Manager** onto the middle of the executive. The manager becomes its report: a reporting line joins them and the chart is laid out again.
3. Drop each next position onto the position it reports to.

A position that you drop takes the family of the chart. Until you choose a family, that is the family of the positions on the page. On an empty page, or a page with positions of several families, it is Outline. So a Round Position that you drop on an empty page is an Outline Position. To draw in another family, choose the family first (see below). Compact cards keep their family.

Each drop is one step: one [Cmd+Z](key:Cmd+Z) takes the position and its line away. Type the name and the title on the card or in the Shape Data window. The position shows them. A Vacancy shows "Vacant" until you give it a name.

The name is typed on the card or in the Shape Data window: what you type on the card is also the name in the Shape Data window, and a name that you change there shows on the card. To type on the name itself, select it (a third click) and type, press [F2](key:F2), double-click it or click it with the Text tool. With the whole position selected, typing and [F2](key:F2) edit the title.

On a Compact card the name is a line that you select with a second click, and on a Staff card it is the text of the card. The title works the same way: a title that you type, on a Compact card's title line or on the title of another card, is also the title in the Shape Data window, and a title that you change there shows on the card. A card that shows a department under its title keeps the title words as you typed them. The card and its data show the same name and title, and a change of family or style keeps them.

The parts of a position stay together. A first click selects the position and a second click one of its parts, but a drag of a part alone leaves it in its place, and the status bar says why: drag the position to move it ([Shapes locked against moving](topic:shapes-that-do-not-move#follows)).

## Change the family of a chart {#change-family}

1. Show the page that holds the chart.
2. On the Org Chart tab, choose [Change Style](ctl:OrgChartChangeStyle).
3. Choose one of the ten families in the gallery. The family that the chart uses has a mark.

The gallery shows Outline, Tab, Side Bar, Split, Shaded, Round, Stack, Spacious, Underline and Raised. Compact is not among them; a drawing that already uses Compact keeps working.

To draw with Compact, open its stencil from **More Shapes**. The stencil of the family that you choose opens in the Shapes window, so that you can drop its shapes at once.

The page keeps the family that you chose, also in the saved drawing. The positions that you drop on the page after that are of this family. On a page with no positions yet, choosing a family does only this, and opens the family's stencil.

Every position of the page becomes the same kind of position in the chosen family. The names, the data, the pictures and the reporting lines stay. Each position keeps its centre and takes the size of the new family.

Under the families is [Apply Automatic Layouts to Shape Styles](ctl:LayoutApplyToShapeStyle). It is checked at the start, and then the chart is laid out again after the change, as a second step. One [Cmd+Z](key:Cmd+Z) takes the layout back and keeps the new family. A second [Cmd+Z](key:Cmd+Z) takes the family back. Clear the item to change the family and leave every position where it is: the change is then one step. DiaCraft keeps the mark until you close the window.

- Compact has no Position. A Position in a Compact drawing is a Compact Staff card, and becomes a Position again when you choose another family.
- A Compact card has no place for a picture. The picture is not kept, and the status bar says so.
- A Vacancy shows no picture. A picture that you give a Vacancy is kept and shows again when the position becomes another kind.
- A style from [Card Styles](ctl:OrgChartCardStyles) stays on: the new family's positions wear the same style.

## Change the type of one position

Right-click a position and choose **Change Position Type**, then the new kind. The position keeps its name, its data, its picture and its reporting lines.

## Other items of a position's menu {#position-menu}

- **Arrange Subordinates...** asks how the reports of the position sit: side by side, in a column to the right or the left, or as the whole chart.
- **Change Picture...**, **Delete Picture** and **Hide Picture** work on the position's picture. A position with no picture, or with its picture hidden or deleted, shows its name and title in the middle of the card, across its width. A picture given with **Change Picture...** moves them back beside it.
- **Properties** opens the Shape Data window.
- **Hide Subordinates**, **Synchronize Subordinates** and **Create Synchronized Copy...** are greyed. DiaCraft does not do them yet.

## Drawings made before

A drawing made with an earlier version of DiaCraft keeps its positions as they were. A new position that you drop into it is a position of the new Outline family. Choose a family to give every position of the page the same look.
