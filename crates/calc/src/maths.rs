//! The functions of the maths library that a formula asks for: the sine family, the angles, powers and logarithms.
//!
//! **A program asks the system's library**, as it always did. Each system's rounds the last digit its own way, which no one sees in a drawing, but a stencil file is known by its SHA-256,
//! so one other digit is another file. So the code that works out the masters of the stencil files does it in [`portably`]: there the functions are those of the `libm`
//! crate, whose plain arithmetic gives the same digits on every machine. Only a build that makes stencil files has it (the feature `portable-maths`); a shipped program does not.

#[cfg(feature = "portable-maths")]
mod portable {
    use std::cell::Cell;

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
    }

    /// Puts back what was there before, when the work ends and when it panics.
    struct Before(bool);

    impl Drop for Before {
        fn drop(&mut self) {
            ON.set(self.0);
        }
    }

    pub(super) fn on() -> bool {
        ON.get()
    }

    /// Runs `work` on this thread with the functions that give the same digits on every machine.
    pub fn portably<T>(work: impl FnOnce() -> T) -> T {
        let _before = Before(ON.replace(true));
        work()
    }
}

#[cfg(feature = "portable-maths")]
pub use portable::portably;

macro_rules! of_one_number {
    ($($name:ident: $of_std:ident, $of_libm:ident;)*) => {
        $(pub(crate) fn $name(x: f64) -> f64 {
            #[cfg(feature = "portable-maths")]
            if portable::on() {
                return libm::$of_libm(x);
            }
            x.$of_std()
        })*
    };
}

of_one_number! {
    sin: sin, sin;
    cos: cos, cos;
    tan: tan, tan;
    sinh: sinh, sinh;
    cosh: cosh, cosh;
    tanh: tanh, tanh;
    asin: asin, asin;
    acos: acos, acos;
    atan: atan, atan;
    ln: ln, log;
    log10: log10, log10;
}

pub(crate) fn atan2(y: f64, x: f64) -> f64 {
    #[cfg(feature = "portable-maths")]
    if portable::on() {
        return libm::atan2(y, x);
    }
    y.atan2(x)
}

pub(crate) fn pow(base: f64, exponent: f64) -> f64 {
    #[cfg(feature = "portable-maths")]
    if portable::on() {
        // A square, the power nearly every formula asks for, is one multiplication: the nearest number there is.
        return if exponent == 2.0 { base * base } else { libm::pow(base, exponent) };
    }
    base.powf(exponent)
}

#[cfg(all(test, feature = "portable-maths"))]
mod tests {
    use super::*;

    /// The digits `libm` gives, which are in the stencil files: a version of the crate that gives others must be seen, since the index is then written again.
    #[test]
    fn inside_portably_the_digits_are_the_crates_and_outside_they_are_the_systems() {
        let inside = portably(|| [sin(0.1), cos(1.396751086952158), atan2(-0.337, 0.349), pow(1.1, 2.0), pow(2.0, 0.5), log10(1000.0)]);
        assert_eq!(
            inside.map(f64::to_bits),
            [libm::sin(0.1), libm::cos(1.396751086952158), libm::atan2(-0.337, 0.349), 1.1 * 1.1, libm::pow(2.0, 0.5), 3.0].map(f64::to_bits)
        );
        assert_eq!(sin(0.1).to_bits(), 0.1_f64.sin().to_bits());
        // The way back is kept when the work panics.
        assert!(std::panic::catch_unwind(|| portably(|| panic!("work"))).is_err());
        assert!(!portable::on());
        portably(|| {
            portably(|| ());
            assert!(portable::on(), "the inner work puts back the outer's");
        });
    }
}
