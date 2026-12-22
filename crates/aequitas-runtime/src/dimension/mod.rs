mod exponent;
mod reflection;

use core::fmt;

pub use exponent::Exponent;
pub use reflection::StaticDimension;

const AXIS_SYMBOLS: [&str; 7] = ["m", "kg", "s", "A", "K", "mol", "cd"];

/// Exact SI powers in length, mass, time, current, temperature, amount and
/// luminous intensity order. Algebra acts independently on each axis.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct RuntimeDimension([Exponent; 7]);

impl RuntimeDimension {
    /// Construct from seven SI exponents in canonical axis order.
    #[must_use]
    pub const fn new(axes: [Exponent; 7]) -> Self {
        Self(axes)
    }

    /// The dimensionless vector (`0` on every SI axis).
    #[must_use]
    pub fn dimensionless() -> Self {
        Self(core::array::from_fn(|_| Exponent::zero()))
    }

    /// Whether every SI axis exponent is zero.
    #[must_use]
    pub fn is_dimensionless(&self) -> bool {
        self.0.iter().all(Exponent::is_zero)
    }

    /// Reflect the seven exponents of a static Aequitas dimension.
    #[must_use]
    pub fn of<D: StaticDimension>() -> Self {
        D::runtime_dimension()
    }

    /// Borrow the canonical exponents.
    #[must_use]
    pub const fn axes(&self) -> &[Exponent; 7] {
        &self.0
    }

    /// Multiplying quantities adds their exponents.
    #[must_use]
    pub fn product(&self, rhs: &Self) -> Self {
        Self(core::array::from_fn(|i| {
            Exponent(&self.0[i].0 + &rhs.0[i].0)
        }))
    }

    /// Dividing quantities subtracts their exponents.
    #[must_use]
    pub fn quotient(&self, rhs: &Self) -> Self {
        Self(core::array::from_fn(|i| {
            Exponent(&self.0[i].0 - &rhs.0[i].0)
        }))
    }

    /// Reciprocal dimension (negates every exponent).
    #[must_use]
    pub fn recip(&self) -> Self {
        Self(core::array::from_fn(|i| Exponent(-&self.0[i].0)))
    }

    /// Raising a quantity to a rational power multiplies each exponent by it.
    #[must_use]
    pub fn power(&self, power: &Exponent) -> Self {
        Self(core::array::from_fn(|i| Exponent(&self.0[i].0 * &power.0)))
    }
}

impl fmt::Display for RuntimeDimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut wrote = false;
        for (symbol, exp) in AXIS_SYMBOLS.iter().zip(&self.0) {
            if exp.is_zero() {
                continue;
            }
            if wrote {
                f.write_str("·")?;
            }
            f.write_str(symbol)?;
            if exp != &Exponent::one() {
                write!(f, "^{exp}")?;
            }
            wrote = true;
        }
        if !wrote {
            f.write_str("1")?;
        }
        Ok(())
    }
}
