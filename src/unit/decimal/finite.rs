//! Bounded, constant-evaluated rounding of a positive finite decimal definition.
//!
//! The full prefix range for the catalogued definitions fits this kernel;
//! it is not a general decimal parser.

#[derive(Clone, Copy)]
pub(crate) struct DecimalScale {
    significand: u128,
    exponent: i32,
}

impl DecimalScale {
    /// Most significant digits of a decimal that [`Self::recognised`] finds.
    /// The longest definition in the catalog, the conventional millimetre of
    /// mercury at 133.322387415 Pa, has twelve.
    const RECOGNISED_DIGITS: u32 = 12;

    pub(crate) const fn new(significand: u128, exponent: i32) -> Self {
        assert!(significand != 0);
        Self {
            significand,
            exponent,
        }
    }

    pub(crate) const fn shifted(self, exponent: i32) -> Self {
        Self::new(self.significand, self.exponent + exponent)
    }

    /// The decimal of at most [`Self::RECOGNISED_DIGITS`] significant digits
    /// whose nearest binary64 is `scale`, if there is one.
    ///
    /// There is never a second: decimals of up to fifteen digits have distinct
    /// nearest binary64 values. A scale that is not defined by a decimal, such
    /// as the degree's π/180, agrees with one by accident for at most one
    /// binary64 value in 4000 (their relative spacings are 2^-52 and 10^-12),
    /// and then differs from it by at most half a binary64 step.
    pub(crate) const fn recognised(scale: f64) -> Option<Self> {
        if !scale.is_finite() || scale <= 0.0 {
            return None;
        }
        let ceiling = 10_u64.pow(Self::RECOGNISED_DIGITS);
        // Each step rounds, but the few hundred that binary64 allows move the
        // scaled value by far less than one half, so the integer is right.
        #[expect(
            clippy::cast_precision_loss,
            reason = "a power of ten up to 10^22 is exact in binary64"
        )]
        let (ceiling, mut scaled, mut exponent) = (ceiling as f64, scale, 0);
        while scaled * 10.0 < ceiling {
            scaled *= 10.0;
            exponent -= 1;
        }
        while scaled >= ceiling {
            scaled /= 10.0;
            exponent += 1;
        }
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "the value is in [10^11, 10^12) and rounds half up on purpose"
        )]
        let mut significand = (scaled + 0.5) as u128;
        while significand.is_multiple_of(10) {
            significand /= 10;
            exponent += 1;
        }
        match rounded_quotient(significand, 1, exponent) {
            Some(rounded) if rounded.to_bits() == scale.to_bits() => {
                Some(Self::new(significand, exponent))
            }
            _ => None,
        }
    }

    /// The binary64 nearest to the exact `self^power`. `None` only where the
    /// exact power does not fit this kernel: for `self = m·10^n`, where `m^|p|`
    /// reaches 2^128 or `m^|p|·5^|n·p|` reaches 2^254.
    pub(crate) const fn power(self, power: i32) -> Option<f64> {
        let Some(exponent) = self.exponent.checked_mul(power) else {
            return None;
        };
        let mut significand = 1_u128;
        let mut remaining = power.unsigned_abs();
        // A significand of one is its own power, whatever the exponent. Any
        // other overflows within 128 steps.
        while remaining != 0 && self.significand != 1 {
            let Some(product) = significand.checked_mul(self.significand) else {
                return None;
            };
            significand = product;
            remaining -= 1;
        }
        let (numerator, denominator) = if power < 0 {
            (1, significand)
        } else {
            (significand, 1)
        };
        rounded_quotient(numerator, denominator, exponent)
    }

    /// Round m·10^e directly. A definition outside the kernel does not compile.
    pub(crate) const fn rounded(self) -> f64 {
        match rounded_quotient(self.significand, 1, self.exponent) {
            Some(rounded) => rounded,
            None => panic!("the decimal definition does not fit the rounding kernel"),
        }
    }
}

/// The binary64 nearest to `numerator / denominator · 10^exponent`, from the
/// exact power of five and a carried power of two. `None` where the power of
/// five does not fit [`Wide`].
const fn rounded_quotient(numerator: u128, denominator: u128, exponent: i32) -> Option<f64> {
    let mut numerator = Wide::new(numerator);
    let mut denominator = Wide::new(denominator);
    let mut biased = 1023_u64;
    let mut remaining = exponent;
    while remaining > 0 {
        numerator = match numerator.mul_five() {
            Some(product) => product,
            None => return None,
        };
        biased += 1;
        remaining -= 1;
    }
    while remaining < 0 {
        denominator = match denominator.mul_five() {
            Some(product) => product,
            None => return None,
        };
        biased -= 1;
        remaining += 1;
    }
    // Normalize the exact fraction, so 1 <= numerator / denominator < 2.
    while !numerator.ge(denominator) {
        numerator = numerator.double();
        biased -= 1;
    }
    while numerator.ge(denominator.double()) {
        denominator = denominator.double();
        biased += 1;
    }
    // Extract the 53 significant bits by binary long division.
    let mut remainder = numerator.sub(denominator);
    let mut mantissa = 1_u64;
    let mut i = 0;
    while i < 52 {
        mantissa <<= 1;
        remainder = remainder.double();
        if remainder.ge(denominator) {
            remainder = remainder.sub(denominator);
            mantissa |= 1;
        }
        i += 1;
    }
    // The exact remainder distinguishes all ties without float arithmetic.
    let twice = remainder.double();
    if twice.ge(denominator) && (!denominator.ge(twice) || mantissa & 1 != 0) {
        mantissa += 1;
    }
    if mantissa == 1 << 53 {
        mantissa >>= 1;
        biased += 1;
    }
    // Below 2^255, every quotient is within the normal binary64 binades.
    Some(f64::from_bits((biased << 52) | (mantissa - (1 << 52))))
}

/// Two limbs hold every exact fraction that [`Self::mul_five`] admits, below
/// 2^255, and the one more bit that normalization and the remainder comparison
/// need. No generic wide-integer arithmetic is exposed.
#[derive(Clone, Copy)]
struct Wide {
    hi: u128,
    lo: u128,
}

impl Wide {
    const fn new(lo: u128) -> Self {
        Self { hi: 0, lo }
    }

    const fn double(self) -> Self {
        Self {
            hi: (self.hi << 1) | (self.lo >> 127),
            lo: self.lo << 1,
        }
    }

    /// `None` from 2^252, where the product passes 2^254.
    const fn mul_five(self) -> Option<Self> {
        if self.hi >= 1 << 124 {
            return None;
        }
        let four = self.double().double();
        let (lo, carry) = four.lo.overflowing_add(self.lo);
        Some(Self {
            hi: four.hi + self.hi + if carry { 1 } else { 0 },
            lo,
        })
    }

    const fn ge(self, other: Self) -> bool {
        self.hi > other.hi || (self.hi == other.hi && self.lo >= other.lo)
    }

    const fn sub(self, other: Self) -> Self {
        let (lo, borrow) = self.lo.overflowing_sub(other.lo);
        Self {
            hi: self.hi - other.hi - if borrow { 1 } else { 0 },
            lo,
        }
    }
}

#[cfg(test)]
mod tests {
    extern crate std;
    use super::DecimalScale;
    use std::format;
    use tracing::info_span;
    use tracing_subscriber::fmt::format::FmtSpan;

    #[test]
    fn decimal_rounding_matches_independent_parser() {
        let _guard = tracing::subscriber::set_default(
            tracing_subscriber::fmt()
                .with_test_writer()
                .with_span_events(FmtSpan::FULL)
                .finish(),
        );
        let significands = info_span!("arrange").in_scope(|| {
            [
                1,
                1_602_176_634,
                166_053_906_892,
                // Halfway on either side of an even mantissa, and carry on round.
                9_007_199_254_740_993,
                9_007_199_254_740_995,
                18_014_398_509_481_983,
                (1 << 64) - 1,
                (1 << 96) - 1,
            ]
        });
        let mut differences = std::vec::Vec::new();
        info_span!("act").in_scope(|| {
            for significand in significands {
                for exponent in -68..=68 {
                    let actual = DecimalScale::new(significand, exponent).rounded();
                    let expected = format!("{significand}e{exponent}")
                        .parse::<f64>()
                        .expect("valid decimal literal");
                    if actual.to_bits() != expected.to_bits() {
                        differences.push((significand, exponent, actual, expected));
                    }
                }
            }
        });
        info_span!("assert").in_scope(|| {
            assert_eq!(differences, [], "rounding mismatch");
        });
    }

    #[test]
    fn a_short_decimal_is_recognised_across_the_range_and_a_long_one_is_not() {
        for significand in [1_u128, 254, 3_048, 1_602_176_634, 999_999_999_999] {
            for exponent in -50..=30 {
                let literal = format!("{significand}e{exponent}");
                let scale: f64 = literal.parse().expect("valid decimal literal");
                let decimal = DecimalScale::recognised(scale).expect(&literal);
                assert_eq!(
                    (decimal.significand, decimal.exponent),
                    (significand, exponent),
                    "{literal}"
                );
            }
        }
        // Thirteen digits, π/180, 5/9, and values that are no unit scale.
        for scale in [
            1.234_567_890_123,
            core::f64::consts::PI / 180.0,
            5.0 / 9.0,
            f64::MIN_POSITIVE,
            f64::MAX,
            0.0,
            -0.0254,
            f64::INFINITY,
            f64::NAN,
        ] {
            assert!(DecimalScale::recognised(scale).is_none(), "{scale}");
        }
    }

    /// The bound is on the exact fraction, so a short significand reaches
    /// further than a long one: 5^109 < 2^254 < 5^110.
    #[test]
    fn a_power_is_exact_until_the_fraction_outgrows_the_kernel() {
        let ten = DecimalScale::new(1, 1);
        for power in -109..=109 {
            let expected: f64 = format!("1e{power}").parse().expect("valid literal");
            assert_eq!(ten.power(power).map(f64::to_bits), Some(expected.to_bits()));
        }
        assert!(ten.power(110).is_none());
        assert!(ten.power(-110).is_none());

        let foot = DecimalScale::new(3_048, -4);
        // 3048^11 is below 2^128 and 3048^12 is above it.
        assert!(foot.power(11).is_some());
        assert!(foot.power(-11).is_some());
        assert!(foot.power(12).is_none());
        assert!(foot.power(i32::MIN).is_none());
        // A power of one needs no multiplication, however large the exponent.
        assert_eq!(DecimalScale::new(1, 0).power(i32::MIN), Some(1.0));
    }

    #[test]
    #[should_panic(expected = "does not fit the rounding kernel")]
    fn a_definition_outside_the_kernel_is_refused() {
        let _ = DecimalScale::new(1, 110).rounded();
    }
}
