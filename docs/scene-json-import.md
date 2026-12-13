# Scene JSON import

Open a supported scene or saved clipboard JSON file as a new editable drawing. The drawing chooser includes `.excalidraw` and `.json`; recognition uses content, including when another filename is used. The source is never a save baseline. Save As defaults to `.diacraft`.

Scenes and clipboard envelopes are recognised by their content, the clipboard type the source editor's programming interface writes (`excalidraw-api/clipboard`) included, and the version is not read, as the source editor does not read it: a scene of any version, or with none, opens. System clipboard paste into the existing document, libraries, compressed payloads, wrapped JSON strings and scene-bearing pictures are outside this importer.

## Mapping

| Source content | Editable result and limits |
|---|---|
| Rectangles, ellipses, diamonds | Native geometry and ShapeSheet cells; saved position and rotation preserved; page fitting includes stroke width. An ellipse with an `arc` of less than a whole turn is the wedge between its centre and the arc, its angles read as seen from the centre; an `arc` that cannot be read leaves the whole ellipse and is counted |
| Rounded corners | A rectangle or diamond with a `roundness` object gets `Rounding` of the editor's radius: types 1 and 2 take a quarter of the shorter side (a diamond's half width), type 3 its `value` or 32 px, or a quarter of a side too short for it. DiaCraft draws circular arcs where the editor draws curves, counted. An older file's `strokeSharpness` `round`, with no `roundness` object, is read as type 1 on rectangles, pictures and embeds and type 2 otherwise |
| Text | Editable Unicode text, alignment, line height and saved line breaks. A text with no font family gets family 5 (Excalifont), and one with no line height gets its family's own (1.15 for families 2, 7 and 9, 1.2 for family 3, 1.25 otherwise). An older text's `font` (such as `20px Virgil`) gives its size and family, in place of `fontSize` and `fontFamily`; one that cannot be read is counted. Unavailable fonts use the normal fallback |
| Appearance | Solid colours in every CSS form (`#rgb`, `#rgba`, `#rrggbb`, `#rrggbbaa`, colour names, `rgb()`, `rgba()`, `hsl()`, `hsla()`); a colour's alpha multiplies the element's opacity and an alpha of 0 is transparent; an unreadable colour takes the default and is counted. A stroke with no colour is `#1e1e1e`, and one with no width, or width 0, is 2 px. Dash patterns are kept, and a dashed or dotted line is 0.5 px wider than its stroke width, as the editor draws it; sketch marks use clean geometry (counted for every element whose roughness is above 0, which it is when left out) and patterned fills use a solid background colour |
| Groups | Consistent contiguous memberships become native groups; conflicting or interleaved memberships flatten to preserve drawing order |
| Lines and arrows | Saved path points become native fixed paths and native line ends, the old `crowfoot_*` names included; a `bar` end is counted as approximate, since the native crossbar sits a little back from the end; curves use straight segments through the saved points |
| Bindings | Only an arrow's bindings attach, as in the source editor; a line's are ignored. Supported targets receive native connection points at the saved endpoint, including points outside their outline; missing or unsuitable targets leave free ends |
| Bound text | One editable label peer follows its owner (a rectangle, ellipse, diamond or arrow, never a line) through native geometry formulas, including shared moves, rotation and ungrouping; along an arrow the label's own `labelPosition` places it. A text with no `containerId` that one of those shapes lists is that shape's label (the first to list it). Orphan or degenerate-route labels stay free text |
| Freehand and closed line polygons | Editable vector paths with resize formulas and round caps, as wide as the editor draws a stroke: 4.25 times its stroke width, or 1.4 times for a constant-width one; pen taps become editable dots of that diameter using the stroke colour and opacity; pressure and smoothing use a clean fixed-width approximation. A line or stroke of three points or more with a fill colour, ending within 8 px of its start, is closed and filled |
| Embedded PNG and JPEG pictures | Bounded validated pixels, original encoded media and shared media objects; placement, rotation and flips remain editable |
| Crops and picture opacity | Crops show the whole embedded picture in its saved frame; separate picture opacity is not applied, while embedded pixel alpha survives |
| Frames | Editable named boundary shapes drawn in the editor's fixed frame style (`#BBBBBB`, 2 px, no fill), whatever their own stroke fields say; a frame with no name reads "Frame" and a magic frame "AI Frame". Safe contiguous memberships group, while nested, conflicting or interleaved memberships stay separate |
| Frame clipping | Approximated: all source content remains visible, including outside children and crossing arrows. The name uses native shape text rather than an external frame heading |
| Page colour | A native background page behind the drawing, in any CSS form and with the colour's alpha, following page size with an independent background for a duplicated page; white makes none; transparent colour uses the normal paper/export settings and is reported |
| Sticky notes | A filled rectangle, counted as approximated; its label is a text of its own and stays free text (tying it to the note is later work) |
| Embeds | `iframe` and `embeddable` elements are inert editable boxes retaining the type and available display text; no HTML or embedded program executes |
| Unknown elements | An element of a type the source editor does not know is left out, as the editor leaves it out, and counted. The old name `draw` is read as a line; the editor's selection helper is ignored |
| Damaged or unusual input | Opened as the source editor opens it, each repair counted on the card: no `elements` is an empty drawing; a missing or repeated element id gets a new id that no other element of the file has (a reference to a repeated id means the first element); a missing position or size is 0; a negative size is turned positive; a line or arrow with fewer than two points gets two default points and a freehand stroke with none is left out; a label position is held within 0 to 1; a text listed by two shapes keeps the owner it names. A file is refused only when it is not JSON or not an object, has `elements` that is not a list, or passes a budget below |
| Links and locks | Supported HTTP, HTTPS and mail links remain ordinary hyperlinks; unsafe schemes are dropped. Locked shapes get every lock, selection included, as a locked draw.io shape does |

The import card and command results count approximations and include bounded escaped examples. Bindings use native editing rules, including the existing fixed-path endpoint-following rules; movement, font metrics, label rotation and line-end dimensions may differ from the source editor. No new router runs during import. Source camera, tool, selection, collaboration and preference state are not imported.

## Limits and safety

Inputs are treated as hostile. Admission limits include 64 MiB input, 100,000 elements, 20,000 points per element, one million total points, 64 levels of JSON/group nesting, 1 MiB in each text field of an element (its text, original text, link and name) and 256-byte IDs. Embedded images have individual and total byte/pixel caps. The reader additionally charges temporary memory, native cells, media and deterministic work; an input below one individual cap may still exceed a combined cap. Callers can lower limits. Work and live-memory grants are checked before allocation; temporary buffers and map comparisons are conservatively priced. Source identity comparisons are charged before insertion, and the remaining index work is reserved before media reference tables are constructed. Visible element bounds are computed once and shared by group planning; `bounds_points` counts their point visits. JPEG admission also prices padded coefficient planes, row buffers, metadata and repeated scans before decoding. Unused PNG text and colour-profile metadata are not decoded. Decoder scratch is charged even for tiny pictures, and reused media is charged once. These combined allowances can refuse a drawing whose individual fields are below their caps.

Only referenced embedded PNG/JPEG data URLs are decoded. Remote image addresses, unsupported codecs and damaged images produce reported placeholders; resource exhaustion refuses the whole import. Reader and engine finish admission happen before replacing the current document. A refused open keeps the existing drawing and history.

## Commands and verification

Use `file.open` through the UI, engine registry or MCP. Command-line `convert` supports native, VSDX and OpenDocument drawing output; `export` supports PNG, SVG and PDF. The source has no writable baseline, and Save directs the person to Save As. Explicit Save As follows the selected destination and format: scene extensions cannot be written, but an input named with a writable extension can be replaced if selected explicitly.

[Verification evidence](scene-json-import-evidence.md) records generated cases, commands, measured results and remaining acceptance work. Frame clipping, binding movement and appearance limitations require maintainer acceptance before using this feature as issue-closure evidence. Production availability does not imply that a containing build has been deployed.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-12 | minor | A new element id is never the id of another element of the file, and its repair is counted only for an element that is drawn; the 1 MiB text cap is for each text field |
| 2026-12-10 | minor | Read older files' `strokeSharpness` and `font`, count the sketch look when `roughness` is left out, draw part ellipses as wedges, draw dashed and dotted lines 0.5 px wider, count `bar` ends and attach a label its owner lists |
| 2026-12-10 | minor | Open scenes closer to how the source editor draws them: every CSS colour and its alpha, the 2 px and `#1e1e1e` defaults, each font's line height and the default font, labels on arrows only, only arrows attaching, freehand width and closed filled loops, frames in the fixed grey style, rounded corners, the old crow's-foot names and the programming interface's clipboard |
| 2026-12-09 | minor | Owner rulings: damaged scenes open with each repair counted, unknown element types are dropped, sticky notes are rectangles and locked shapes get every lock; an `.odg` target takes a coloured page, as the OpenDocument writer now writes background pages |
| 2026-12-07 | minor | Document reviewed scene editing and decoder resource safety |
| 2026-12-07 | minor | Clarify reviewed scene import behaviour and limitations |
| 2026-12-06 | minor | Clarify editable pen taps, early index funding and shared charged bounds |
| 2026-12-06 | major | Document native scene mappings and explicit approximation boundaries |
