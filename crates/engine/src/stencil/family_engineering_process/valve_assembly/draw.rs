//! The figures, in the family's drawing words (`kit.rs`): DiaCraft's own drawings from
//! each master's M18 and the valve convention, never a tracing. A valve is put together from parts: the envelopes, one square per position; the flow paths inside a
//! square (arrows, T-marks for blocked ports); the actuators at the row's ends, one-dimensional parts whose ends glue to the envelope; and the line parts.

/// The figure of master `id` in the family's drawing words; "" for a master of another stencil.
pub(in crate::stencil) fn figure(id: &str) -> &'static str {
    match id {
        "me-fluid-power-valve-assembly.2-position-2-3-4-port" => {
            "R 0 0 .5 1; R .5 0 1 1; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08; {User.InfinitePositions<>1}M 0 -.08 L 1 -.08"
        }
        "me-fluid-power-valve-assembly.2-position-5-port" => {
            "R 0 0 .5 1; R .5 0 1 1; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08; {User.InfinitePositions<>1}M 0 -.08 L 1 -.08"
        }
        "me-fluid-power-valve-assembly.3-position-2-3-4-port" | "me-fluid-power-valve-assembly.3-position-5-port" => {
            "R 0 0 .333 1; R .333 0 .667 1; R .667 0 1 1; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08; {User.InfinitePositions<>1}M 0 -.08 L 1 -.08"
        }
        "me-fluid-power-valve-assembly.4-position-2-3-4-port" | "me-fluid-power-valve-assembly.4-position-5-port" => {
            "R 0 0 .25 1; R .25 0 .5 1; R .5 0 .75 1; R .75 0 1 1; {User.InfinitePositions<>1}M 0 1.08 L 1 1.08; {User.InfinitePositions<>1}M 0 -.08 L 1 -.08"
        }
        "me-fluid-power-valve-assembly.box" => "R 0 0 1 1",
        // The flow paths of one square: an arrow per passage (One Arrow, Both Arrows or none), a T-mark per blocked port.
        "me-fluid-power-valve-assembly.2-port" => {
            "R 0 0 1 1; M .5 .1 L .5 .9; {User.Arrows=4}M .42 .75 L .5 .9 L .58 .75; {User.Arrows<>3}M .42 .25 L .5 .1 L .58 .25"
        }
        "me-fluid-power-valve-assembly.2-port-closed" => "R 0 0 1 1; M .5 0 L .5 .3; M .4 .3 L .6 .3; M .5 1 L .5 .7; M .4 .7 L .6 .7",
        "me-fluid-power-valve-assembly.3-port" => {
            "R 0 0 1 1; M .25 .1 L .25 .9; {User.Arrows=4}M .17 .75 L .25 .9 L .33 .75; {User.Arrows<>3}M .17 .25 L .25 .1 L .33 .25; M .75 0 L .75 .3; M .65 .3 L .85 .3"
        }
        "me-fluid-power-valve-assembly.3-port-crossover" => {
            "R 0 0 1 1; M .25 .1 L .75 .9; {User.Arrows=4}M .63 .82 L .75 .9 L .72 .76; M .75 0 L .75 .3; M .65 .3 L .85 .3"
        }
        "me-fluid-power-valve-assembly.4-port" => {
            "R 0 0 1 1; M .25 .1 L .25 .9; M .17 .75 L .25 .9 L .33 .75; M .75 .9 L .75 .1; M .67 .25 L .75 .1 L .83 .25"
        }
        "me-fluid-power-valve-assembly.4-port-closed" => {
            "R 0 0 1 1; M .25 0 L .25 .3; M .15 .3 L .35 .3; M .75 0 L .75 .3; M .65 .3 L .85 .3; M .25 1 L .25 .7; M .15 .7 L .35 .7; M .75 1 L .75 .7; M .65 .7 L .85 .7"
        }
        "me-fluid-power-valve-assembly.4-port-crossed" => {
            "R 0 0 1 1; M .25 .1 L .75 .9; M .63 .82 L .75 .9 L .72 .76; M .75 .1 L .25 .9; M .28 .76 L .25 .9 L .37 .82"
        }
        "me-fluid-power-valve-assembly.4-port-tandem" => {
            "R 0 0 1 1; M .25 0 L .25 .5 L .75 .5 L .75 0; M .25 1 L .25 .7; M .15 .7 L .35 .7; M .75 1 L .75 .7; M .65 .7 L .85 .7"
        }
        "me-fluid-power-valve-assembly.4-port-open" => "R 0 0 1 1; M .25 0 L .5 .5 L .75 0; M .25 1 L .5 .5 L .75 1; D .5 .5 .04",
        "me-fluid-power-valve-assembly.4-port-semi-connected" => {
            "R 0 0 1 1; M .75 0 L .5 .5 L .25 1; M .5 .5 L .75 1; D .5 .5 .04; M .25 0 L .25 .3; M .15 .3 L .35 .3"
        }
        "me-fluid-power-valve-assembly.4-port-crossover" => {
            "R 0 0 1 1; M .25 .1 L .25 .45 L .75 .55 L .75 .9; M .75 .1 L .75 .45 L .25 .55 L .25 .9; {User.Arrows=4}M .67 .75 L .75 .9 L .83 .75"
        }
        "me-fluid-power-valve-assembly.5-port" => {
            "R 0 0 1 1; M .25 .1 L .25 .9; M .17 .75 L .25 .9 L .33 .75; M .75 .9 L .75 .1; {User.Sense<>2}M .67 .25 L .75 .1 L .83 .25; {User.Sense=2}M .67 .75 L .75 .9 L .83 .75; M .5 0 L .5 .3; M .42 .3 L .58 .3"
        }
        "me-fluid-power-valve-assembly.5-port-closed" => {
            "R 0 0 1 1; M .25 0 L .25 .3; M .17 .3 L .33 .3; M .5 0 L .5 .3; M .42 .3 L .58 .3; M .75 0 L .75 .3; M .67 .3 L .83 .3; M .25 1 L .25 .7; M .17 .7 L .33 .7; \
             M .75 1 L .75 .7; M .67 .7 L .83 .7"
        }
        "me-fluid-power-valve-assembly.5-port-crossover" => {
            "R 0 0 1 1; M .25 .1 L .75 .9; M .63 .82 L .75 .9 L .72 .76; M .5 .1 L .25 .9; M .28 .76 L .25 .9 L .37 .82; M .75 0 L .75 .3; M .67 .3 L .83 .3"
        }
        // Actuators: one-dimensional parts in the line's frame, the end (x = 1) against the envelope.
        "me-fluid-power-valve-assembly.spring" => {
            "M 0 .5 L .1 .5 L .2 .9 L .35 .1 L .5 .9 L .65 .1 L .8 .9 L .9 .5 L 1 .5; {User.Variable=1}M .2 0 L .8 1"
        }
        "me-fluid-power-valve-assembly.plunger" => "M 0 .5 L .6 .5; M .6 .1 L .6 .9 A .6 .1 1 .5",
        "me-fluid-power-valve-assembly.roller" => "~C .2 .5 .2; M .4 .5 L 1 .5; {User.OneWayTrip=1}M .2 .5 L .45 .95",
        "me-fluid-power-valve-assembly.manual-override" => "R .4 .2 1 .8",
        "me-fluid-power-valve-assembly.pull-push-button" => {
            "M .3 .5 L 1 .5; M .3 .1 L .3 .9; {User.Push=2}M .3 .1 A .3 .9 0 .5; {User.Push=3}M .15 .1 L .15 .9"
        }
        "me-fluid-power-valve-assembly.lever" => "M .4 .5 L 1 .5; M .4 .5 L .1 1",
        "me-fluid-power-valve-assembly.pedal-treadle" => "M .4 .5 L 1 .5; M .4 .5 L .1 .1; M .05 .2 L .2 0; {User.Treadle=0}M .4 .5 L .25 .95",
        "me-fluid-power-valve-assembly.electric-rotor" => "R .2 .1 1 .9; ~C .6 .5 .15",
        "me-fluid-power-valve-assembly.electric-linear" => {
            "R .2 .1 1 .9; M .2 .1 L 1 .9; {User.TwoWindings=0}M .4 .1 L 1 .7; {User.Proportional=0}M .2 .9 L .6 .1"
        }
        "me-fluid-power-valve-assembly.pilot-operated" => {
            "M 0 .5 L .4 .5; M .5 .1 L .5 .9; {User.Hydraulic=1}~G .6 .3 .6 .7 .9 .5; {User.Hydraulic<>1}S .6 .3 .6 .7 .9 .5; {User.DoubleArrow=0}S .45 .3 .45 .7 .15 .5"
        }
        "me-fluid-power-valve-assembly.detent" => "M 0 .5 L 1 .5; M .3 .1 L .5 .5 L .7 .1; M .2 .1 L .8 .1",
        "me-fluid-power-valve-assembly.latch" => "M 0 .5 L .8 .5; M .8 .5 L .8 0 L .95 0",
        "me-fluid-power-valve-assembly.over-center" => "M 0 .5 L 1 .5; G .42 0 .58 0 .5 .5",
        "me-fluid-power-valve-assembly.rod" => {
            "M 0 .25 L 1 .25; M 0 .75 L 1 .75; {OR(User.Arrows=10,User.Arrows=6)}M .85 1 L 1 .5 L .85 0; {OR(User.Arrows=9,User.Arrows=6,User.Arrows=0)}M .15 1 L 0 .5 L .15 0"
        }
        "me-fluid-power-valve-assembly.shaft" => "M 0 .25 L 1 .25; M 0 .75 L 1 .75; M .3 0 A .3 1 .15 .5",
        "me-fluid-power-valve-assembly.arrow" => "M 0 .5 L 1 .5; {User.Arrows=4}M .85 1 L 1 .5 L .85 0; {User.Arrows<>3}M .15 1 L 0 .5 L .15 0",
        "me-fluid-power-valve-assembly.variable-arrow" => "M 0 .5 L 1 .5; M .85 1 L 1 .5 L .85 0",
        "me-fluid-power-valve-assembly.curved-arrow" => {
            "M .2 0 A .2 1 .9 .5; {User.Arrows=8}M 0 .9 L .2 1 L .4 .9; {User.Arrows=7}M 0 .1 L .2 0 L .4 .1"
        }
        "me-fluid-power-valve-assembly.fluid-flow" => {
            "M .5 -.75 L .5 1.75; {User.Hydraulic=1}~G .2 .2 .8 .2 .5 .8; {User.Hydraulic<>1}S .2 .2 .8 .2 .5 .8"
        }
        "me-fluid-power-valve-assembly.fluid-energy" => {
            "~C .3 .5 .15; D .3 .5 .03; M .45 .5 L 1 .5; {User.Hydraulic=1}~G .6 .2 .6 .8 .85 .5; {User.Hydraulic<>1}S .6 .2 .6 .8 .85 .5"
        }
        "me-fluid-power-valve-assembly.air-exhaust-port" => "M .5 .5 L 1 .5; ~G .5 .1 .5 .9 .1 .5",
        "me-fluid-power-valve-assembly.air-bleed" => "M 0 0 L 1 0; M .5 0 L .5 .5; ~C .5 .7 .2; {User.Temporary=1}M .3 .7 L .7 .7",
        "me-fluid-power-valve-assembly.flexible-line" => "M 0 1 A 1 1 .5 0",
        "me-fluid-power-valve-assembly.rotary-connection" => {
            "M 0 .5 L 1 .5; M 0 .61 L 1 .61; M 0 .39 L 1 .39; ~C .5 .5 .2; M .35 .85 A .65 .85 .5 .95"
        }
        // The Junction dot is a mark of no length with a size rule of its own: `own_frames.rs` draws it.
        "me-fluid-power-valve-assembly.junction-crossing" => {
            "M 0 .5 L 1 .5; {User.Junction=2}M .5 -2 L .5 3; {User.Junction<>2}M .5 -2 L .5 0; {User.Junction<>2}M .5 1 L .5 3; {User.Junction<>2}M .5 0 A .5 1 .75 .5; {User.Junction>1}D .5 .5 .05"
        }
        "me-fluid-power-valve-assembly.closed-path" => "M 0 .5 L .4 .5; M .55 .5 L .6 .5; M .75 .5 L 1 .5",
        "me-fluid-power-valve-assembly.closed-path-double" => {
            "M 0 .2 L .4 .2; M .5 .2 L .55 .2; M .65 .2 L 1 .2; M 0 .8 L .4 .8; M .5 .8 L .55 .8; M .65 .8 L 1 .8"
        }
        "me-fluid-power-valve-assembly.electric" => "M 0 .5 L .4 .5 L .6 .9 L .4 .1 L .6 .5 L 1 .5",
        "me-fluid-power-valve-assembly.restriction" => "M 0 .5 L 1 .5; M .2 1 A .8 1 .5 .6; M .2 0 A .8 0 .5 .4",
        "me-fluid-power-valve-assembly.temperature" => "M 0 .5 L 1 .5; M .5 .3 L .5 1; ~C .5 .2 .1",
        _ => "",
    }
}
