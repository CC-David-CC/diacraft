---
id: accessibility-check
title: Check a drawing's accessibility
summary: Find the shapes and pages a screen reader cannot describe, give them alt text, and fix the page names and links the Accessibility Assistant points out.
keywords: accessibility, accessible, check accessibility, accessibility checker, alt text, alternative text, screen reader, title, description, errors, warnings, recheck, page name, hyperlink, a11y
description: Find the shapes and pages a screen reader cannot describe, give them alt text, and fix the page names and links that the Accessibility Assistant points out.
---
A person who uses a screen reader hears a drawing through its alternative text: a title and a description for each shape and page. DiaCraft can check a drawing for what is missing and take you to each place to put it right.

## Run the check {#check}

On the Review tab, choose [Check Accessibility](ctl:AccessibilityChecker). The **Accessibility Assistant** pane opens at the right of the drawing area, with a summary and the findings in two groups, **Errors** and **Warnings**, each by rule.

The pane checks again after each change you make. **Recheck** checks the whole drawing again at once.

## What the check looks for {#rules}

| Finding | Kind |
|---|---|
| A shape with no alt text | Error |
| A page with no alt text | Error |
| Alt text that is only a file name or a web address | Error |
| A page that keeps its default name, such as Page-1 | Warning |
| A link whose description is empty or only repeats the address | Warning |

The check looks at every foreground page, in order, and at the shapes at the top of each page. A group answers for its members. Connectors, guides and shapes on hidden layers are left out.

## Fix a finding {#fix}

Choose an item of the pane: its page comes into view and its shape is selected. The item's own button opens the place that puts it right:

- **Add Alt Text** opens the Format Shape pane on its **Alt Text** tab, or Page Setup on its **Alt Text** tab for a page.
- **Rename Page** opens Page Setup on its **Page Properties** tab, where you give the page a name that says what it shows.
- **Edit Hyperlink** opens the Hyperlinks dialog, where you give the link a description.

## Give a shape alt text {#alt-text}

1. Select the shape, or several shapes.
2. Right-click and choose **Edit Alt Text...**, or open the Format Shape pane and its **Alt Text** tab.
3. Type a short **Title** and, if it helps, a longer **Description**. Each takes up to 255 characters.

The text is kept when you press [Enter](key:Enter) in the Title box or leave the box. [Esc](key:Escape) puts the old text back. **Clear Alt Text** empties both boxes. A shape dropped from a stencil may show its master's text in grey: that is the text it has until you type its own, and **Use master's title** or **Use master's description** brings the master's back.

A page's alt text is on the **Alt Text** tab of Page Setup.

## Where alt text goes {#exports}

Alt text is saved with the drawing. An SVG export writes each shape's title and description into the picture, where a screen reader finds them.

## What is not available yet {#not-yet}

The check does not look at the contrast of text, the reading order of shapes, or two shapes with the same alt text. A master's alt text cannot be changed in the window yet.
