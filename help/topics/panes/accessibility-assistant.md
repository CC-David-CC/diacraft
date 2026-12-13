---
id: accessibility-assistant
title: The Accessibility Assistant pane
summary: The Accessibility Assistant lists what would make a drawing hard to follow with a screen reader, says why each matters, and opens the place that fixes it.
keywords: accessibility, accessibility assistant, check accessibility, screen reader, alt text, missing alt text, page name, hyperlink description, errors, warnings, recheck, fix, review
description: Use DiaCraft's Accessibility Assistant to find shapes and pages with no alt text, default page names and bare links, and open the place that fixes each one.
---
A person who uses a screen reader hears your drawing instead of seeing it. The Accessibility Assistant finds what would leave them guessing, such as a shape with no alt text, and takes you to the place that puts it right.

## Open the pane {#open}

On the Review tab, choose [Check Accessibility](ctl:AccessibilityChecker). The pane opens with the other panes at the right of the drawing area: see [Open and arrange the task panes](topic:task-panes).

## What it checks {#rules}

| Finding | Kind | Why it matters |
|---|---|---|
| Missing alt text on a shape | Error | A screen reader says a shape's alt text in place of the shape |
| Missing alt text on a page | Error | A screen reader says a page's alt text when it reaches the page |
| Alt text that is a file name or a web address | Error | It says nothing about what is shown |
| Page with a default name | Warning | A name such as Page-1 does not say what the page holds |
| Hyperlink with no description | Warning | A link that shows only its address tells a reader nothing about where it leads |

At the top, a line counts the errors and warnings, such as *4 errors, 1 warning*. The findings stand under **Errors** and **Warnings**, which you can fold, each finding with a count and, under it, the shapes and pages it concerns, such as *Rectangle (Page-1)*. When the check finds nothing, the pane says so.

Background pages are left out of the check, since their shapes show on the pages that use them. A line names each one left out.

## Fix a finding {#fix}

1. Click an item. DiaCraft shows its page and selects its shape.
2. Read **Additional Information**: why the finding matters and how to put it right.
3. Choose the fix the pane offers:
  - **Add Alt Text** opens the Alt Text tab of the Format Shape pane for a shape, or of Page Setup for a page. See [Format shapes in the Format Shape pane](topic:format-shape#alt-text).
  - **Rename Page** opens Page Setup on Page Properties, where you type the page's name.
  - **Edit Hyperlink** opens the Hyperlinks dialog, where you give the link a description. See [Add hyperlinks to shapes](topic:add-hyperlinks).

The pane only finds and points: nothing in it changes the drawing. The fixes are made in the places they open, each a step that [Undo](cmd:edit.undo) takes back.

## When it checks {#when}

The pane checks the drawing when it opens, again after each change to the drawing, and when you choose **Recheck**. A line under the button says how many pages and shapes it checked.

On a very large drawing, the check stops after many findings or many shapes. The pane then says the list is cut, and it does not check again by itself after each change: choose **Recheck** when you want a new check. The pane lists at most 200 items under a finding.
