---
id: check-diagram
title: Check a diagram
summary: Check a drawing against rules, such as a connector that joins nothing or two shapes drawn over each other, and go through the issues the Issues pane lists.
keywords: check diagram, validate, validation, rules, rule set, issues, issues window, issues pane, ignore, ignore rule, show ignored issues, import rules, flowchart rule set, loose connector, overlapping shapes, process tab, diagram validation, delete connector
description: Check a drawing against rules, list issues in the Issues pane, fix a loose connector or overlapping shapes, ignore what you accept, and import rule sets.
---
A drawing can break rules that no one writes down: a connector that joins nothing, a step that no line reaches, two shapes drawn on top of each other. DiaCraft checks a drawing against a set of rules and lists each break as an **issue**. Nothing in the drawing changes until you choose to fix an issue.

## Check the drawing {#check}

On the Process tab, in the Diagram Validation group, choose [Check Diagram](ctl:DiagramCheckMenu). The check looks at every foreground page and lists the issues in the **Issues** pane, which opens at the right of the drawing area. The pane does not check again by itself: choose Check Diagram again after you change the drawing. Undo takes a check back, and the list returns to what it was.

When the drawing breaks none of its rules, a box says so and the pane stays closed.

A drawing that holds no rule set is checked against the **DiaCraft Rule Set**, which the check imports into it first.

## What the rules look for {#rules}

A drawing holds **rule sets**. Each rule set holds rules, and each rule has a category. DiaCraft ships two:

| Rule set | What it looks for |
|---|---|
| DiaCraft Rule Set | A connector that is not glued to a shape at one end or both (**Loose connector**); a shape that overlaps another shape on the same page (**Overlapping shapes**) |
| Flowchart Rule Set | A connector not glued at both ends; a step with no connector in or no connector out; a page with no start shape or no end shape; a shape that nothing joins; a start or end shape with connectors both in and out; a decision with fewer than two ways out; a connector glued to a shape that is not a flowchart shape; a flowchart shape with no text; a shape in no swimlane of a cross-functional flowchart |

The Flowchart Basic and Cross-Functional Flowchart templates hold the Flowchart Rule Set already.

Two shapes overlap when both are at the top of the page, both have an area, and the area they share is larger than a hundredth of a square inch. A shape inside a container, a callout and its shape, and a shape that stays on the border of another are not counted. The check follows the outline of a shape, so a shape that only has the other's box over it does not count.

## Go through the issues {#pane}

The **Issues** pane lists each issue with the **Rule** that raised it and its **Category**. Choose an issue to go to its page and select its shape. An issue of a page has no shape, and selects none.

- Right-click an issue to ignore it, ignore its rule, show the ignored issues, or arrange the list by rule, by category or by page.
- The line at the bottom of the pane says when the drawing was last checked and how many issues are listed and ignored.
- An issue whose shape or page has been deleted since the check stays on the list, greyed, until you check again.

You can open and close the pane with [Issues Window](ctl:IssuesWindow). The issues are saved with the drawing, so the pane shows them again when you open the file.

## Fix an issue {#fix}

An issue can have one button in its row. It does one thing and one undo step takes it back.

- **Delete Connector** deletes the connector of a loose connector issue.
- **Select Both** selects the shape and every shape it overlaps, so that you can move them apart.

The list does not change when you fix an issue. Check the diagram again to see what is left.

## Ignore an issue or a rule {#ignore}

Use [Ignore This Issue](ctl:IgnoreThisIssueMenu) on the Process tab, or the right-click menu of the pane, for what you accept.

- **Ignore This Issue** hides one issue.
- **Ignore Rule** hides every issue of the issue's rule.
- **Show Ignored Issues** lists the ignored issues too, in a shaded row, with a column that says whether the issue or its rule is ignored.
- **Stop Ignoring This Issue** and **Stop Ignoring Rule** bring the issues back.

An issue you ignored stays ignored when you check again, and so does a rule. Each of these is one undo step. A lock on a layer never stops you from ignoring an issue, because ignoring changes no shape.

## Choose the rules {#rules-to-check}

Choose [Rules to Check](ctl:RulesToCheck) to see the rule sets of the drawing. A ticked rule set is checked. Untick one to leave it out; its issues leave the list and come back if you tick it again.

Choose [Import Rules From](ctl:RulesImportFrom) to put the Flowchart Rule Set or the DiaCraft Rule Set into the drawing, or every rule set of another open drawing. A rule set that the drawing already holds under the same name is replaced, so importing twice leaves one.

## What a file keeps {#files}

A `.vsdx` file may carry rule sets that DiaCraft cannot run, such as the BPMN 2.0 rule set or a company's own. They are kept as they are, listed in Rules to Check and saved again with the file, and the check leaves their issues in place. DiaCraft runs a rule when every function in its expressions is one it knows.

Saving as a `.vsdx` drawing writes the rule sets, the issues and when the drawing was last checked into the file. A DiaCraft drawing and an OpenDocument drawing keep them too.

## What is not available yet {#not-yet}

The check does not look for missing alt text. For that, see [Check a drawing's accessibility](topic:accessibility-check). It also does not offer a fix that glues a connector or moves a shape for you.
