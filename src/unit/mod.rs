//! Unit contracts.

mod affine;
mod coordinate;
mod decimal;
mod expression;
mod linear;
mod local;
mod power;
pub mod prefixes;
mod product;
mod quotient;

pub use affine::AffineUnit;
pub use coordinate::{CoordinateDescriptor, CoordinateKind, CoordinateWireError};
pub(crate) use decimal::DecimalScale;
pub use expression::{Unit, UnitDimension};
pub use linear::LinearUnit;
pub use local::{LocalUnit, PowerOf};
pub use power::Power;
pub use prefixes::Prefixed;
pub use product::Product;
pub use quotient::Quotient;

pub(crate) mod private {
    pub trait Sealed {}
    pub trait Named: Sealed + super::UnitDimension {
        // Prefix construction needs the magnitude without selecting a reading.
        const UNIT_SCALE: f64;
    }
    pub trait DecimalPrefixBase: Named {
        const SYMBOL: &'static str;
    }
    pub trait BinaryPrefixBase: Named {
        const SYMBOL: &'static str;
    }
}
