//! Every cap of the writer, each a named constant. Each lies inside the matching cap of DiaCraft's own reader
//! (`diacraft_metafile::limits`), so an EMF the writer accepts reads back whole. A cap is checked before the bytes it would add are made, and
//! a picture past one is refused whole, with the words of [`crate::Refusal`].

/// The most bytes of a file: the bound on a Windows picture and the on one format of the clipboard. A caller may ask for
/// less ([`crate::EmfOptions::max_bytes`]).
pub const MAX_BYTES: usize = 64 * 1024 * 1024;

/// The most records of a file, the header and the end included: a quarter of the reader's 4,000,000, and its 1,000,000 painted items.
pub const MAX_RECORDS: u32 = 1_000_000;

/// The most points all the records of a file hold together: half of the reader's 8,000,000. A start (`EMR_MOVETO`) and a line's end are one
/// point, a curve three. The points of the clips in force are charged again each time a clip is set, as the reader charges a clip each time an
/// item is cut by a new one.
pub const MAX_POINTS: u64 = 4_000_000;

/// What DiaCraft's own reader may spend on a picture (`diacraft_metafile::limits::MAX_POINTS` and `MAX_WORK`), which the writer counts as
/// the reader will (every file the writer gives reads back with no cap reached). The reader charges a path in a bracket once as
/// its records add it (and one more for each record) and again when it is painted, a clip's points when it is set and again when an item is
/// cut by it, a letter of text, and work for the words of every record, each point it reads, each path it paints or clips by, and each
/// clip it combines.
pub const READER_POINTS: u64 = 8_000_000;
pub const READER_WORK: u64 = 40_000_000;

/// The most points of one `EMR_POLYLINETO` (MS-EMF §2.3.5.26: a device may hold no more for lines wider than one unit). A longer run is split.
pub const MAX_LINE_POINTS: usize = 1_360;

/// The most points of one `EMR_POLYBEZIERTO` (MS-EMF §2.3.5.18): 1,360 rounded down to whole curves, 453 of them.
pub const MAX_CURVE_POINTS: usize = 1_359;

/// The most points of the one polygon record of a line's outline: MS-EMF §2.3.5.28 allows 16K points to a polygon record whose
/// line is one unit wide, and the outline is drawn with `NULL_PEN`, which draws no line. An outline of more points is not cut into records (a
/// hole written apart from its outer edge would be filled): it is a path bracket filled by `EMR_FILLPATH`.
pub const MAX_OUTLINE_POINTS: usize = 16_000;

/// The most saves (`EMR_SAVEDC`) in force at once. Each is followed by one clip path, and the reader keeps 64 parts of a clip.
pub const MAX_SAVES: usize = 64;

/// The most clips a reader keeps (`diacraft_metafile::limits::MAX_CLIPS`), the region with no clip counted as one of them.
pub const MAX_CLIPS: u64 = 100_000;

/// The most points of the clip paths in force at once (the reader's `MAX_CLIP_POINTS`).
pub const MAX_CLIP_POINTS: u64 = 250_000;

/// The most UTF-16 units of one text record, below the reader's 65,536 characters. A longer piece is split at a glyph.
pub const MAX_TEXT_UNITS: usize = 8_192;

/// The highest font a run of text is given, in logical units: the reference diagramming program's Ungroup reads no height above
/// it, and 240 twips are 12 pt, so a run above 12 pt is written in units of a whole number of twips.
pub const MAX_TEXT_HEIGHT: i32 = 240;

/// The largest `low`, an em over [`MAX_TEXT_HEIGHT`] rounded up, from which the search for a run's twips to a unit starts: a
/// run of more than 100 × 240 twips (1,200 pt) would start past it and is written in twips, as a run of 12 pt or less is.
pub const MAX_LOW_TWIPS_PER_UNIT: i32 = 100;

/// The longest side of one picture in the copy, in its pixels (the reader's `MAX_BITMAP_SIDE`).
pub const MAX_PICTURE_SIDE: u32 = 16_384;

/// The most pixels of all the pictures of one file (the bound on a bitmap).
pub const MAX_PICTURE_PIXELS: u64 = 16_000_000;

/// The longest side of the area, in inches (as a PDF picture of a copy).
pub const MAX_INCHES: u32 = 200;

/// The most bands of a gradient between two of its stops, and in one gradient in all.
pub const MAX_BANDS_BETWEEN: u32 = 64;
pub const MAX_BANDS: u32 = 256;

/// The most pieces one see-through fill is cut into (as amends it): one over each opaque thing under it that it
/// covers, and one over the paper. A fill that would be cut into more is its stopgap, its colour over white.
pub const MAX_PIECES: usize = 64;

/// The most boolean operations (an intersection or a difference of two paths) the see-through fills of one picture may take, and the most
/// path elements all of them may read together. Past either, each see-through fill after is its stopgap.
pub const MAX_CUTS: u32 = 2_000;
pub const MAX_CUT_WORK: u64 = 400_000;

/// The most path elements one boolean operation may read, its two paths together: a fill, or a thing under it, with more is not cut, and
/// the fill is its stopgap.
pub const MAX_CUT_ELEMENTS: usize = 4_096;

/// The most path elements and letters the writer keeps of what it has drawn, to cut later see-through fills over (a picture with more
/// draws its later see-through fills as their stopgaps), and the most runs of text drawn again over see-through fills in one picture.
pub const MAX_SCENE_ELEMENTS: usize = 250_000;
pub const MAX_REDRAWN_RUNS: u32 = 4_096;

/// The most layers and runs of text the see-through fills of one picture may look at, all together: each fill looks down the layers drawn
/// before it and through the runs of text, so many fills over many shapes would otherwise take time that grows as their product. Past it,
/// each later see-through fill is its stopgap and no text is drawn again over it.
pub const MAX_SCENE_VISITS: u64 = 20_000_000;

/// The largest coordinate written, in twips: a path that reaches past it is left out. Far inside an `i32`.
pub const MAX_TWIPS: f64 = 1.0e9;

/// Twips to an inch, and twips to a pixel of the reference device at 96 to the inch.
pub const TWIPS_PER_INCH: f64 = 1440.0;
pub const TWIPS_PER_PIXEL: u32 = 15;

/// Pixels of the reference device to an inch.
pub const PIXELS_PER_INCH: u32 = 96;

// ---- An EMF+ Dual file: inside the caps above ----

/// The most bytes of one `EMR_COMMENT` that carries EMF+ records, its size included. MS-EMF and MS-EMFPLUS set no limit; the
/// writer cuts at a record's end before it.
pub const MAX_COMMENT_BYTES: usize = 65_536;

/// The most points of one EMF+ path object: the most whose record (12 bytes of head, 12 of path, 9 a point rounded up to words) fits a
/// comment with its 16-byte head. A path past it is drawn by GDI only, in a GetDC section, never refused.
pub const MAX_PATH_OBJECT_POINTS: usize = 7_277;

/// The most clips in force at once in a Dual file, and the most points they hold together: a GetDC section lays the clips in force again
/// inside its save, so a player of the GDI records holds each twice, and DiaCraft's reader keeps 64 parts and 250,000 points of a clip.
pub const MAX_DUAL_CLIPS: usize = 31;
pub const MAX_DUAL_CLIP_POINTS: u64 = 125_000;

/// The records DiaCraft's own reader reads of a file, its EMF records and its EMF+ records together (`diacraft_metafile::limits::MAX_RECORDS`).
pub const READER_RECORDS: u64 = 4_000_000;

/// The unions that make a non-zero fill the same under both fill rules, and a line's outline free of overlaps, one
/// budget for both: the most of one picture, the most path elements all of them may read together, and the most one may read. Past them a
/// non-zero fill that is not convex is drawn by GDI only, and an outline is written as the stroker made it. The numbers, a budget of
/// their own. In a file of the GDI records alone the outlines spend it.
pub const MAX_UNIONS: u32 = 2_000;
pub const MAX_UNION_WORK: u64 = 400_000;
pub const MAX_UNION_ELEMENTS: usize = 4_096;

/// The most lengths of a dashed EMF+ pen (DiaCraft's reader's cap): a longer pattern keeps its dashes as figures.
pub const MAX_DASH_LENGTHS: usize = 4_096;
