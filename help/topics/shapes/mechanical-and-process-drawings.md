---
id: mechanical-and-process-drawings
title: Draw mechanical parts, fluid power and process diagrams
summary: Use the Mechanical and Process Engineering stencils: their menus, a valve that splits a pipeline, and the list masters that make a table.
keywords: engineering, mechanical, process, fluid power, hydraulic, pneumatic, valve, cylinder, pump, fastener, bolt, screw, nut, washer, rivet, spring, bearing, welding, weld, tolerance, datum, feature control frame, p&id, piping, pipeline, instrument, vessel, tank, heat exchanger, equipment list, tag
site: no
---
Sixteen stencils under **More Shapes**, **Engineering** draw machine parts and process plants. Eight are in the **Mechanical Engineering** folder: **Fluid Power - Valve Assembly**, **Fluid Power - Equipment**, **Fluid Power - Valves**, **Fasteners 1**, **Fasteners 2**, **Springs and Bearings**, **Welding Symbols** and **Geometric Dimensioning and Tolerancing**. Eight are in the **Process Engineering** folder: **Equipment - General**, **Equipment - Heat Exchangers**, **Equipment - Pumps**, **Equipment - Vessels**, **Instruments**, **Pipelines**, **Valves and Fittings** and **Process Annotations**. A new drawing does not open them; open one from **More Shapes**, or start from a template that opens it. The symbols are DiaCraft's own drawings of the usual conventions.

## Fluid power {#fluid-power}

- A valve is a row of squares, one for each position. Build one from **Fluid Power - Valve Assembly**: an envelope of two, three or four positions, the flow paths of each square (arrows, and short bars for a closed port) and the actuators, such as **Spring**, **Lever** or **Pilot operated**, whose ends glue to the envelope.
- **Fluid Power - Valves** has whole valves ready to use. Their right-click menu chooses the arrows (**Arrow Up**, **Arrow Down**, **Both Arrows**, **No Arrows**), shows the ports' **Extensions** and the lines of **Infinite Positions**.
- A pump, motor or actuator of **Fluid Power - Equipment** draws its energy triangle solid for oil and open for air: **Pneumatic** or **Hydraulic** on its menu turns it. **Pump**, **Motor** and **Pump-motor** choose the triangles' direction; a cylinder's menu chooses its springs and cushions.

## Fasteners, springs and bearings {#fasteners}

- A fastener is drawn to scale from its Shape Data. When you drop one by hand, DiaCraft asks for its **Thread Diameter**. Choose another size in the **Shape Data** window, or with **Set Standard Sizes...** on its menu, and the part is drawn at that size; a new **Shaft Length** draws a longer or shorter shaft.
- **Simplified** leaves out the thread and the centre line; **Hide Hidden Detail** leaves out the hidden lines of a top view or a nut.
- A bearing's menu turns its hatching on and off (**Hatched**, **Unhatched**).

## Welding and tolerances {#welding-gdt}

- **Arrow** and **Arrow with bend** carry a weld's reference line, its arrow and its tail. Place the weld symbols (**Fillet**, **V-groove** and the others) on the line: below it for the arrow side, above it for the other side.
- **Geometric Dimensioning and Tolerancing** holds feature control frames with one to three datum boxes, datum marks and the characteristic symbols to place in a frame's boxes.

## Process diagrams {#process}

- Equipment, valves, pipelines and instruments carry the rows a process list reads: a description, a material, a maker and a model, and for a pipeline its size, schedule and design pressure and temperature. The rows are empty until you fill them in the **Shape Data** window.
- Each carries a tag: **E-1**, **E-2** and so on for equipment, **P-1** for a pipeline, **I-1** for an instrument and **S-1** for a signal line, given when you drop it. Each letter counts on its own, over all the pages of the drawing. A copy gets the next number; a shape you cut and paste keeps its number while no other shape has it. A valve is not numbered: it keeps the tag its stencil gives it, **V-0**, and a copy of a valve keeps the tag of the valve it was made from. **Hide Tag** on its menu hides the tag.
- A **pipeline** is a connector: drag its ends to equipment. Drop a valve of **Valves and Fittings** on a straight pipeline and the pipeline splits: the valve turns to the line, and two pipelines now run to and from it. **Undo** puts the one pipeline back. A pipeline drops on a slant and is drawn with right-angled legs. A valve dropped on a pipeline with a bend is put into the line but not turned to it. To have the valve turn, make the pipeline straight first: right-click it and choose **Straight Connector**.
- An instrument bubble holds its letters and loop number as its text. Tick **Resize Shape with Text** on its menu and the bubble grows to fit the text.

## Lists of the drawing {#lists}

**Equipment list**, **Pipeline list**, **Valve list** and **Instrument list** in **Process Annotations** are not shapes. Drop one on a page and DiaCraft lists the page's equipment, pipelines, valves or instruments in a table there. When the page holds none of them, it says so and places nothing.
