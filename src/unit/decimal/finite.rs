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
    // Beyond this bound the catalog has no declared definitions. 68 covers
    // the dalton's exponent -38 plus the smallest prefix, -30.
    const LIMIT: i32 = 68;

    pub(crate) const fn new(significand: u128, exponent: i32) -> Self {
        assert!(significand != 0 && significand < (1 << 64));
        assert!(exponent.unsigned_abs() <= Self::LIMIT.unsigned_abs());
        Self {
            significand,
            exponent,
        }
    }

    pub(crate) const fn shifted(self, exponent: i32) -> Self {
        Self::new(self.significand, self.exponent + exponent)
    }

    /// Round m·10^e directly, using the exact m·5^e and a carried power of two.
    pub(crate) const fn rounded(self) -> f64 {
        let mut numerator = Wide::new(self.significand);
        let mut denominator = Wide::new(1);
        let mut biased = 1023_u64;
        let mut remaining = self.exponent;
        while remaining > 0 {
            numerator = numerator.mul_five();
            biased += 1;
            remaining -= 1;
        }
        while remaining < 0 {
            denominator = denominator.mul_five();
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
        // The admitted range is strictly within the normal binary64 binades.
        f64::from_bits((biased << 52) | (mantissa - (1 << 52)))
    }
}

/// Two limbs are sufficient: a 64-bit significand times 5^68 is less
/// than 2^222. Normalization and the remainder comparison require at most
/// one additional bit. No generic wide-integer arithmetic is exposed.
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

    const fn mul_five(self) -> Self {
        let four = self.double().double();
        let (lo, carry) = four.lo.overflowing_add(self.lo);
        Self {
            hi: four.hi + self.hi + if carry { 1 } else { 0 },
            lo,
        }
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
            ]
        });
        let mut differences = std::vec::Vec::new();
        info_span!("act").in_scope(|| {
            for significand in significands {
                for exponent in -DecimalScale::LIMIT..=DecimalScale::LIMIT {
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
}
