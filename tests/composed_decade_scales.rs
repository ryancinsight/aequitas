//! `Product` and `Quotient` spellings of a decade unit carry the same scale
//! as the named unit and its `Power` spelling (#217).
//!
//! The oracle is Rust's float parser, which rounds a decimal literal to
//! nearest and shares no code with the scale computation under test.

use aequitas::{
    systems::si::{
        dimensions::{Area, Intensity, MassDensity, Volume},
        units::{
            Centimeter, Gram, GramPerCubicCentimeter, Meter, SquareDecimeter, Watt,
            WattPerSquareMeter,
        },
    },
    unit::{Power, Prefixed, Product, Quotient, Unit, prefixes::Deci},
};
use typenum::{P2, P3};

type Decimeter = Prefixed<Deci, Meter>;

fn nearest(decimal: &str) -> u64 {
    decimal
        .parse::<f64>()
        .expect("invariant: the literal is a valid float")
        .to_bits()
}

fn scale<U: Unit<D>, D>() -> u64 {
    U::SCALE.to_bits()
}

#[test]
fn every_spelling_of_a_decade_unit_has_one_scale() {
    let square = nearest("1e-2");
    assert_eq!(scale::<Product<Decimeter, Decimeter>, Area>(), square);
    assert_eq!(scale::<Power<Decimeter, P2>, Area>(), square);
    assert_eq!(scale::<SquareDecimeter, Area>(), square);

    let cube = nearest("1e-6");
    assert_eq!(
        scale::<Product<Product<Centimeter, Centimeter>, Centimeter>, Volume>(),
        cube
    );
    assert_eq!(scale::<Power<Centimeter, P3>, Volume>(), cube);

    let density = nearest("1e3");
    assert_eq!(
        scale::<Quotient<Gram, Product<Product<Centimeter, Centimeter>, Centimeter>>, MassDensity>(
        ),
        density
    );
    assert_eq!(
        scale::<Quotient<Gram, Power<Centimeter, P3>>, MassDensity>(),
        density
    );
    assert_eq!(scale::<GramPerCubicCentimeter, MassDensity>(), density);

    assert_eq!(
        scale::<Quotient<Watt, Product<Decimeter, Decimeter>>, Intensity>(),
        nearest("1e2")
    );
    assert_eq!(
        scale::<Quotient<Watt, Product<Meter, Meter>>, Intensity>(),
        scale::<WattPerSquareMeter, Intensity>()
    );
}
