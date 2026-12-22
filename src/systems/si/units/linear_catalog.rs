//! Named linear units. The first dimension governs compound expressions.
//! Additional dimensions after `|` grant only the listed conversions.

macro_rules! linear_reading {
    ($name:ident, $dimension:ident) => {
        impl crate::unit::LinearUnit<crate::systems::si::dimensions::$dimension> for $name {
            const SYMBOL: &'static str = $name::SYMBOL;
            const SCALE: f64 = $name::SCALE;
        }
    };
}

macro_rules! linear_units {
    ($(
        $(#[$doc:meta])*
        $name:ident, $dimension:ident $(| $other:ident)*, $symbol:literal, $scale:expr;
    )*) => {
        $(
            $(#[$doc])*
            #[derive(Clone, Copy, Debug, Default)]
            pub struct $name;
            impl crate::unit::private::Sealed for $name {}
            impl crate::unit::private::Named for $name {
                const UNIT_SCALE: f64 = $name::SCALE;
            }
            impl crate::unit::UnitDimension for $name {
                type Dimension = crate::systems::si::dimensions::$dimension;
            }
            impl $name {
                /// Unit abbreviation shared by all readings of this marker.
                pub const SYMBOL: &'static str = $symbol;
                /// Size of one unit in SI base units, excluding any affine offset.
                pub const SCALE: f64 = $scale;
            }
            linear_reading!($name, $dimension);
            $(linear_reading!($name, $other);)*
        )*
    };
}
