//! Regression and coverage tests for PR 3 ergonomics, units, and domain types.

use std::collections::HashSet;

use aequitas::dimension::{Bit1, Dimension, Positive, Zero};
use aequitas::quantity::Quantity;
use aequitas::systems::ct::{HuDifference, ShiftedCtNumber, StandardHu};
use aequitas::systems::si::levels::{
    AmplitudeLevel, AttenuationCoefficient, AttenuationSlope, Decibel,
    DecibelPerCentimeterMegahertz, LogarithmicUnit, Neper, NeperPerMeter,
};
use aequitas::systems::si::quantities::{
    Area, Dimensionless, ElasticModulus, EnergyDensity, GridSpacing, IndexOffset, IndexPosition,
    Length, NormalizedFrequency, Position, ReciprocalLength, ReciprocalVolume, ReynoldsNumber,
    SampleRate, SpringStiffness,
};
use aequitas::systems::si::units::{
    Celsius, JoulePerMilliliter, Kilohertz, KilonewtonPerMeter, Megahertz, Meter, One,
    PerCubicMeter, PoundPerSquareInch,
};
use aequitas::unit::CoordinateDescriptor;

#[test]
fn affine_sub_assign_and_index_algebra() {
    let mut pos = Position::from_origin(Length::from_base(10.0_f64));
    pos -= Length::from_base(3.0);
    assert_eq!(
        pos.offset_from_origin().into_base().to_bits(),
        7.0_f64.to_bits()
    );

    let mut idx =
        IndexPosition::from_origin(IndexOffset::from_value(Dimensionless::from_base(5.0_f64)));
    idx -= IndexOffset::from_base(2.0);
    assert_eq!(
        idx.offset_from_origin().into_base().to_bits(),
        3.0_f64.to_bits()
    );

    let off = IndexOffset::from_base(6.0_f64);
    let ratio: Dimensionless = off / IndexOffset::from_base(2.0);
    assert_eq!(ratio.into_base().to_bits(), 3.0_f64.to_bits());
    assert_eq!(
        (off * Dimensionless::from_base(2.0)).into_base().to_bits(),
        12.0_f64.to_bits()
    );
    assert_eq!(
        (Dimensionless::from_base(2.0) * off).into_base().to_bits(),
        12.0_f64.to_bits()
    );
    assert_eq!(
        (off / Dimensionless::from_base(2.0)).into_base().to_bits(),
        3.0_f64.to_bits()
    );

    let sp = GridSpacing::from_base(0.5_f64);
    let sp_ratio: Dimensionless = sp / GridSpacing::from_base(0.25);
    assert_eq!(sp_ratio.into_base().to_bits(), 2.0_f64.to_bits());
    assert_eq!(
        (sp * Dimensionless::from_base(4.0)).into_base().to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        (Dimensionless::from_base(4.0) * sp).into_base().to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        (sp / Dimensionless::from_base(2.0)).into_base().to_bits(),
        0.25_f64.to_bits()
    );
    let pixel_area: Area = sp * sp;
    assert_eq!(pixel_area.into_base().to_bits(), 0.25_f64.to_bits());
}

#[test]
fn hash_native_dimension_display_clamp_and_sum() {
    type NativeLength = Dimension<Positive<Bit1<Zero>>, Zero, Zero, Zero, Zero, Zero, Zero>;
    let mut set = HashSet::new();
    set.insert(Length::from_base(10_u64));
    assert!(set.contains(&Length::from_base(10_u64)));
    let _ = Quantity::<u64, aequitas::systems::si::dimensions::Length>::from_base(10_u64);
    let _ = CoordinateDescriptor::linear::<aequitas::systems::si::dimensions::Length, Meter>();

    let dim = NativeLength::default();
    assert_eq!(dim, dim.clone());

    let l = Length::from_base(1234.5_f64);
    let disp = l.display(Meter);
    let cloned = disp.clone();
    assert_eq!(format!("{disp:.1e}"), "1.2e3 m");
    assert_eq!(format!("{cloned:.1e}"), "1.2e3 m");
    assert_eq!(format!("{cloned:.1E}"), "1.2E3 m");
    let t = aequitas::systems::si::quantities::ThermodynamicTemperature::from_base(310.15_f64);
    assert_eq!(format!("{:.1}", t.display_affine(Celsius)), "37.0 °C");

    assert_eq!(
        Length::from_base(10.0_f64)
            .clamp(Length::from_base(2.0), Length::from_base(5.0))
            .into_base()
            .to_bits(),
        5.0_f64.to_bits()
    );
    assert!(Length::from_base(1.0_f64).is_finite());
    assert!(Length::from_base(f64::NAN).is_nan());

    let values = [
        Length::from_base(1.0_f64),
        Length::from_base(2.0),
        Length::from_base(3.0),
    ];
    let total: Length = values.iter().sum();
    assert_eq!(total.into_base().to_bits(), 6.0_f64.to_bits());
}

#[test]
fn missing_units_calendar_levels_and_ct_additions() {
    assert_eq!(
        ReciprocalVolume::from_unit::<PerCubicMeter>(2.0_f64)
            .into_base()
            .to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        SampleRate::from_unit::<Kilohertz>(1.0_f64)
            .into_base()
            .to_bits(),
        1000.0_f64.to_bits()
    );
    assert_eq!(
        SampleRate::from_unit::<Megahertz>(1.0_f64)
            .into_base()
            .to_bits(),
        1_000_000.0_f64.to_bits()
    );
    assert_eq!(
        EnergyDensity::from_unit::<JoulePerMilliliter>(1.0_f64)
            .into_base()
            .to_bits(),
        1_000_000.0_f64.to_bits()
    );
    assert_eq!(
        SpringStiffness::from_unit::<KilonewtonPerMeter>(2.0_f64)
            .into_base()
            .to_bits(),
        2000.0_f64.to_bits()
    );
    assert!(ElasticModulus::from_unit::<PoundPerSquareInch>(1.0_f64).into_base() > 6894.0);
    assert_eq!(
        NormalizedFrequency::from_unit::<One>(0.25_f64)
            .into_base()
            .to_bits(),
        0.25_f64.to_bits()
    );
    assert_eq!(
        ReynoldsNumber::from_unit::<One>(42.0_f64)
            .into_base()
            .to_bits(),
        42.0_f64.to_bits()
    );

    let l1 = AmplitudeLevel::from_unit::<Neper>(1.0_f64);
    let l2 = AmplitudeLevel::from_unit::<Neper>(2.0_f64);
    assert_eq!((l1 + l2).into_natural_log().to_bits(), 3.0_f64.to_bits());
    assert_eq!((l2 - l1).as_natural_log().to_bits(), 1.0_f64.to_bits());
    assert_eq!((-l1).into_natural_log().to_bits(), (-1.0_f64).to_bits());
    assert!(l1 < l2);

    let coeff =
        AttenuationCoefficient::from_reciprocal_length(ReciprocalLength::from_base(0.5_f64));
    assert_eq!(
        coeff.in_unit::<NeperPerMeter>().to_bits(),
        0.5_f64.to_bits()
    );
    let slope = AttenuationSlope::from_unit::<DecibelPerCentimeterMegahertz>(0.5_f64);
    assert_eq!(
        (slope + slope)
            .in_unit::<DecibelPerCentimeterMegahertz>()
            .to_bits(),
        1.0_f64.to_bits()
    );
    let _ = Decibel::SYMBOL;

    assert_eq!(StandardHu::DESCRIPTOR, StandardHu::<f64>::DESCRIPTOR);
    assert_eq!(
        HuDifference::<f64>::zero().into_hu().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        HuDifference::try_from_hu(-5.0_f64)
            .expect("finite")
            .abs()
            .into_hu()
            .to_bits(),
        5.0_f64.to_bits()
    );
    assert_eq!(
        format!("{}", StandardHu::try_from_hu(0.0_f64).expect("finite")),
        "0 HU"
    );
    assert_eq!(
        format!("{}", HuDifference::try_from_hu(10.0_f64).expect("finite")),
        "10 ΔHU"
    );
    assert_eq!(
        format!(
            "{}",
            ShiftedCtNumber::try_from_number(1000.0_f64).expect("finite")
        ),
        "1000 CT"
    );
}
