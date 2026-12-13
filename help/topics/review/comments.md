---
id: comments
title: Add and review comments
summary: Comment on a shape or a page, reply, edit and delete comments in the Comments pane, step from one to the next, and show or hide the markers.
keywords: comments, comment, review, note, reply, thread, markup, show markup, reveal tags, markers, filter by, next comment, previous comment, author, initials, commenting as, delete comment, edit comment, feedback
description: Leave a comment on a shape or a page, reply to it, edit or delete it in the Comments pane, step through the comments and show or hide their markers.
---
A comment is a note about a shape or a page: a question for a colleague, a reminder, a change to make. It stays with its shape when the shape moves. Comments are saved with the drawing, but they are never printed, and an exported picture leaves them out.

## Add a comment {#add}

1. Select the shape the comment is about, or select nothing to comment on the page.
2. On the Review tab, choose [New Comment](ctl:ReviewNewComment). The shape's right-click menu has **Add Comment** too.
3. The Comments pane opens with a box for the comment. Type it and choose **Post**.

A marker appears at the top right of the shape, or of the page. Posting is one step, so [Ctrl+Z](key:Cmd+Z) takes it back. [Esc](key:Escape) or **Cancel** leaves the box and posts nothing.

## The Comments pane {#pane}

[Comments Pane](ctl:CommentsPaneSplitButton) opens and closes the pane. The **Comments** button at the right of the title bar does the same and shows how many comments the drawing holds.

The arrow under the button opens a menu of two items. [Comments Pane](ctl:CommentingPane) opens and closes the pane, as the button does, and has a tick while the pane is open. [Reveal Tags](ctl:ShowTags) shows or hides the markers on the page: it has a tick while they show, and adding a comment shows them.

The pane lists the comments as cards, each headed by the start of its shape's text, or **Page** for a comment on the page, with the author, the date, the text and the replies under it. A card says *(edited)* after a comment that was changed. The cards run page by page, and on each page the comments on the page itself come before those on its shapes. At the top:

- **Filter by**: a list that shows your choice.
  - **All**, chosen at first, lists every comment of the drawing.
  - **Page** lists the comments of the page on view.
  - **Recent** lists every comment and shows you the page of the newest one.
  - **Collapsed** lists the collapsed comments. At present no comment counts as collapsed, so this list is empty.
  - **Expanded** lists the comments that are not collapsed: every one.
  - After these comes the name of each person who commented. Choose a name to list the comments and replies that person wrote.
- **Show Markup**: shows or hides the markers on the page.
- **New Comment**, **Previous** and **Next**, which add a comment and go to the comment before or after.

Click a card's head, or a marker on the page, to go to the comment: its page comes into view and its shape is selected.

The card you chose shows its comment in a box, so you can change it right there, then **Save** or **Cancel**. **Expand Comment** shows the comment as text, in full, and **Collapse Comment** brings the box back.

## Reply, edit and delete {#reply}

- **Reply** under a card opens a box for an answer. A reply joins the comment's thread.
- **Edit** opens the comment's text to change it.
- The **X** on a card deletes the comment with its replies. A reply alone goes alone.

Each is one step. A shape you delete takes its comments with it, and undoing the delete brings them back.

## Go from one comment to the next {#step}

**Previous** and **Next** at the top of the pane go to the comment before or after the one open. They go through the threads page by page, in the order of the pages, and from the last back to the first.

## Your name {#author}

The pane says **Commenting as** with the name and initials that new comments are given: **Author** and **A** until you change them. Choose **Change**, type a name and initials, and choose OK. The name is yours for this session and is not stored in the drawing until you comment.

## In saved files {#files}

A `.diacraft` drawing keeps every comment and reply. VSDX and OpenDocument drawings keep the comments too. VSDX has no replies of its own, so DiaCraft adds a note of which comment each reply answers, and another program may show a thread's comments one after another.

## What is not available yet {#not-yet}

Marking a comment as done is not available yet.
