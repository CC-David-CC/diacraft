---
id: edit-data-graphic-item
title: Edit an item of a data graphic
summary: Choose how one field of a data graphic of your own shows: as text, a data bar, an icon picked by rules, or a fill color picked by the value.
keywords: edit item, new item, data graphic, data bar, icon set, color by value, text callout, rules, operator, color assignments, position, default position, more fields, field dialog, custom formula, progress bar, progress circle, speedometer, thermometer, star rating, people rating, multi-bar graph, stacked bar
site: no
---
An item of a data graphic shows one field of a shape's data. The **Edit Item** dialog sets how it shows it. To open it, choose a field in [Data Graphic Fields](ctl:DataOptionsPane), then press [Configure](ctl:DataGraphicsConfigure) on the Data tab. The [Edit Item](cmd:window.dataGraphicItem) command opens it too, on an item of a data graphic that the drawing keeps or on a new item, titled **New Item**.

## Choose the field and the type {#display}

1. For a new item, choose **Data field**. The list holds the Shape Data fields of the shapes on the page, and ends with [More Fields...](#more-fields) for anything else. The list is greyed when you edit an item that exists.
2. Choose **Displayed as**: **Text**, **Data Bar**, **Icon Set** or **Color by Value**.
3. Set what the type asks for, as below.
4. Choose **OK**. One undo step takes the change back. **Cancel** and [Esc](key:Escape) change nothing.

Each type keeps its own settings while you try the others.

## More fields {#more-fields}

An item can read more than the data of the shapes: a size, a date, the page's name, or a formula of your own. At the end of the **Data field** list, choose **More Fields...**. The **Field** dialog opens.

1. In **Category**, choose Shape Data, Date/Time, Document Info, Page Info, Geometry, User-defined Cells or Custom Formula.
2. In **Field name**, choose the field. For Custom Formula, type a ShapeSheet formula in the **Custom formula** box instead, such as Width + Height.
3. Choose **OK**. **Data field** shows your choice, and **Displayed as** stays as it was. **Cancel** and [Esc](key:Escape) keep the field you had.

Shape Data lists the fields of the selected shape. With no shape selected, it lists nothing, and you choose another category. User-defined Cells lists the cells of the selected shape. If a formula cannot be read, the item's dialog says so when you choose **OK**.

## Text and data bars {#text-and-bar}

Choose a **Style**. Text has 24 styles, such as Text callout, Bubble callout, Mobile callout and Heading 1, and DiaCraft's own Sail Tag; see [Show a shape's data as a graphic](topic:data-graphics#text-styles). Under **Details**, press a value to change it. Some values are a list, such as **Label Position**, and the others take what you type. Each style has its own settings. When you choose another style, a setting that you changed stays, and the others start as the new style has them.

A data bar has these styles:

- **Progress bar**, and **Data bar 1** to **Data bar 4**: a bar, a slim bar with a big number, a row of ten blocks, or a marker on a line;
- **Progress circle** and **Speedometer**: a ring or a half dial that fills with the value;
- **Star rating** and **People rating**: five stars or figures, filled by the value;
- **Thermometer** and **Multi-bar graph**: a thermometer or a column for each value;
- **Stacked bar 1** and **Stacked bar 2**: one bar that holds all the values, lying or standing;
- **Estuary Gauge**, **Ink Reservoir**, **Tidal Orbit** and **Harbor Dial**.

A bar is empty at **Minimum Value** and full at **Maximum Value**. A value past either end shows as that end. **Label** says what the bar is called; **\[Default\]** is the field's name. **Label Position** and **Value Position** put the label and the number above, under, beside or inside the drawing, or hide them. **Callout Width** sets how wide the item is, in inches or with `pt` in points; **Callout Height** sets how high a Progress circle, a Thermometer, a Multi-bar graph or Stacked bar 2 is. 0 keeps the style's own size.

## Several values in one bar {#several-values}

**People rating**, **Thermometer**, **Multi-bar graph** and the two stacked bars show up to five fields. The field of the item is the first. In **Details**, choose **Field 2** to **Field 5** from the fields of the page, or leave **\[Not used\]**. **Label 1** to **Label 5** name them. The values of a Multi-bar graph run from **Minimum Value** to **Maximum Value**; the values of the other four run from 0 to 100.

A text callout's **Label Position** puts the name left or right of the value, above it, below it, or leaves it out. A **Label** of **\[Default\]** is the name of the field. **Border Type** draws a line under the item or a box round it, and **Fill Type** is **None** or **Filled**.

## Icon sets {#icon-set}

Choose one of eighteen icon sets in **Style**. **Rules for showing each icon** has a rule for each icon the set uses: five, but four for **Lights**, three for **Icon set 1** and two for **Icon set 2** and **Icon set 4**. For each rule, choose an **Operator** and a **Value**. **between** and **not between** take two values, and **\[Not Used\]** turns the rule off. A new icon set item starts at its own place, at the right and at the top, with its rules set to **equals** and no value yet. A rule that still has no value shows nothing, and is saved as **\[Not Used\]**. **OK** needs at least one rule with a value, and says so if there is none. A traffic signal lights its red lamp for the first rule, its yellow lamp for the second, its green lamp for the third and all three for the fourth.

A value can be:

- typed, with **Enter a value**;
- a date from a calendar, with **Enter a date...**;
- a ShapeSheet formula, with **Enter an expression**;
- another field, with **More Fields...**.

## Color by value {#color-by-value}

**Coloring method** gives each value its own color or, for a number field, each range of values. **Color assignments** lists them with a **Fill Color** and a **Text Color** each. **Use Default** keeps the shape's own text color. A new item starts with a color for each value, in order (numbers by value, other values alphabetically): the colors go round the color wheel, from red through orange, yellow-green, green, cyan, blue and violet to pink, and then take the colors between them. A color you pick in the palette is kept as that color, whichever swatch you pressed.

Choosing ranges splits the span from 0 (or from the smallest value, where that is below 0) to the largest value of the field into four equal parts, the highest first. Each end of the span is rounded away from 0 to its first digit: 63 gives 70, 250 gives 300, -33 gives -40, and 0.9, 40 and -30 stay as they are. Where every value is below 0 the top of the span is 0. Values of 21, 42 and 63 give 52.5 to 70, 35 to 52.5, 17.5 to 35 and 0 to 17.5; values of 5, 12 and 250 give 225 to 300, 150 to 225, 75 to 150 and 0 to 75; values of -30, 10 and 40 give 22.5 to 40, 5 to 22.5, -12.5 to 5 and -30 to -12.5. With no value above 0 and none below it the ranges are 75 to 100, 50 to 75, 25 to 50 and 0 to 25. A row of ranges has no color of its own until you pick one: it shows the fill color of the drawing's theme, and each row after the first mixes in more white, so a new theme recolors the shapes. On a number field the item holds both from the start: the color for each value, and the four ranges, whichever way you color. The rows of the way you did not choose stay with the item, so choosing the other way brings them back.

**Insert** adds a row after the one you are in, and **Delete** takes that row out. An inserted row of ranges is 0 to 0 and has no color.

## Position {#position}

**Use default position** places the item where the data graphic says, and greys **Horizontal** and **Vertical**. Clear it to give the item its own place. Color by value colors the shape itself, so it has no position.
