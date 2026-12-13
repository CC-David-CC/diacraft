# Scene JSON import evidence

This record concerns original generated inputs and the feature branch. It does not claim production deployment, issue closure or acceptance of the disclosed visual approximations. Supplied exports are not committed, uploaded or used as provenance. The reference application was not taken apart; compatibility assumptions come from public material and our own tests. The files DiaCraft writes are being tested by opening them in the reference app, LibreOffice Draw and draw.io; behavior in those applications remains unverified here.

## Verified behavior

| Area | Evidence |
|---|---|
| Recognition and admission | Reader tests cover scene/clipboard envelopes, property order, damaged recognized input, repeated identities (renamed and counted), any version, a missing or `null` `elements`, and lowered budgets |
| Native geometry and text | Original rectangles, ellipses, diamonds, Unicode text, style cells, native resize formulas and evaluator stability |
| Opening lifecycle | Engine tests: clean imported document, no source baseline, Save As, source bytes unchanged, refusal preserves previous snapshot/history |
| CLI and MCP | Direct export/conversion and the shared import-report DTO; old result fields and draw.io behavior retained |
| Grouping | Nested group pose, move/undo/redo/native reopen/ungroup, interleaved flattening and cyclic/conflicting membership |
| Paths and bindings | Later/exact target resolution, both public binding record forms, native Connect rows, unsupported/deleted/degenerate target refusal, preserved initial waypoints, cross-group frames |
| Editing attached ends | Native target move/rotate/resize/group/undo/redo/save/reopen; endpoint matches native connection-point geometry |
| Labels | One editable text peer, owner resolution, stale reverse references, a text two shapes list kept with the owner it names, route travel/closest tie/offset, native retext/move/group/undo/reopen |
| Freehand | Editable vector geometry, closed polygon fill, native resize/save/reopen, pressure notes, 20,000-point acceptance and 20,001-point refusal |
| Pictures | Original generated PNG and handwritten minimal JPEG; 2,000 references share one Arc; native/VSDX/ODG bytes survive reopen; exported central pixels match the original colour |
| Pixel refusal | A tiny payload claiming 100,000 × 100,000 pixels is refused before a pixel-buffer charge/allocation, with reader peak under 1 MB |
| Arithmetic proof | Kani 0.68.0, `cargo kani -p diacraft-scenejson --harness base64_allocation_bound_never_wraps`: one harness, all 47 checks successful |
| Picture sharing memory | Linux child-process resource accounting: 2,000 references peak at 45,104 KiB RSS; no nextest heavy-test exception needed |

Frame tests and isolated Chromium/Firefox screenshots verify a named boundary, an outside teal child, an unclipped crossing red arrow, the stored page colour and one import card. The changed WASM module was 20,822,066 bytes in three parts. Targeted engine/UI scene tests after these changes: 18 passed. Reader tests after frame implementation: 71 passed. Targeted engine results before frame changes: 11 passed, including image writers and pixel export; prior group/lift/route-label regressions: 68 passed; connector/connection-point regressions: 195 passed. Final branch checks below supersede these intermediate counts.

## Runtime evidence before the complete feature

A Task 6 release native build opened an original basic scene through the loopback control channel, displayed one import card, refused a plain Save and wrote a native Save As without changing the source hash. Its screenshot was inspected. Chromium 158.0.8127.88 and Firefox 161.0 opened the same original scene through real browser file-host drop events in a changed local WASM build; both screenshots were inspected. These were basic opening checks, not acceptance of later relationships/media/frames.

Native scripts use `DIACRAFT_NO_PREFS=1`, `DIACRAFT_NO_SPLASH=1` and explicitly scoped automation roots. Browser sessions use temporary isolated profiles. Screenshots and generated files remain scratch artifacts rather than published assets.

## Complete-scene acceptance

The original `diacraft_testkit::scenejson::mixed` recipe contains 20 source elements: two bound nodes, five text elements including Unicode labels, nested and deliberately flattened groups, freehand, two references to one PNG and one JPEG, a frame, an outside member and a crossing arrow. The engine acceptance test asserts 23 foreground shapes including three native groups, 16 foreground roots, five text shapes, three pictures, two Connect rows and one background page. It checks the same counts after a native save/reopen and confirms source bytes are unchanged.

The expected report classes have the `scenejson_` prefix; their suffixes and counts are two `binding_approximated`, three `label_approximated`, four `font_substituted` and one each of `group_flattened`, `frame_clipping_approximated`, `freehand_approximated`, `pressure_approximated`, `fill_approximated` and `sketch_approximated`. Differences are clean sketch geometry, solid patterned fills, native font/line-end metrics, native endpoint/label movement and visible outside-frame contents. Separate tests cover whole-picture crop and picture-opacity approximations.

A Linux release native build passed opening, selection-independent command move/resize/rotate/retext/group move, undo/redo, native save/reopen, PNG/SVG/PDF export, refusal beside an unsaved sentinel, unchanged source hash and zero engine/UI panic counters. The import card and edited drawing were inspected in light and dark native UI. Dark mode used the existing `window.theme` command without preferences enabled.

The changed local WASM build was exercised in Chromium 158.0.8127.88 and Firefox 161.0 on Linux with isolated profiles and built-in fonts, without `CRAFT_FONTS_DIR`. Both passed real file-host drop and chooser import, one approximation card, pointer selection/move/resize, Unicode retext, undo/redo, unsaved-change cancellation, native download/reopen, attached endpoint/label movement after reopen and PNG/SVG/PDF downloads. Malformed input and a 67,108,865-byte input were refused with the edited drawing still visible; a valid empty scene opened a blank page. A zero-byte file was separately refused in Firefox while the drawing remained open. Download signatures and SVG XML were checked, and exported PNGs were inspected. The native downloads were 13,645 bytes in Chromium and 13,489 bytes in Firefox, reflecting different edits. Local storage was empty before and after browser acceptance.

The chooser check uses the browser's file-input path. Chromium's File System Access functions were disabled in its isolated profile to exercise that fallback; the operating-system File System Access picker was not driven. Firefox naturally uses the fallback. Both browser app views remained at the existing default light theme even with Firefox's OS dark preference; dark browser rendering remains unverified, with native dark UI evidence recorded separately. No browser-private app state was used to execute commands.

The preview package is version 0.2.5, built from the working source subsequently committed as `b84783b` plus the final acceptance test and documentation. Its WASM module is 20,829,655 bytes in three parts, under the 21 MiB budget. The build label can show the preceding commit because implementation was uncommitted when compilation started. This is local build evidence, not a deployed commit claim. `cargo xtask web-dpr dist/app` passed all six scenarios, including DPR 1, 1.5, 2 and 3, phone DPR 3 and resizing.

Frame clipping and frame/group coupling are explicitly graded approximations. Maintainer acceptance remains necessary before treating them as closure evidence.

## Final checks

The final reader suite has 94 passing tests, including public-record compatibility, escaped and duplicate consumed fields, exact/later/deleted identity cases, zero-axis paths, preallocation refusal, lowered work/live budgets, deterministic counts and retained-model pricing. Targeted engine scene tests passed 13/13, followed by the additional mixed-scene acceptance test. Earlier connector/connection-point and grouping/lift/label regression sets passed 195 and 68 tests respectively. `cargo +1.95.0 check -p diacraft-scenejson --locked --offline` passed at the declared minimum Rust version. A huge-pixel refusal also passed under a 300,000 KiB virtual-memory child limit.

`cargo xtask fuzz-check` passed all 12 crates and 28 targets. The two new targets were built with nightly-2026-08-21, AddressSanitizer and coverage instrumentation. Each final run exited successfully after 601 seconds with `-max_total_time=600 -timeout=10 -rss_limit_mb=2048 -max_len=4096 -len_control=0`: `scenejson_read` completed 968,741 runs (seed 270027, 480 MiB reported RSS); `scenejson_relationships` completed 19,260 runs (seed 270028, 503 MiB RSS). No crash, hang or timeout artifact was produced. Original generated recipe seeds and mutation corpus stayed outside tracked assets.

`cargo xtask kani` proved 320 harnesses in 18 crates with Kani 0.68.0. All four reader harnesses passed: Base64 allocation bounds, atomic work/live grants, finite bounded coordinate mapping and file-table lookup/comparison charges. No proof was skipped in that full proof run.

`cargo build --workspace --locked`, `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, the release native build and `cargo xtask site --web` passed. Full `cargo xtask ci` passed all 16 steps with zero skipped steps: 19,890 nextest tests passed (448 excluded/ignored tests skipped), doctests passed, and assets, brands, docs, help, site, dependency policy, licence freshness, parity, layers and WASM Clippy passed. Kani code generation was included; the separate full proof run is recorded above. The final independent branch review follows this implementation gate and is recorded separately below. The earlier interrupted CI attempt had no final result; only the successful complete retry supplies this evidence.

## Independent branch review and corrections

A fresh read-only branch review on `062bcb2..072a2c8` found five important issues. Each was reproduced before its correction, in one fix pass:

| Finding | Regression and observed failure | Targeted correction evidence |
|---|---|---|
| Single/coincident-point pen strokes disappeared | `review_pen_taps_have_visible_coloured_ink`: zero coloured pixels | Both forms export a translucent red native dot using stroke width and colour |
| Early identity/reference indexes ran before their reservation | `a_late_duplicate_pays_for_id_tree_comparisons_before_refusal`: zero identity lookups; early invalid media had no reference reservation | Identity insertions charge first; remaining index reservation precedes media, crediting only already-paid identities; tight-budget refusal counters checked |
| Nested groups repeated path bounds work | `long_path_bounds_are_walked_once_regardless_of_group_depth`: no charged point visits | One charged bounds walk at depths 0, 1, 8 and 32; temporary bounds reused for group memberships |
| A frame call in an inactive pin-formula branch moved ordinary native shapes | `review_inactive_frame_conversion_keeps_native_world_pose_after_group_and_reopen`: corners moved from (3.25, 3.5) to (6.5, 7) | Retain only parsed parent-coordinate projections with literal offsets; group/recalculate/native reopen keeps the ordinary shape in place, and imported-label regression still passes |
| Transparent text became opaque black glyphs | `review_transparent_text_leaves_no_visible_glyphs`: 1,593 ink pixels | Transparent text exports no glyph ink; the opaque control remains visible |

The reader suite passed 97/97 and the engine scene integration suite passed 14/14 after these corrections; workspace all-target Clippy passed. The final reader proof run again verified all four harnesses. Final rebuilt AddressSanitizer/coverage fuzz targets each exited successfully after 601 seconds with the same limits as above: `scenejson_read` ran 1,621,113 inputs (seed 270029, 517 MiB reported RSS), and `scenejson_relationships` ran 37,684 inputs (seed 270030, 565 MiB RSS). Neither produced a crash/hang/timeout artifact. The reviewed reader also passed its Rust 1.95.0 check. The rebuilt Linux native release repeated the full mixed-scene acceptance in both light and dark UI, then opened an original clipboard envelope containing singleton/coincident taps and transparent text, saved/reopened it and exported a PNG. Native screenshots and the export show the two correctly coloured dots and only the visible caption. Panic counters remained zero.

The reviewed local WASM package is version 0.2.5 from source commit `77eab2f`, with a 20,832,305-byte module in three parts. Chromium 158 and Firefox 161 rechecks showed the same two dots and hidden text, editable pointer movement/resizing, undo/redo and native download/reopen. Both profiles retained empty localStorage. Firefox used the chooser to reopen; Chromium used file-host drop after its headless chooser auto-cancel caused a stale WebDriver element. These targeted rechecks supplement the earlier full browser matrix; the OS File System Access picker remains unverified. All six `web-dpr` scenarios passed again on the rebuilt package.

Full post-review `cargo build --workspace --locked` and `cargo xtask ci` passed on the reviewed Rust/manifest/lock fingerprint: 19,896/19,896 nextest tests passed (448 skipped tests), doctests passed and all 16 CI steps passed with zero skipped steps, including normal/WASM Clippy, fuzz/Kani code generation, dependency policy, licence freshness and documentation/layer gates. Only the final evidence text changed afterward; the fingerprint verifier and final documentation gates were rerun. The five review fixes are committed individually as `c084b6c`, `e71e0cd`, `14e6c25`, `d2882a3` and `77eab2f`; no second review was substituted for their failing-then-passing regressions and green full suite. The earlier full-workspace proof and acceptance records remain evidence for that earlier source, rather than a claim that every runtime check was repeated after these fixes.

One minor diagnostic wording issue is deferred: the missing-points message names lines and arrows although it also applies to freehand strokes. Production deployment, private-source fidelity and the explicitly approved appearance/clipping/crop approximations were outside the review's acceptance claims. No second reviewer or deployment was performed.

## PR review follow-up

The sixteen inline review findings were checked against the source. Focused regressions cover retained group parents and order-independent depth limits, connector allocation admission, damaged PNG headers, label corner tangents and tiny owners, rounded-corner notes, page-colour resizing and wide-stroke export bounds. The reader suite passes 105 tests (104 integration tests and one unit test); the engine scene suite passes 17, including explicit same-path Save As behavior and the coloured-background OpenDocument refusal. CLI completion no longer offers import-only scene types to roundtrip. The constrained-memory child now requires its address-space limit to succeed. The new standalone fuzz package inherits the workspace lint policy; unrelated fuzz packages were not changed.

Rebuilt AddressSanitizer/coverage targets each completed 601 seconds without crash, timeout or hang artifacts: the reader ran 1,217,710 inputs (seed 173), and relationships ran 35,573 (seed 174). The rebuilt Linux native app again opened both supplied inputs privately, saved/reopened native drawings and exported PNG, SVG and PDF. PNG bytes matched before and after each native round trip, original input hashes stayed unchanged, and both engine/UI panic counters remained zero. Both screenshots and the generated wide-stroke export were inspected. This checks native stability, not exact source-editor appearance.

Full follow-up `cargo build --workspace --locked` and `cargo xtask ci` passed: 19,908 nextest tests passed, 448 skipped, and all 16 CI steps passed with zero skipped steps. All four reader Kani harnesses passed again. Standalone fuzz Clippy passed. Native and WASM release builds passed; the WASM module is 20,835,187 bytes, within the 21 MiB budget. Browser runtime acceptance was not repeated in this follow-up; the earlier Chromium/Firefox checks above remain evidence for their recorded source. Only progress/evidence Markdown changed after the frozen verification fingerprint, followed by fresh documentation checks.

The docs now distinguish ordinary Save from explicit Save As, name the coloured-background OpenDocument limitation, describe the browser chooser separately and align the design with the whole-picture crop approximation. Writing scene JSON remains outside this change. Existing geometry/style modules stay separate without introducing a future writer abstraction. Updating against main after 0.2.6 and production acceptance remain pending.

## Code and security review-fix loop

The next three findings were reproduced and corrected: retained-group conflicts are applied after each complete pass, the address-space child test is ignored on macOS like its siblings, and a duplicated page gets an independent size-linked colour background. Independent read-only code and defensive security reviews then found further cases. Their fixes were rechecked until neither review had a remaining confirmed finding in the reviewed changes.

Regression tests cover owner-local arrow-label offsets through rotation/ungrouping, labels moving with owners and glued targets, bounded deep leaf moves, stale claims for absent/deleted/nontext labels, stable page colours across duplication/rename/renumber and numeric-name collisions, and selection helpers that must neither draw nor change real groups. The reader passes 111 tests (110 integration and one unit); the engine scene suite passes 26. Page aliases remain native metadata and edits remain native cell writes; no dependencies or CI workflows were changed.

JPEG validation now admits padded coefficient planes, row buffers, metadata copies and scan work before decoding, verifies header dimensions and reserves the exact RGBA output. The common PNG renderer skips unused text and colour-profile processing. A generated 32 MiB profile previously grew the decoding child's resident peak by 32,936 KiB; the regression now stays below its 16 MiB growth allowance. Its bytes travel over bounded stdin, without a shared temporary file. Five reader Kani harnesses passed. The new harness proves allocation/work lower bounds for both thin JPEG orientations through the supported 16,384-pixel edge at 101 scans; it is not a general proof of the decoder's allocations. The broader decoder prices rest on conservative review of the pinned implementation.

Both rebuilt AddressSanitizer fuzz targets completed 601 seconds without crash/hang/timeout artifacts: 881,111 reader runs (seed 173) and 20,848 relationship runs (seed 174). The rebuilt Linux native app again imported both supplied files privately, saved/reopened native drawings and exported PNG, SVG and PDF. Original hashes stayed unchanged, native-round-trip PNG bytes matched and engine/UI panic counters stayed zero. A generated colour-page copy also kept its colour after independent resizing; its screenshot and export were checked. Native and WASM release builds passed; the WASM module is 20,849,697 bytes, within the 21 MiB budget. Browser runtime acceptance was not repeated in this loop.

Full follow-up `cargo build --workspace --locked` and `cargo xtask ci` passed on the frozen source fingerprint: 19,924 nextest tests passed, 448 skipped, and all 16 CI gates passed with zero skipped gates. Only this evidence Markdown changed afterward, followed by fresh documentation checks. macOS runtime execution and production deployment remain unverified here. Exact clipping/appearance limitations remain as documented. Owner deletion keeps the existing native reference/cache behavior; no new label-detachment policy was introduced. Review did not extend malformed native connection metadata semantics; uncertain co-move cases retain the existing write behavior.

## Owner rulings of 2026-12-09

The owner ruled, on a check of this importer against the source editor's own behaviour, that a damaged or unusual file opens as the editor opens it (any version, no `elements`, a repeated id renamed, a missing position or size 0, a negative size turned positive, a line with no points given two, a label position held within 0 to 1, each repair counted on the card), that an element of a type DiaCraft does not know is left out and counted (the old name `draw` is a line, and a sticky note is a filled rectangle with its label free), and that a locked element gets every lock, selection included. The reader tests are in `crates/scenejson/tests/it/repairs.rs`; the engine test `a_damaged_scene_opens_and_the_card_counts_each_repair` reads the card through `file.open`. The rows above that refused these files (unsupported versions, duplicate identities, conflicting owners, a path with no points) no longer hold.

## Production acceptance

The production About view at `https://diacraft.app/` was inspected separately in Chromium on 2026-12-06: version 0.2.5, build `dev-74c1308`. Git confirms that commit is an ancestor without the scene reader crate. No input files were uploaded. A production page is not evidence that the feature branch is deployed. No push, merge or deployment has been performed. The changed-feature production acceptance remains pending an authorized deployment of a containing build; local-preview success must be recorded separately.

## Revision history

| Date | Change | Summary |
|---|---|---|
| 2026-12-09 | minor | Record the owner rulings: damaged scenes open with each repair counted, unknown element types are dropped, locked shapes get every lock |
| 2026-12-07 | minor | Record completed code/security review loops and final frozen-source verification |
| 2026-12-07 | minor | Record PR review regressions and repeated private native and fuzz checks |
| 2026-12-06 | minor | Record the independent review, corrected regressions and rebuilt native/web acceptance |
| 2026-12-06 | major | Record generated tests, resource/proof/fuzz results, native and browser acceptance, and pending production validation |
