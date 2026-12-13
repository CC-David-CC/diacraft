---
id: open-scene-json
title: Open a scene JSON drawing
summary: Open a scene JSON file as an editable drawing, read its import notes and save a DiaCraft file.
keywords: scene, json, open, import, drawing, clipboard
site: no
---
A supported scene JSON file opens as a new drawing on the desktop or in the browser. Its rectangles, ellipses, diamonds and text become editable shapes. The file you open stays as it was. A saved clipboard payload uses the same opening command; pasting a payload into an existing drawing is not available yet.

## Open the file

1. Choose [Open](cmd:file.open) from the File view.
2. On the desktop, choose Scene JSON drawings (`.excalidraw` and `.json`), or All files for another name. In the browser, choose Drawings, stencils and templates; some browser choosers show no named filter.
3. Read the card over the drawing. It lists appearances that were approximated or left out, with counts.

The scene's positions and rotations set the drawing's layout. Camera zoom and scroll settings do not change it. Text remains editable, but its font may be replaced when that font is unavailable. Sketch lines use clean geometry and patterned fills use a solid background colour. Colours keep their transparency, a line with no width given is two pixels wide, and dashed and dotted lines are half a pixel wider than their width. Rounded rectangles and diamonds keep rounded corners, drawn as circular arcs. An ellipse cut to a slice opens as that slice. Files from older versions of the editor keep their rounded corners, fonts and text sizes.

Embedded elements appear as labelled rectangles, and a sticky note appears as a filled rectangle whose label stays a separate text. An element of a type DiaCraft does not know is left out and counted. A damaged or unusual file opens the way the editor that made it opens it: a scene with no elements is an empty drawing, an element with a missing or repeated id gets a new one, a missing position or size is 0, a negative size is turned positive, a line with fewer than two points gets two, and the card counts each repair. Locked shapes cannot be selected or edited. Contiguous groups with consistent membership stay grouped. Conflicting or interleaved groups are left ungrouped to preserve drawing order, and the card reports them. Lines and arrows keep their saved path points. Curved routes use straight segments. Only the ends of arrows attach to shapes. Supported targets use native connection points so attached ends follow edits; binding movement may differ, and missing targets leave free ends. The card reports these approximations. Bound text stays editable and follows its rectangle, ellipse, diamond or arrow through native formulas. Unresolved labels remain free text; the card reports layout differences. Freehand strokes and closed line polygons become editable vector paths. A stroke or line with a fill colour that ends near its start is closed and filled. A freehand stroke is as thick as the editor draws it, but its smoothing and pressure use one fixed width, reported in the card. Embedded PNG and JPEG pictures keep their placement and flips. Reused pictures share their embedded data. Cropped pictures are shown whole, and missing or unsupported pictures use editable placeholders. Remote addresses are never fetched. Frames become editable named boundaries with a thin grey outline, named Frame or AI Frame when the scene gives no name. Contiguous members with no conflicting groups move together; other memberships stay separate to preserve drawing order. Frame clipping is approximated: all outside content remains visible. Page colours use a background page. A duplicated page keeps its colour when either page is resized. Transparent backgrounds use normal paper/export settings. Picture opacity beyond its embedded alpha is reported as an approximation.

## Save the drawing

Choose [Save As](cmd:file.save_as) to give the new drawing a file. The default is `.diacraft`. The imported source has no save baseline and is never written by Save. A refused import keeps your current drawing, its changes and its undo history.

## Use the command line

Use `diacraft-cli convert scene.json --out drawing.diacraft` to write a native drawing. A `.vsdx` target also works. Use `diacraft-cli export scene.json --out page.svg` for a picture; PNG and PDF are available too. The result keeps the import notes so you can review approximations before using the output.

## Revision

| Date | Change |
|---|---|
| 2026-12-10 | Describe dashed line widths, ellipse slices and older files' corners and fonts. |
| 2026-12-10 | Describe colours, line widths, rounded corners, closed and filled strokes, frame outlines and that only arrows attach; remove a stale sentence on locked shapes. |
| 2026-12-09 | Describe repairs of damaged scenes, dropped unknown elements, sticky notes and locked shapes; an `.odg` target takes a coloured page too. |
| 2026-12-07 | Describe independent colours on duplicated pages. |
| 2026-12-07 | Clarify desktop/browser file filters and coloured-background conversion limits. |
| 2026-12-06 | Describe opening scene JSON as a new drawing. |
