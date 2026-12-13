---
id: locked-shapes
title: Shapes locked against changes
summary: A shape can be locked against sizing, turning, deleting, selecting, formatting or changes to its data or group. DiaCraft leaves it as it is and says why.
keywords: lock, locked, protection, protected, cannot delete, cannot resize, cannot select, cannot format, will not flip, LockWidth, LockHeight, LockAspect, LockRotate, LockDelete, LockSelect, LockFormat, LockGroup, ungroup, begin point, end point, shape data, group formatting
site: no
---
A drawing or a stencil can lock a shape against some changes. Each lock stops one kind of change. When you change several shapes and one of them is locked, the other shapes change and the locked shape stays as it is. The status bar names the locked shape and says why, for example "Rectangle.1 is locked against deletion, so it was not deleted". When every shape is locked, nothing changes and there is no step to undo: DiaCraft refuses the change and the status bar says why. A program that asks for it gets an error. A cut is different, as it still copies the locked shapes.

The locks stop changes that you make with the drawing window, the ribbon, the panes and a program that drives DiaCraft. They do not stop a change that you type in the ShapeSheet. Locks against moving are in [Shapes locked against moving](topic:shapes-that-do-not-move).

## Size {#size}

- A shape locked in width keeps its width when you drag its handles or type a size in Size & Position. Its height changes.
- A shape locked in height keeps its height. Its width changes.
- A shape locked in proportion grows and shrinks by the same amount in both directions. When you drag one side, the other direction follows.
- A shape locked in width and height, or in one of them and in proportion, keeps its size.

While you drag a handle, the outline shows the size the shape will have: a side that a lock keeps stays where it is, and a shape locked in proportion grows by the same amount in both directions. The status bar gives the same size.

When you select several shapes, the handles of the box around them stretch all of them, and each shape shows how it will end up: a locked side stays, and a shape locked in width and height stays where it is. When every shape in the box is locked in that way, the handles of the box take no press.

A handle that a lock leaves nothing to change takes no press. A press there goes to what lies under it, so a drag from it usually moves the shape. Of a shape locked in height these are the top and bottom handles, and of a shape locked in width the left and right ones. A corner handle still changes the side that is free.

## Turn and flip {#turn}

A shape locked against turning does not turn and does not flip. When you flip several shapes, the locked shape stays where it is and the other shapes flip around the middle of all of them.

A shape locked against turning has no rotation handle. A press where the handle would be goes to what lies there: another shape, or the empty page. When you select several shapes, the box around them keeps its rotation handle while one of them can turn, and has none when all of them are locked.

## Line ends {#ends}

A line or a connector can lock its begin point, its end point or both. A locked end stays where it is when you drag it, and when you type its place or the length of the line in Size & Position. A line locked in width keeps its length and its direction, so neither end moves. A locked end that is glued to a shape still follows the shape.

## Delete and cut {#delete}

A shape locked against deletion stays when you press [Delete](key:Delete) or cut it, and there is no step to undo. A cut still copies it, so you can paste a copy. When you delete or cut a whole group, all its parts go with it, also the locked parts. A part that you select inside the group and delete by itself stays. When you delete several shapes, the shapes that are not locked go, and the status bar names the locked shapes that stayed. [Undo](cmd:edit.undo) gives back what a delete or a cut took, and selects again what was selected before it.

When you delete or cut a container, its frame and the shapes in it that are not locked go, in one step that you can undo. The locked shapes stay on the page, out of any container, and the status bar names them. A cut still copies the whole container, so a paste gives it back with copies of all its shapes. When you delete or cut a list, such as the lanes of a cross-functional flowchart, that has a locked lane, the list and its locked lanes stay and the other lanes go, in one step that you can undo. The status bar names the list and the locked lanes. A locked shape can also stand in a lane that is not locked. When no lane is locked and another lane holds no locked shape, deleting or cutting the list of lanes removes all the lanes, and the list, the frame, the phases and the locked shape stay. Otherwise a list with a locked shape inside one of its parts stays whole, for example when another lane is locked, when every lane holds a locked shape, or when the locked shape is inside a container in the lane. When you delete or cut the frame of a cross-functional flowchart, or select everything and delete or cut it, the whole flowchart goes but the locked shapes. The locked lanes, the locked phases and the locked shapes in the lanes stay on the page, and the status bar names them. When you delete or cut the frame alone, a locked lane keeps all the shapes it holds, also a container with its shapes, and nothing is selected after. When you select everything, a locked lane keeps only its locked shapes, and what stays is selected. Other flowcharts and shapes on the page follow their own rules, and Lock Container on the frame changes nothing here. In some unusual cases the frame and the list of lanes stay too, with what is locked: a flowchart with one lane that has a locked shape in it, a locked shape inside a container in a lane that is not locked, a locked lane that holds a line, a locked phase together with a locked shape in a lane that is not locked, a locked shape that the frame holds outside its lanes together with a locked shape in a lane that is not locked, every lane locked while a phase is locked too, or Lock Container or a locked layer on the list of lanes or a locked layer on the frame. Select All also keeps them when every lane is locked, or when a lane holds a container or a line. Another container that holds a list with a locked item goes with the list and its free items, and the locked items stay. When the container stands round a classifier such as a UML Class and all its members, and one member is locked, that member is selected after. When you select only the frame and the list of lanes, one lane is locked and no lane holds a shape, everything goes but the locked lane, and nothing is selected after. With the frame and a list selected in any other case, the frame, the list of lanes and what is locked stay. When you delete or cut the list of lanes of a flowchart and neither a lane nor a shape in it is locked, the whole flowchart goes. The frame stays when it or a phase is locked or on a locked layer, when it holds a shape outside its lanes, and when it is a pool.

When you delete or cut the frame of a BPMN pool by itself, the pool goes even when something in it is locked. A locked lane stays on the page with all the shapes it holds, and so does a lane that holds a locked shape. The other lanes go, and nothing is selected after. A pool with something locked in it stays whole only when Lock Container or a locked layer is on its frame or on its list of lanes.

A container or a list can be locked against deletion. When you delete or cut it, it stays, but the shapes in it that are not locked go, in one step that you can undo. In the list of lanes of a cross-functional flowchart, a locked lane keeps all the shapes it holds. The status bar names the container that stayed. A cut still copies the container with all the shapes in it. A container that is also locked with Lock Container keeps all its shapes. The frame of a cross-functional flowchart is always locked this way, but its lock holds none of the flowchart's own shapes ([Containers](topic:containers#members)).

## Select {#select}

A shape can be locked against selection. This lock works only when the drawing protects its shapes, which the drawing's file sets. Then a click, a drag around shapes and Select All pass over the locked shape.

## Format {#format}

A shape locked against formatting keeps its fill, line, shadow and other effects, gradient, Quick Style and text format. Format Painter does not paint it. You can still type a format in the ShapeSheet.

A part of a group can be locked against formatting from its group. When you format the group, that part keeps its look. You can still format the part when you select it by itself.

## Shape Data {#data}

A shape locked against changes to its Shape Data fields keeps its fields: you cannot add, remove or redefine them. You can still type a value into a field in the Shape Data window.

A shape locked this way also stops [shape data sets](topic:shape-data-sets#protected): Apply to it, or Delete of a set it has, is refused as a whole and a message says so.

## Groups {#groups}

A group can be locked against changes to its parts. You cannot ungroup it, add a shape to it or take one out, delete or cut one of its parts, or group some of its parts by themselves. You can still delete the whole group.
