---
id: cross-functional-flowcharts
title: Cross-functional flowcharts
summary: Draw a flowchart in swimlanes: add lanes and separators, turn or mirror the structure, move lanes, set margins, turn labels and choose one of twelve styles.
keywords: cross-functional flowchart, swimlane, swimlanes, lanes, lane, phase, phases, separator, function, process, responsibility, orientation, direction, right to left, mirror, rotate lane label, margins, style
description: Draw a flowchart in swimlanes: add lanes and separators, turn or mirror the structure, move lanes, set their margins and labels and choose a style.
---
A cross-functional flowchart shows who does each step of a process: each person or team has a lane, and phases cut across the lanes in time. A shape you drop in a lane belongs to it and moves with it. While the page on view has such a structure, the Cross-Functional Flowchart tab shows at the right end of the tab row.

## Start one {#start}

- In the File view, choose **New**, then **Cross-Functional Flowchart**: its detail shows four variants under the picture. Choose one, then **Create**:
  - **Cross-Functional Flowchart**, marked when the detail opens: a page with a structure of lanes and phases, ready to name.
  - **Horizontal Cross-Functional Flowchart**: three lanes one under the next, with a sample flowchart of a support request.
  - **Shared Process Cross-Functional Flowchart**: three lanes, with a sample of a new product in which one step is shared by two lanes.
  - **Vertical Cross-Functional Flowchart**: four lanes side by side, with a sample of a purchase request.
- Each of the three samples has one separator and a flowchart of connected shapes. Type over their words, or delete them.
- Or drop **Swimlane** from the Cross-Functional Flowchart Shapes stencil on a page with no lanes: it makes a structure of one lane and one phase. On a structure, a dropped Swimlane adds a lane before or after the lane under it, and a dropped **Separator** splits the phase under it.

Type over a lane's label, **Function**, and a phase's label, **Phase**, to name them. Then drop your flowchart shapes in the lanes.

## Add lanes and separators {#insert}

Select a lane, then on the Cross-Functional Flowchart tab:

- [Swimlane](ctl:InsertSwimlane) adds a lane after it, or at the end when no lane is selected. The arrow of the button offers [Insert Swimlane Before](ctl:SwimlaneInsertBefore) and [Insert Swimlane After](ctl:SwimlaneInsertAfter). The new lane is as thick as the one beside it, and the lanes after it make room.
- [Separator](ctl:InsertSeparator) splits a phase in two, so that the lanes are divided in time. A structure with no phases gets two. The lanes keep their length.
- [Page](ctl:InsertPage) adds a page the size of the printer paper, with a structure of the same lanes, titles, thicknesses and style and one phase, ready for the next part of the process.

The lane or phase made is selected.

A lane's own menu, which you open with a right click or with [Shift+F10](key:Shift+F10) on a selected lane, holds **Insert 'Swimlane' Before** and **Insert 'Swimlane' After**, in a group of their own after **Cut**, **Copy** and **Paste**. The menu of a lane or a phase also has **Swimlane**, with **Insert Separator** and **Rotate Lane Label**.

## Arrange the structure {#arrange}

- [Orientation](ctl:SwimlaneOrientation): [Horizontal](ctl:SwimlaneHorizontal) puts the lanes one under the next, [Vertical](ctl:SwimlaneVertical) side by side.
- [Direction](ctl:SwimlaneDirection): [Left to Right](ctl:SwimlaneLeftToRight), or [Right to Left](ctl:SwimlaneRightToLeft) for the mirror image. Lane labels go to the right end, the phases run from the right, and the shapes in the lanes move with them. Vertical lanes then run from the right, with the phase labels on the right side. A title down the left side of the frame, or a pool's name strip, goes to the right side too, and the frame moves by its width, so the lanes stay where they are. If the lanes lie across the page and the page's connector routing has a direction, it changes too; vertical lanes leave it as it is. The way the structure runs is marked.
- [Margins](ctl:ContainerMargins): the room kept round the shapes in each lane, from nine lengths in the page's units. The length the structure has is marked.
- [Move Earlier](ctl:SwimlaneEarlier) and [Move Later](ctl:SwimlaneLater): move the lane selected one place along the lanes, with what it holds. You can also drag a lane or a phase by its label to another place.

Drag the edge of a lane to make it thicker: the lanes after it make room. Resize the frame to make every lane longer.

## Design {#design}

- [Rotate Lane Label](ctl:RotateLaneLabel) moves the label strip of the lanes selected from their side to their top, or back. The words stay.
- [Style](ctl:SwimlaneStyles) gives the structure one of twelve styles: with or without fill, with the title across the top or down the side. The structure's style is marked. See [Containers](topic:containers#swimlane-styles).

Each choice on the tab is one step, so [Ctrl+Z](key:Cmd+Z) takes it back.

## What the tab works on {#selection}

The tab works on the lane, the phase or the structure selected, and on the page's first structure when nothing of one is selected. Move Earlier and Move Later need a lane selected. A lane on a locked layer cannot be moved or changed, and the tab says so.
