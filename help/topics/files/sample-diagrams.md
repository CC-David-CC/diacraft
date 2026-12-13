---
id: sample-diagrams
title: Sample diagrams
summary: Open a finished example drawing of DiaCraft's own to see what a diagram can hold and to try the tools on it.
keywords: sample, samples, example, examples, demo, try, learn, swimlanes, org chart, network, floor plan, print
description: Open one of five finished example drawings in DiaCraft: an order process, an organization chart, a system overview, an office network and a floor plan.
---
DiaCraft has five finished drawings to look at and to take apart. Each one is a new drawing of your own: change anything in it, and nothing of the sample is lost.

## Open a sample {#open}

1. Open the File view and choose **New**.
2. Choose **Sample Diagrams**. Each tile shows a small picture of its drawing.
3. Choose a tile. A pane at the right shows the sample's name and what it holds. In a narrow window the pane takes the place of the tiles.
4. Choose **Open**.

DiaCraft asks about unsaved changes first. **Close**, or [Escape](key:Escape), goes back to the tiles and makes nothing.

An opened sample has no file and nothing to undo. Closing it without a change asks nothing. Save it with [Save As](cmd:file.save_as) to keep what you make of it.

> The words inside a sample's shapes are in English.

## The samples {#samples}

| Sample | What to look at |
|---|---|
| Order process | A cross-functional flowchart with four swimlanes, a decision and glued connectors. Move a step and its connectors follow. |
| Organization chart | Ten positions and their reporting lines, with a name and a title in each box. One position is vacant. |
| System overview | Blocks inside containers, and two callouts that stay with the shapes they point at. |
| Office network | Network and computer shapes joined from the internet to the desks, with dashed lines for the wireless links. |
| Office floor plan | Walls, doors, windows and furniture drawn to scale at 1:50 in metres, on a page with a border and a title, ready to print. |

Opening a sample also opens the stencils its shapes come from in the Shapes window, so that you can add more of the same.

## Units {#units}

A sample opens in the units of your region, as a new blank drawing does. The floor plan is always drawn in metres at a scale of 1:50, because its rooms are sized that way.

## From a program

A program asks for the samples with the command `sample.list` and makes one with `file.new` and its `sample` parameter. Both run from the command line and from an agent; see [Convert on the command line](topic:command-line).

## Use the keyboard

Press [Tab](key:Tab) to move from tile to tile, [Enter](key:Enter) to open the pane of the tile that has the focus, and [Escape](key:Escape) to close it.
