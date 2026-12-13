//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own
//! drawings from each master's M18, never a tracing: the frames' boxes, the datum marks and the characteristic symbols.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "me-gdt.datum-symbol" => "R .2 .4 .8 1; M .5 .4 L .5 .15; S .3 0 .7 0 .5 .15",
        "me-gdt.datum-old" => "R 0 0 1 1; M .1 .5 L .3 .5; M .7 .5 L .9 .5",
        "me-gdt.datum-new" => "R 0 .5 1 1; M .5 .5 L .5 .2; {User.AlternateSymbol=0}S .2 0 .8 0 .5 .2; {User.AlternateSymbol=1}~G .2 0 .8 0 .5 .2",
        // In the box of the run of its ends: the split circle (12 mm) at the begin, where the words and the symbol's handle are, a leader from it to the end, and a cross for a point there.
        "me-gdt.datum-targets" => "~C 0 0 .2308; M -.2308 0 L .2308 0; M .2095 .2095 L 1 1; M .94 .87 L 1.06 1.13; M .94 1.13 L 1.06 .87",
        "me-gdt.simple-frame" => "R 0 0 1 1; M 0.222 0 L 0.222 1",
        "me-gdt.basic-frame" => "R 0 0 1 1; M 0.167 0 L 0.167 1; M 0.667 0 L 0.667 1",
        "me-gdt.1-datum-frame" => "R 0 0 1 1; M 0.143 0 L 0.143 1; M 0.857 0 L 0.857 1",
        "me-gdt.2-datum-frame" => "R 0 0 1 1; M 0.125 0 L 0.125 1; M 0.75 0 L 0.75 1; M 0.875 0 L 0.875 1",
        "me-gdt.3-datum-frame" => "R 0 0 1 1; M 0.111 0 L 0.111 1; M 0.667 0 L 0.667 1; M 0.778 0 L 0.778 1; M 0.889 0 L 0.889 1",
        "me-gdt.straightness" => "^R 0 0 1 1; M .15 .5 L .85 .5",
        "me-gdt.flatness" => "G .1 .25 .7 .25 .9 .75 .3 .75",
        "me-gdt.circularity" => "~C .5 .5 .3",
        "me-gdt.cylindricity" => "~C .5 .5 .25; M .05 .1 L .45 1; M .55 0 L .95 .9",
        "me-gdt.line-profile" => "M .15 .2 A .85 .2 .5 .9",
        "me-gdt.surface-profile" => "M .15 .2 A .85 .2 .5 .9 Z",
        "me-gdt.parallelism" => "M .1 .2 L .5 .9; M .5 .2 L .9 .9",
        "me-gdt.perpendicularity" => "M .15 .15 L .85 .15; M .5 .15 L .5 .9",
        "me-gdt.angularity" => "M .15 .15 L .85 .15; M .15 .15 L .75 .85",
        "me-gdt.position" => "~C .5 .5 .25; M .1 .5 L .9 .5; M .5 0 L .5 1",
        "me-gdt.concentricity" => "~C .5 .5 .3; ~C .5 .5 .15",
        "me-gdt.symmetry" => "M .3 .25 L .7 .25; M .1 .5 L .9 .5; M .3 .75 L .7 .75",
        "me-gdt.circular-runout" => {
            "M .2 .1 L .8 .9; {User.AlternateSymbol=0}M .62 .86 L .8 .9 L .76 .72; {User.AlternateSymbol=1}S .62 .86 .8 .9 .76 .72"
        }
        "me-gdt.total-runout" => "M .1 .1 L .5 .9; M .5 .1 L .9 .9; M .1 .1 L .5 .1; M .36 .82 L .5 .9 L .48 .74; M .76 .82 L .9 .9 L .88 .74",
        "me-gdt.material-condition" => "~C .5 .5 .4",
        "me-gdt.statistical-tolerance" => "G .15 .2 .85 .2 1 .5 .85 .8 .15 .8 0 .5",
        "me-gdt.diameter" => "~C .5 .5 .35; M .1 0 L .9 1",
        "me-gdt.arc-length" => "^R 0 0 1 1; M .2 .75 A .8 .75 .5 .92",
        "me-gdt.counterbore-spotface" => "M .3 .8 L .3 .2 L .7 .2 L .7 .8",
        "me-gdt.countersink" => "M .3 .8 L .5 .2 L .7 .8",
        "me-gdt.depth" => "M .5 .9 L .5 .2; M .4 .35 L .5 .2 L .6 .35; M .3 .2 L .7 .2",
        "me-gdt.slope" => "G .1 .8 .1 .2 .9 .2",
        "me-gdt.conical-taper" => "G .1 .8 .1 .2 .9 .5",
        "me-gdt.surface-finish" => "M 0 .5 L .3 0 L 1 1; {User.Process<>2}M 0 .5 L .55 .5; {User.Process<>3}~C .3 .3 .12",
        // The three callouts have a size rule of their own: `own_frames.rs` draws them.
        "me-gdt.text-block" => "^R 0 0 1 1",
        _ => "",
    }
}
