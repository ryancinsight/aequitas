//! Quantities counted in a unit that the running program states (ADR 0025).
//!
//! What must not compile is in the documentation tests of
//! `aequitas::dimension::Local` and `aequitas::unit::LocalUnit`.

use core::mem::{align_of, size_of};

use aequitas::{
    Quantity,
    dimension::Local,
    systems::si::{
        dimensions::{self, Length},
        quantities,
        units::{
            Centimeter, Foot, Inch, Kilopascal, Meter, Microsecond, Millimeter, Pascal, Second,
        },
    },
    unit::{
        LinearUnit, LocalUnit, Power, PowerOf, Prefixed, Unit, prefixes::Micro, prefixes::Milli,
    },
};
use eunomia::Complex;
use typenum::{N1, P2, P3};

type MeshLength<T = f64> = Quantity<T, Local<Length>>;
type MeshArea<T = f64> = Quantity<T, Local<dimensions::Area>>;
type MeshVolume<T = f64> = Quantity<T, Local<dimensions::Volume>>;
type MeshHeight<T = f64> = Quantity<T, Local<dimensions::Position>>;
type PerMeshLength<T = f64> = Quantity<T, Local<dimensions::ReciprocalLength>>;

/// The parser rounds a decimal to nearest and shares no code with the crate.
fn nearest(decimal: &str) -> f64 {
    decimal.parse().expect("invariant: a valid float literal")
}

/// Binary64 steps between two positive numbers.
fn steps(left: f64, right: f64) -> u64 {
    left.to_bits().abs_diff(right.to_bits())
}

fn check<D: PowerOf<Length>>(
    unit: LocalUnit<Length>,
    scale: &str,
    wide: &str,
    (narrow, narrow_si): (f32, &str),
) {
    let one = Quantity::<f64, Local<D>>::from_base(1.0);
    let si = unit.to_si(one);
    assert_eq!(
        si.into_base().to_bits(),
        nearest(scale).to_bits(),
        "1 {unit}"
    );
    assert_eq!(unit.count(si), one, "1 {unit}");

    // One rounding of the scale and one of the product.
    let converted = unit.to_si(Quantity::<f64, Local<D>>::from_base(1234.5));
    assert_eq!(converted, Quantity::from_base(1234.5 * nearest(scale)));
    assert!(steps(converted.into_base(), nearest(wide)) <= 1, "{unit}");

    // Binary32 is the nearest to the exact product.
    let converted = unit.to_si(Quantity::<f32, Local<D>>::from_base(narrow));
    let expected: f32 = narrow_si.parse().expect("invariant: a valid float literal");
    assert_eq!(converted, Quantity::from_base(expected), "{narrow} {unit}");
    // A scale that is rounded to binary32 first misses it.
    let scale_in_f32: f32 = scale.parse().expect("invariant: a valid float literal");
    if unit != LocalUnit::of::<Meter>() {
        assert_ne!((narrow * scale_in_f32).to_bits(), expected.to_bits());
    }
}

macro_rules! conversions {
    ($($unit:ty: $($dimension:ident, $scale:literal, $wide:literal, $narrow:literal, $narrow_si:literal),+;)+) => {
        $($(
            check::<dimensions::$dimension>(
                LocalUnit::of::<$unit>(),
                $scale,
                $wide,
                ($narrow, $narrow_si),
            );
        )+)+
    };
}

/// Each row holds the exact scale, 1234.5 times it, and a count with its exact
/// product. All of them are complete decimals from Python:
///
/// ```python
/// from fractions import Fraction
/// from decimal import Decimal, getcontext
/// getcontext().prec = 80
/// scale = Fraction(Decimal("0.3048")) ** 3
/// product = Fraction(2469, 2) * scale
/// Decimal(product.numerator) / Decimal(product.denominator)  # 34.957147117824
/// ```
#[test]
fn a_length_an_area_and_a_volume_convert_with_the_exact_power_of_the_unit() {
    conversions! {
        Meter:
            Length, "1", "1234.5", 59.0, "59",
            Area, "1", "1234.5", 59.0, "59",
            Volume, "1", "1234.5", 59.0, "59";
        Centimeter:
            Length, "0.01", "12.345", 5.0, "0.05",
            Area, "0.0001", "0.12345", 3.0, "0.0003",
            Volume, "0.000001", "0.0012345", 59.0, "0.000059";
        Millimeter:
            Length, "0.001", "1.2345", 5.0, "0.005",
            Area, "0.000001", "0.0012345", 59.0, "0.000059",
            Volume, "0.000000001", "0.0000012345", 3.0, "0.000000003";
        Prefixed<Micro, Meter>:
            Length, "0.000001", "0.0012345", 59.0, "0.000059",
            Area, "0.000000000001", "0.0000000012345", 11.0, "0.000000000011",
            Volume, "0.000000000000000001", "0.0000000000000012345", 5.0, "0.000000000000000005";
        Inch:
            Length, "0.0254", "31.3563", 15.0, "0.381",
            Area, "0.00064516", "0.79645002", 3.0, "0.00193548",
            Volume, "0.000016387064", "0.020229830508", 7.0, "0.000114709448";
        Foot:
            Length, "0.3048", "376.2756", 11.0, "3.3528",
            Area, "0.09290304", "114.68880288", 43.0, "3.99483072",
            Volume, "0.028316846592", "34.957147117824", 15.0, "0.42475269888";
    }
    // Three rounded scales multiplied are not the scale of the cube.
    for (scale, cube) in [
        (0.01_f64, "0.000001"),
        (0.000_001, "0.000000000000000001"),
        (0.3048, "0.028316846592"),
    ] {
        assert_eq!(steps(scale * scale * scale, nearest(cube)), 1, "{scale}");
    }
}

/// The unit as a type is the reference: code that knows the unit when it is
/// written and code that reads it from a file have to agree to the last bit.
#[test]
fn a_unit_as_a_value_converts_as_the_unit_as_a_type_does() {
    fn agree<U: LinearUnit<Length>>()
    where
        Power<U, P2>: Unit<dimensions::Area>,
        Power<U, P3>: Unit<dimensions::Volume>,
    {
        let unit = LocalUnit::<Length>::of::<U>();
        for value in [9.0_f64, 0.1, 127.76, -42.735, 1.0e-7, 3.0e12, -0.0] {
            let length = quantities::Length::from_unit::<U>(value);
            assert_eq!(unit.to_si(MeshLength::from_base(value)), length);
            assert_eq!(
                unit.count(length).into_base().to_bits(),
                length.in_unit::<U>().to_bits()
            );
            let area = quantities::Area::from_unit::<Power<U, P2>>(value);
            assert_eq!(unit.to_si(MeshArea::from_base(value)), area);
            assert_eq!(
                unit.count(area),
                MeshArea::from_base(area.in_unit::<Power<U, P2>>())
            );
            let volume = quantities::Volume::from_unit::<Power<U, P3>>(value);
            assert_eq!(unit.to_si(MeshVolume::from_base(value)), volume);
            assert_eq!(
                unit.count(volume),
                MeshVolume::from_base(volume.in_unit::<Power<U, P3>>())
            );
        }
    }
    agree::<Millimeter>();
    agree::<Inch>();
    agree::<Foot>();
}

#[test]
fn a_round_trip_through_si_moves_a_count_by_at_most_one_step() {
    for unit in [
        LocalUnit::<Length>::of::<Millimeter>(),
        LocalUnit::of::<Inch>(),
        LocalUnit::of::<Foot>(),
    ] {
        for value in (1..=10_000).map(f64::from) {
            let back = unit.count(unit.to_si(MeshLength::from_base(value)));
            assert!(steps(back.into_base(), value) <= 1, "{value} {unit}");
            let back = unit.count(unit.to_si(MeshVolume::from_base(value)));
            assert!(steps(back.into_base(), value) <= 1, "{value} {unit}³");
        }
    }
    let metre = LocalUnit::<Length>::of::<Meter>();
    let value = MeshLength::from_base(0.1);
    assert_eq!(metre.count(metre.to_si(value)), value);
}

#[test]
fn arithmetic_keeps_the_marker_and_the_stored_number() {
    let (a, b) = (MeshLength::from_base(3.0), MeshLength::from_base(4.0));
    let mut sum: MeshLength = a + b;
    sum += a;
    sum -= b;
    assert_eq!(sum, MeshLength::from_base(6.0));
    assert_eq!(-(a - b), MeshLength::from_base(1.0));
    assert_eq!([a, b].iter().sum::<MeshLength>(), a + b);
    assert!(a < b);
    assert_eq!((-a).abs().max(b).min(a), a);

    let area: MeshArea = a * b;
    let volume: MeshVolume = area * a;
    assert_eq!(volume, MeshVolume::from_base(36.0));
    assert_eq!(volume / area, a);
    assert_eq!((a * a + b * b).sqrt(), MeshLength::from_base(5.0));
    assert_eq!(MeshVolume::from_base(27.0).cbrt(), a);
    assert_eq!(a.powi::<P3>(), MeshVolume::from_base(27.0));
    let per_length: PerMeshLength = b.reciprocal();
    assert_eq!(per_length, b.powi::<N1>());

    // Nothing is left to convert, so these are plain numbers.
    let ratio: quantities::Dimensionless = a / b;
    assert_eq!(ratio, quantities::Dimensionless::from_base(0.75));
    let cells: quantities::Dimensionless = a * per_length;
    assert_eq!(cells, ratio);
    let relative: MeshLength = b * ratio;
    assert_eq!(relative, a);
}

#[test]
fn a_number_scales_a_local_quantity() {
    let mut area = MeshArea::from_base(3.0_f64);
    area *= 4.0;
    area /= 2.0;
    assert_eq!(area, MeshArea::from_base(6.0));
    assert_eq!(0.5 * area, area / 2.0);
    assert_eq!(
        2.0_f32 * MeshLength::from_base(1.5_f32),
        MeshLength::from_base(3.0)
    );

    let mut phasor = Quantity::<_, Local<Length>>::from_base(Complex::new(1.0_f64, -2.0));
    phasor *= 2.0;
    assert_eq!(phasor * 0.5, Quantity::from_base(Complex::new(1.0, -2.0)));
    assert_eq!(phasor / 4.0, 0.25 * phasor);
}

#[test]
fn a_position_moves_by_a_local_length_and_converts_with_the_unit_of_length() {
    let floor = MeshHeight::from_base(10.0);
    let step = MeshLength::from_base(2.5);
    let mut ceiling: MeshHeight = floor + step;
    assert_eq!(ceiling, step + floor);
    ceiling += step;
    let height: MeshLength = ceiling - floor;
    assert_eq!(height, step + step);
    ceiling -= step;
    assert_eq!(ceiling - step, floor);

    let unit = LocalUnit::<Length>::of::<Millimeter>();
    let si = quantities::Position::from_unit::<Millimeter>(10.0);
    assert_eq!(unit.to_si(floor), si);
    assert_eq!(unit.count(si), floor);
}

/// A voxel spacing keeps its own algebra: an index offset turns it into a length.
#[test]
fn a_grid_spacing_keeps_its_index_algebra() {
    let spacing = Quantity::<f64, Local<dimensions::GridSpacing>>::from_base(0.5);
    let offset = quantities::IndexOffset::from_base(8.0);
    let extent: MeshLength = spacing * offset;
    assert_eq!(extent, MeshLength::from_base(4.0));
    let back: quantities::IndexOffset = extent / spacing;
    assert_eq!(back, offset);
    let unit = LocalUnit::<Length>::of::<Millimeter>();
    assert_eq!(
        unit.to_si(spacing),
        quantities::GridSpacing::from_unit::<Millimeter>(0.5)
    );
}

#[test]
fn a_unit_of_time_or_pressure_converts_its_own_dimension() {
    let unit = LocalUnit::<dimensions::Time>::of::<Microsecond>();
    let step = Quantity::<f64, Local<dimensions::Time>>::from_base(2.5);
    assert_eq!(
        unit.to_si(step),
        quantities::Time::from_unit::<Microsecond>(2.5)
    );

    let unit = LocalUnit::<dimensions::Pressure>::of::<Kilopascal>();
    let peak = quantities::Pressure::from_unit::<Pascal>(1500.0_f64);
    assert_eq!(unit.count(peak), Quantity::from_base(1.5));

    // Both units are left in a quotient of two, so neither converts it alone.
    let rate: Quantity<f64, Local<dimensions::Velocity>> = MeshLength::from_base(1.0) / step;
    let recovered: MeshLength = rate * step;
    assert_eq!(recovered, MeshLength::from_base(1.0));
}

#[test]
fn a_unit_is_its_scale_and_prints_its_symbol() {
    const TABLE: [(LocalUnit<Length>, &str); 2] = [
        (LocalUnit::of::<Millimeter>(), "millimeter"),
        (LocalUnit::of::<Inch>(), "inch"),
    ];
    let (millimetre, _) = TABLE[0];
    assert_eq!(millimetre, LocalUnit::of::<Prefixed<Milli, Meter>>());
    assert_ne!(millimetre, TABLE[1].0);
    assert_eq!(millimetre.symbol(), "mm");
    assert_eq!(
        format!("{millimetre:>4}|{millimetre:?}"),
        "  mm|LocalUnit(\"mm\")"
    );
    assert_eq!(
        LocalUnit::<dimensions::Time>::of::<Second>().to_string(),
        "s"
    );
}

#[test]
fn the_marker_takes_no_space_and_a_unit_takes_two_words() {
    assert_eq!(size_of::<Local<Length>>(), 0);
    assert_eq!(size_of::<MeshLength<f32>>(), size_of::<f32>());
    assert_eq!(align_of::<MeshLength<f32>>(), align_of::<f32>());
    assert_eq!(size_of::<MeshArea>(), size_of::<f64>());
    assert_eq!(size_of::<LocalUnit<Length>>(), 8 + size_of::<usize>());

    let raw = [1.0, 2.0, 3.0];
    let typed: &[MeshLength] = MeshLength::from_base_slice(&raw);
    assert_eq!(typed.as_ptr().cast::<f64>(), raw.as_ptr());
    assert_eq!(typed[2], MeshLength::from_base(3.0));
}
