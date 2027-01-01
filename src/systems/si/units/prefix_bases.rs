//! Eligible roots for decimal and binary prefixes.

use crate::{
    systems::si::constants::ELEMENTARY_CHARGE_DECIMAL,
    unit::{
        DecimalScale,
        private::{BinaryPrefixBase, DecimalPrefixBase},
    },
};

use super::{
    Ampere, ArcsecondAs, AtomicMassUnit, Bar, Barn, Becquerel, Bit, Byte, Candela, Celsius,
    Coulomb, Dalton, DegreeCelsius, ElectronVolt, Farad, Gal, Gram, Gray, Henry, Hertz, Joule,
    Katal, Kelvin, Liter, LiterLowercase, Lumen, Lux, Meter, Mole, Newton, Ohm, Pascal, Radian,
    Rayl, Second, Siemens, Sievert, Steradian, Tesla, Tonne, Var, Volt, VoltAmpere, Watt, Weber,
    non_si::DALTON_DECIMAL,
};

// Prefix roots are sealed here. Match their existing symbol and base scale,
// deriving bits from the canonical definitions rather than duplicating them.
const DECIMAL_ROOTS: [(&str, DecimalScale); 3] = [
    (ElectronVolt::SYMBOL, ELEMENTARY_CHARGE_DECIMAL),
    (Dalton::SYMBOL, DALTON_DECIMAL),
    (AtomicMassUnit::SYMBOL, DALTON_DECIMAL),
];

const fn same_symbol(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut i = 0;
    while i < left.len() {
        if left[i] != right[i] {
            return false;
        }
        i += 1;
    }
    true
}

const fn decimal_root(symbol: &str, scale: f64) -> Option<DecimalScale> {
    let mut result = None;
    let mut i = 0;
    while i < DECIMAL_ROOTS.len() {
        let (root_symbol, definition) = DECIMAL_ROOTS[i];
        if same_symbol(symbol, root_symbol) && scale.to_bits() == definition.rounded().to_bits() {
            assert!(result.is_none(), "ambiguous decimal prefix root");
            result = Some(definition);
        }
        i += 1;
    }
    result
}

pub(crate) const fn exact_decimal_prefix(symbol: &str, scale: f64, exponent: i32) -> Option<f64> {
    match decimal_root(symbol, scale) {
        Some(definition) => Some(definition.shifted(exponent).rounded()),
        None => None,
    }
}

macro_rules! prefix_bases {
    (@admitted) => { false };
    (@admitted exact) => { true };
    ($base:ident; $($unit:ident $(, $admitted:ident)?;)*) => {
        $(
            impl $base for $unit {
                const SYMBOL: &'static str = $unit::SYMBOL;
            }
            // Any future root sharing an opted-in key must be explicitly admitted.
            const _: () = assert!(
                decimal_root(<$unit as $base>::SYMBOL, $unit::SCALE).is_some()
                    == prefix_bases!(@admitted $($admitted)?)
            );
        )*
    };
}

prefix_bases! {
    DecimalPrefixBase;
    Meter;
    Gram;
    Second;
    Ampere;
    Kelvin;
    Mole;
    Candela;
    Radian;
    Steradian;
    Hertz;
    Newton;
    Pascal;
    Joule;
    Watt;
    Coulomb;
    Volt;
    Farad;
    Ohm;
    Siemens;
    Weber;
    Tesla;
    Henry;
    Celsius;
    Lumen;
    Lux;
    Becquerel;
    Gray;
    Sievert;
    Katal;
    ArcsecondAs;
    AtomicMassUnit, exact;
    Barn;
    Bar;
    Bit;
    Byte;
    Dalton, exact;
    ElectronVolt, exact;
    Gal;
    Liter;
    LiterLowercase;
    Tonne;
    Rayl;
    Var;
    VoltAmpere;
}

prefix_bases! {
    BinaryPrefixBase;
    Bit;
    Byte;
}

impl DecimalPrefixBase for DegreeCelsius {
    const SYMBOL: &'static str = <Celsius as DecimalPrefixBase>::SYMBOL;
}

const _: () = assert!(
    decimal_root(
        <DegreeCelsius as DecimalPrefixBase>::SYMBOL,
        DegreeCelsius::SCALE
    )
    .is_none()
);

#[cfg(test)]
const _: () = {
    // A partial key cannot admit an otherwise unrelated root.
    assert!(decimal_root("other", ElectronVolt::SCALE).is_none());
    assert!(decimal_root(ElectronVolt::SYMBOL, 1.0).is_none());
};
