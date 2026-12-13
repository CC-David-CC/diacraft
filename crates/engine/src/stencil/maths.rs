//! The maths functions of the code that draws the built-in masters.
//!
//! **Never call `f64::sin` and its kin in a stencil's table or builder: call [`SameMaths::same_sin`] and its kin.** Each system's maths library rounds the last digit its own way, and a stencil file
//! is known by its SHA-256, so a file made on another system would be another file than the stencil index names, which a program refuses. Where the files are made (the feature
//! `stencil-tables`) these are the functions of the `libm` crate, whose plain arithmetic gives the same digits on every machine; the formulas of a master are worked out with the same
//! functions (`diacraft_calc::maths::portably`). A shipped program, which builds the masters of the basic set alone, asks the system's library as it always did. The generator's test
//! `other_maths` holds the rule.

/// Works out formulas with the same functions as [`SameMaths`] gives: those of the `libm` crate where the stencil files are made, the system's in a shipped program.
pub(super) fn with_same_maths<T>(work: impl FnOnce() -> T) -> T {
    #[cfg(feature = "stencil-tables")]
    return diacraft_calc::maths::portably(work);
    #[cfg(not(feature = "stencil-tables"))]
    work()
}

/// The functions, as methods of a number: `angle.same_sin()` is the sine that has the same digits on every machine.
pub(crate) trait SameMaths: Sized {
    fn same_sin(self) -> Self;
    fn same_cos(self) -> Self;
    fn same_sin_cos(self) -> (Self, Self);
    fn same_tan(self) -> Self;
    fn same_exp(self) -> Self;
    /// `self` is the `y`, as in `f64::atan2`.
    fn same_atan2(self, x: Self) -> Self;
    fn same_hypot(self, other: Self) -> Self;
}

#[cfg(feature = "stencil-tables")]
impl SameMaths for f64 {
    fn same_sin(self) -> f64 {
        libm::sin(self)
    }
    fn same_cos(self) -> f64 {
        libm::cos(self)
    }
    fn same_sin_cos(self) -> (f64, f64) {
        libm::sincos(self)
    }
    fn same_tan(self) -> f64 {
        libm::tan(self)
    }
    fn same_exp(self) -> f64 {
        libm::exp(self)
    }
    fn same_atan2(self, x: f64) -> f64 {
        libm::atan2(self, x)
    }
    fn same_hypot(self, other: f64) -> f64 {
        libm::hypot(self, other)
    }
}

#[cfg(not(feature = "stencil-tables"))]
impl SameMaths for f64 {
    fn same_sin(self) -> f64 {
        self.sin()
    }
    fn same_cos(self) -> f64 {
        self.cos()
    }
    fn same_sin_cos(self) -> (f64, f64) {
        self.sin_cos()
    }
    fn same_tan(self) -> f64 {
        self.tan()
    }
    fn same_exp(self) -> f64 {
        self.exp()
    }
    fn same_atan2(self, x: f64) -> f64 {
        self.atan2(x)
    }
    fn same_hypot(self, other: f64) -> f64 {
        self.hypot(other)
    }
}
