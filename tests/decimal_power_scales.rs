//! A power of a decimal unit carries the nearest binary64 to its exact decimal scale.
//!
//! The oracle is Rust's float parser, which rounds a decimal literal to
//! nearest and shares no code with the scale computation under test.

use aequitas::{
    systems::si::{
        dimensions::{
            Acceleration, Angle, Area, Mass, Pressure, TemperatureDifference,
            ThermodynamicTemperature, Volume,
        },
        units::{
            Angstrom, Are, AstronomicalUnit, Bar, Barn, Centimeter, CubicCentimeter,
            CubicDecimeter, CubicMillimeter, Degree, DegreeFahrenheit, Fahrenheit, Foot, Gal, Gram,
            Hectare, Inch, Kilometer, Liter, LiterLowercase, Meter, Mile, Millimeter, Nanometer,
            NauticalMile, Pound, SquareCentimeter, SquareDecameter, SquareDecimeter,
            SquareHectometer, SquareKilometer, SquareMillimeter, Tonne, Yard,
        },
    },
    unit::{
        AffineUnit, LinearUnit, Power, Prefixed, Product, Unit,
        prefixes::{self, Deci, Micro, Milli, Nano},
    },
};
use typenum::{N1, N2, N3, P2, P3, P4};

fn nearest(decimal: &str) -> u64 {
    decimal
        .parse::<f64>()
        .expect("invariant: the literal is a valid float")
        .to_bits()
}

fn scale<U: LinearUnit<D>, D>() -> u64 {
    U::SCALE.to_bits()
}

#[test]
fn every_decimal_power_unit_is_the_nearest_double_to_its_decimal_value() {
    let cases = [
        (scale::<SquareMillimeter, Area>(), "1e-6", "mm²"),
        (scale::<SquareCentimeter, Area>(), "1e-4", "cm²"),
        (scale::<SquareDecimeter, Area>(), "1e-2", "dm²"),
        (scale::<SquareDecameter, Area>(), "1e2", "dam²"),
        (scale::<SquareHectometer, Area>(), "1e4", "hm²"),
        (scale::<SquareKilometer, Area>(), "1e6", "km²"),
        (scale::<CubicMillimeter, Volume>(), "1e-9", "mm³"),
        (scale::<CubicCentimeter, Volume>(), "1e-6", "cm³"),
        (scale::<CubicDecimeter, Volume>(), "1e-3", "dm³"),
    ];
    for (observed, decimal, symbol) in cases {
        assert_eq!(observed, nearest(decimal), "{symbol}");
    }
}

#[test]
fn units_that_predate_the_shared_mechanism_keep_their_literal_values() {
    assert_eq!(scale::<SquareCentimeter, Area>(), 1.0e-4_f64.to_bits());
    assert_eq!(scale::<CubicMillimeter, Volume>(), 1.0e-9_f64.to_bits());
}

#[test]
fn metric_power_spellings_denote_the_unit_they_alias() {
    assert_eq!(scale::<SquareDecameter, Area>(), scale::<Are, Area>());
    assert_eq!(scale::<SquareHectometer, Area>(), scale::<Hectare, Area>());
    assert_eq!(scale::<CubicDecimeter, Volume>(), scale::<Liter, Volume>());
    assert_eq!(
        scale::<CubicCentimeter, Volume>(),
        scale::<Prefixed<Milli, Liter>, Volume>()
    );
}

/// The result range the `Prefixed` and `Power` rustdoc guarantees.
const GUARANTEED_DECADE: i32 = 22;

fn nearest_decade(exponent: i32) -> u64 {
    nearest(&format!("1e{exponent}"))
}

#[test]
fn a_power_of_a_decimal_unit_is_rounded_once() {
    // 0.1 * 0.1 is one binary64 step above the nearest double to 0.01.
    assert_ne!((0.1_f64 * 0.1).to_bits(), nearest("1e-2"));
    assert_eq!(
        <Power<Prefixed<Deci, Meter>, P2> as Unit<Area>>::SCALE.to_bits(),
        nearest("1e-2")
    );
    assert_eq!(
        <Power<Centimeter, P3> as Unit<Volume>>::SCALE.to_bits(),
        nearest("1e-6")
    );
    assert_eq!(
        <Power<Kilometer, P3> as Unit<Volume>>::SCALE.to_bits(),
        nearest("1e9")
    );
    assert_eq!(
        <Power<Millimeter, N2> as Unit<_>>::SCALE.to_bits(),
        nearest("1e6")
    );
}

#[test]
fn a_power_of_a_non_decimal_unit_keeps_repeated_multiplication() {
    let degree = <Degree as LinearUnit<Angle>>::SCALE;
    assert_eq!(
        <Power<Degree, P2> as Unit<_>>::SCALE.to_bits(),
        (degree * degree).to_bits()
    );
}

macro_rules! assert_powers {
    ($($unit:ident: $square:literal, $cube:literal, $inverse:literal, $inverse_square:literal,
        $inverse_cube:literal;)+) => {
        $(
            for (power, observed, exact) in [
                (2, <Power<$unit, P2> as Unit<_>>::SCALE, $square),
                (3, <Power<$unit, P3> as Unit<_>>::SCALE, $cube),
                (-1, <Power<$unit, N1> as Unit<_>>::SCALE, $inverse),
                (-2, <Power<$unit, N2> as Unit<_>>::SCALE, $inverse_square),
                (-3, <Power<$unit, N3> as Unit<_>>::SCALE, $inverse_cube),
            ] {
                assert_eq!(observed.to_bits(), nearest(exact), "{}^{power}", stringify!($unit));
            }
        )+
    };
}

/// References from exact rational arithmetic on the definitions:
///
/// ```python
/// from fractions import Fraction
/// from decimal import Decimal, getcontext
/// getcontext().prec = 60
/// y = Fraction(Decimal("0.3048")) ** 3
/// format(Decimal(y.numerator) / Decimal(y.denominator), "f")  # 0.028316846592
/// ```
///
/// The positive powers are complete. The reciprocals do not end, and are cut
/// at 31 digits, which round to the same binary64 as the fraction.
#[test]
fn a_power_of_a_customary_unit_is_rounded_once() {
    // Two roundings leave the cubic foot one step above its definition.
    assert_ne!(
        (0.3048_f64 * (0.3048 * 0.3048)).to_bits(),
        nearest("0.028316846592")
    );
    assert_powers! {
        Inch: "0.00064516", "0.000016387064", "3.937007874015748031496062992126e+1",
            "1.550003100006200012400024800050e+3", "6.102374409473228395275688189172e+4";
        Foot: "0.09290304", "0.028316846592", "3.280839895013123359580052493438e+0",
            "1.076391041670972230833350555590e+1", "3.531466672148859025043801035400e+1";
        Yard: "0.83612736", "0.764554857984", "1.093613298337707786526684164479e+0",
            "1.195990046301080256481500617322e+0", "1.307950619314392231497704087185e+0";
        Mile: "2589988.110336", "4168181825.440579584", "6.213711922373339696174341843633e-4",
            "3.861021585424458472628811393731e-7", "2.399127585789277166739249901656e-10";
        NauticalMile: "3429904", "6352182208", "5.399568034557235421166306695464e-4",
            "2.915533495981228629139474457594e-7", "1.574262146858114810550472169327e-10";
        AstronomicalUnit: "22379522917973918490000", "3347928975810748964239359243000000",
            "6.684587122268445495995953370211e-12", "4.468370499519713749505896790957e-23",
            "2.986921189861369965011070702998e-34";
    }
    assert_eq!(
        <Power<Pound, P3> as Unit<_>>::SCALE.to_bits(),
        nearest("0.093324833049966713325053")
    );
}

/// `10^-27` and `10^-30` are past the 22 digits that one division reaches.
#[test]
fn a_decade_power_past_the_exact_doubles_is_rounded_once() {
    assert_powers! {
        Nanometer: "1e-18", "1e-27", "1e9", "1e18", "1e27";
        Angstrom: "1e-20", "1e-30", "1e10", "1e20", "1e30";
    }
}

/// The cube of the quettametre reaches 10^90, where repeated multiplication was
/// two steps off.
#[test]
fn a_power_of_any_prefixed_metre_is_rounded_once() {
    macro_rules! assert_prefixed_metres {
        ($($prefix:ident $exponent:literal),+) => {$(
            let exponent: i32 = $exponent;
            for (power, observed) in [
                (2, <Power<Prefixed<prefixes::$prefix, Meter>, P2> as Unit<Area>>::SCALE),
                (3, <Power<Prefixed<prefixes::$prefix, Meter>, P3> as Unit<Volume>>::SCALE),
                (-3, <Power<Prefixed<prefixes::$prefix, Meter>, N3> as Unit<_>>::SCALE),
            ] {
                assert_eq!(
                    observed.to_bits(),
                    nearest_decade(exponent * power),
                    "{}^{power}",
                    stringify!($prefix)
                );
            }
        )+};
    }
    assert_prefixed_metres!(
        Quetta 30, Ronna 27, Yotta 24, Zetta 21, Exa 18, Peta 15, Tera 12, Giga 9, Mega 6,
        Kilo 3, Hecto 2, Deca 1, Deci -1, Centi -2, Milli -3, Micro -6, Nano -9, Pico -12,
        Femto -15, Atto -18, Zepto -21, Yocto -24, Ronto -27, Quecto -30
    );
}

/// `Product` multiplies rounded scales, so the two spellings of a cubic foot
/// are one step apart (#303).
#[test]
fn a_product_of_customary_units_still_rounds_each_step() {
    let product = <Product<Product<Foot, Foot>, Foot> as Unit<Volume>>::SCALE.to_bits();
    let power = <Power<Foot, P3> as Unit<Volume>>::SCALE.to_bits();
    assert_eq!(product, power + 1);
}

#[test]
fn a_prefixed_decimal_unit_is_the_nearest_double_to_its_decade() {
    // 1e5 * 1e-6 and 1e-3 * 1e-9 each land one step off the exact decade.
    assert_ne!((1.0e5_f64 * 1.0e-6).to_bits(), nearest("1e-1"));
    assert_ne!((1.0e-3_f64 * 1.0e-9).to_bits(), nearest("1e-12"));
    assert_eq!(
        <Prefixed<Micro, Bar> as LinearUnit<Pressure>>::SCALE.to_bits(),
        nearest("1e-1")
    );
    assert_eq!(
        <Prefixed<Nano, Liter> as LinearUnit<Volume>>::SCALE.to_bits(),
        nearest("1e-12")
    );
}

#[test]
fn a_power_of_a_prefixed_decimal_unit_is_rounded_once() {
    assert_eq!(
        <Power<Prefixed<Micro, Bar>, P2> as Unit<_>>::SCALE.to_bits(),
        nearest("1e-2")
    );
    assert_eq!(
        <Power<Prefixed<Nano, Liter>, N1> as Unit<_>>::SCALE.to_bits(),
        nearest("1e12")
    );
    assert_eq!(
        <Power<Prefixed<Micro, Bar>, P4> as Unit<_>>::SCALE.to_bits(),
        nearest("1e-4")
    );
    assert_eq!(
        <Power<Prefixed<Nano, Tonne>, N3> as Unit<_>>::SCALE.to_bits(),
        nearest("1e18")
    );
}

/// A prefixed scale is the nearest double to its decade wherever the decade is
/// within the guaranteed range, whatever the operand exponents.
fn assert_prefixed_scale<
    Dimension,
    Root: LinearUnit<Dimension>,
    Composite: LinearUnit<Dimension>,
>(
    root_exponent: i32,
    prefix_exponent: i32,
) {
    assert_eq!(
        Root::SCALE.to_bits(),
        nearest_decade(root_exponent),
        "the root is 1e{root_exponent}"
    );
    let exponent = root_exponent + prefix_exponent;
    if exponent.abs() <= GUARANTEED_DECADE {
        assert_eq!(
            Composite::SCALE.to_bits(),
            nearest_decade(exponent),
            "1e{root_exponent} prefixed by 1e{prefix_exponent}"
        );
    }
}

macro_rules! assert_every_decimal_prefix {
    ($dimension:ty, $root:ty, $root_exponent:expr) => {
        assert_every_decimal_prefix!(@each $dimension, $root, $root_exponent;
            Quetta 30, Ronna 27, Yotta 24, Zetta 21, Exa 18, Peta 15, Tera 12, Giga 9, Mega 6,
            Kilo 3, Hecto 2, Deca 1, Deci -1, Centi -2, Milli -3, Micro -6, Nano -9, Pico -12,
            Femto -15, Atto -18, Zepto -21, Yocto -24, Ronto -27, Quecto -30);
    };
    (@each $dimension:ty, $root:ty, $root_exponent:expr; $($prefix:ident $exponent:literal),+) => {
        $(
            assert_prefixed_scale::<
                $dimension,
                $root,
                Prefixed<aequitas::unit::prefixes::$prefix, $root>,
            >($root_exponent, $exponent);
        )+
    };
}

#[test]
fn every_prefix_of_a_decimal_root_is_the_nearest_double_to_its_decade() {
    assert_every_decimal_prefix!(Mass, Gram, -3);
    assert_every_decimal_prefix!(Mass, Tonne, 3);
    assert_every_decimal_prefix!(Volume, Liter, -3);
    assert_every_decimal_prefix!(Volume, LiterLowercase, -3);
    assert_every_decimal_prefix!(Pressure, Bar, 5);
    assert_every_decimal_prefix!(Acceleration, Gal, -2);
    assert_every_decimal_prefix!(Area, Barn, -28);
}

#[test]
fn the_unicode_fahrenheit_marker_is_the_ascii_marker_under_another_symbol() {
    assert_eq!(
        <Fahrenheit as LinearUnit<TemperatureDifference>>::SYMBOL,
        "°F"
    );
    assert_eq!(
        scale::<Fahrenheit, TemperatureDifference>(),
        scale::<DegreeFahrenheit, TemperatureDifference>()
    );
    assert_eq!(
        <Fahrenheit as AffineUnit<ThermodynamicTemperature>>::SYMBOL,
        "°F"
    );
    assert_eq!(
        <Fahrenheit as AffineUnit<ThermodynamicTemperature>>::SCALE.to_bits(),
        <DegreeFahrenheit as AffineUnit<ThermodynamicTemperature>>::SCALE.to_bits()
    );
    assert_eq!(
        <Fahrenheit as AffineUnit<ThermodynamicTemperature>>::OFFSET.to_bits(),
        <DegreeFahrenheit as AffineUnit<ThermodynamicTemperature>>::OFFSET.to_bits()
    );
}
