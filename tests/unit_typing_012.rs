//! 0.12.0 capability laws, checked against SI definitions.
//!
//! Exponents come from `WireDimension`. Scales are compared by bits to the
//! defining expression. Affine and semantic splits that must not compile are
//! doctests on the quantity aliases.

use core::any::TypeId;
use core::f64::consts::LN_10;

use aequitas::dimension::{SemanticTag, WireDimension};
use aequitas::systems::si::levels::{
    AmplitudeLevel, AttenuationCoefficient, Decibel, DecibelPerCentimeter, DecibelPerMeter, Neper,
    NeperPerMeter, PowerLevel,
};
use aequitas::systems::si::quantities::{
    AbsolutePressure, CourantNumber, Dimensionless, DynamicViscosity, GaugePressure,
    KinematicViscosity, Length, MachNumber, MassDensity, Position, Pressure, PressureDifference,
    ReciprocalLength, ReynoldsNumber, Time, Velocity, VolumeFraction,
};
use aequitas::systems::si::units::{
    Bar, Meter, Millimeter, MillimeterOfMercury, Pascal, PoundPerSquareInch, StandardAtmosphere,
};
use aequitas::systems::si::{FractionError, dimensions};
use aequitas::unit::{CoordinateDescriptor, CoordinateKind, LinearUnit};

fn ulps(left: f64, right: f64) -> u64 {
    assert_eq!(
        left.is_sign_negative(),
        right.is_sign_negative(),
        "{left} vs {right}"
    );
    left.to_bits().abs_diff(right.to_bits())
}

#[test]
fn position_is_affine_length_with_a_pure_scale() {
    assert_eq!(
        <dimensions::Position as WireDimension>::EXPONENTS,
        <dimensions::Length as WireDimension>::EXPONENTS
    );
    assert_eq!(
        <dimensions::Position as WireDimension>::SEMANTICS,
        SemanticTag::Position
    );
    assert_eq!(
        <Millimeter as LinearUnit<dimensions::Position>>::SCALE.to_bits(),
        1.0e-3_f64.to_bits()
    );

    let millimetres = Position::from_unit::<Millimeter>(2.0_f64);
    assert!(ulps(millimetres.in_unit::<Meter>(), 0.002) <= 1);
    assert!(ulps(millimetres.in_unit::<Millimeter>(), 2.0) <= 1);
    // 1 m and 2 m are exact binary64 values, so the affine round trip is exact.
    let origin = Position::from_base(1.0_f64);
    let moved = origin + Length::from_base(2.0);
    let also = Length::from_base(2.0) + origin;
    assert_eq!(moved.into_base().to_bits(), 3.0_f64.to_bits());
    assert_eq!(moved, also);
    let displacement: Length = moved - origin;
    assert_eq!(displacement.into_base().to_bits(), 2.0_f64.to_bits());
    let back: Position = moved - displacement;
    assert_eq!(back.into_base().to_bits(), origin.into_base().to_bits());

    let point = CoordinateDescriptor::linear::<dimensions::Position, Meter>();
    let interval = CoordinateDescriptor::linear::<dimensions::Length, Meter>();
    assert_eq!(point.kind(), CoordinateKind::Point);
    assert_eq!(point.offset().map(f64::to_bits), Some(0.0_f64.to_bits()));
    assert_eq!(interval.kind(), CoordinateKind::Linear);
    assert_eq!(interval.offset(), None);
    assert_ne!(TypeId::of::<Position>(), TypeId::of::<Length>());
}

#[test]
fn absolute_and_gauge_pressure_follow_the_temperature_laws() {
    assert_eq!(
        <dimensions::AbsolutePressure as WireDimension>::EXPONENTS,
        [-1, 1, -2, 0, 0, 0, 0]
    );
    assert_eq!(
        <Pascal as LinearUnit<dimensions::AbsolutePressure>>::SCALE.to_bits(),
        1.0_f64.to_bits()
    );
    assert_eq!(
        <Pascal as LinearUnit<dimensions::PressureDifference>>::SCALE.to_bits(),
        1.0_f64.to_bits()
    );
    for (absolute, difference) in [
        (
            <Bar as LinearUnit<dimensions::AbsolutePressure>>::SCALE.to_bits(),
            <Bar as LinearUnit<dimensions::PressureDifference>>::SCALE.to_bits(),
        ),
        (
            <StandardAtmosphere as LinearUnit<dimensions::AbsolutePressure>>::SCALE.to_bits(),
            <StandardAtmosphere as LinearUnit<dimensions::PressureDifference>>::SCALE.to_bits(),
        ),
        (
            <PoundPerSquareInch as LinearUnit<dimensions::AbsolutePressure>>::SCALE.to_bits(),
            <PoundPerSquareInch as LinearUnit<dimensions::PressureDifference>>::SCALE.to_bits(),
        ),
        (
            <MillimeterOfMercury as LinearUnit<dimensions::AbsolutePressure>>::SCALE.to_bits(),
            <MillimeterOfMercury as LinearUnit<dimensions::PressureDifference>>::SCALE.to_bits(),
        ),
    ] {
        assert_eq!(absolute, difference);
    }
    assert_eq!(
        <Bar as LinearUnit<dimensions::AbsolutePressure>>::SCALE.to_bits(),
        <Bar as LinearUnit<dimensions::Pressure>>::SCALE.to_bits()
    );

    let atmosphere = AbsolutePressure::from_unit::<Pascal>(101_325.0_f64);
    let vapour = AbsolutePressure::from_unit::<Pascal>(3_000.0);
    let difference: PressureDifference = atmosphere - vapour;
    assert_eq!(difference.into_base().to_bits(), 98_325.0_f64.to_bits());
    let restored = difference.to_absolute(vapour);
    assert_eq!(
        restored.into_base().to_bits(),
        atmosphere.into_base().to_bits()
    );
    let gauge: GaugePressure =
        atmosphere.to_gauge(AbsolutePressure::from_unit::<Pascal>(101_325.0));
    assert_eq!(gauge.into_base().to_bits(), 0.0_f64.to_bits());
    // A gauge of +150 kPa against 101325 Pa absolute.
    let reading = GaugePressure::from_unit::<Pascal>(150_000.0_f64);
    let absolute = reading.to_absolute(AbsolutePressure::from_unit::<Pascal>(101_325.0_f64));
    assert_eq!(absolute.into_base().to_bits(), 251_325.0_f64.to_bits());
    assert_ne!(TypeId::of::<AbsolutePressure>(), TypeId::of::<Pressure>());
    assert_ne!(TypeId::of::<PressureDifference>(), TypeId::of::<Pressure>());
    let descriptor = CoordinateDescriptor::linear::<dimensions::AbsolutePressure, Pascal>();
    assert_eq!(descriptor.kind(), CoordinateKind::Point);
    assert_eq!(
        CoordinateDescriptor::linear::<dimensions::PressureDifference, Pascal>().kind(),
        CoordinateKind::Linear
    );
}

#[test]
fn volume_fraction_rejects_percent_confusion_and_groups_do_not_swap() {
    assert_eq!(
        VolumeFraction::try_new(f64::NAN),
        Err(FractionError::NonFinite)
    );
    assert_eq!(VolumeFraction::try_new(1.1), Err(FractionError::OutOfRange));
    assert_eq!(
        VolumeFraction::try_new(-0.01),
        Err(FractionError::OutOfRange)
    );
    let whole = VolumeFraction::try_new(1.0_f64).expect("endpoint");
    let empty = VolumeFraction::try_new(0.0_f64).expect("endpoint");
    assert_eq!(whole.to_percent().to_bits(), 100.0_f64.to_bits());
    assert_eq!(empty.into_base().to_bits(), 0.0_f64.to_bits());
    let hematocrit = VolumeFraction::try_from_percent(45.0_f64).expect("45 %");
    assert!(ulps(hematocrit.into_base(), 0.45) <= 1);
    assert!(ulps(hematocrit.to_percent(), 45.0) <= 1);
    let sum: VolumeFraction = hematocrit + hematocrit;
    assert!(ulps(sum.into_base(), 0.9) <= 1);
    assert_ne!(
        TypeId::of::<VolumeFraction>(),
        TypeId::of::<Dimensionless>()
    );
    assert_ne!(TypeId::of::<ReynoldsNumber>(), TypeId::of::<MachNumber>());

    let density = MassDensity::from_base(1_000.0_f64);
    let speed = Velocity::from_base(1.0);
    let diameter = Length::from_base(0.01);
    let viscosity = DynamicViscosity::from_base(0.001);
    let reynolds = ReynoldsNumber::from_dynamic(density, speed, diameter, viscosity);
    // Re = 1000 * 1 * 0.01 / 0.001 = 10_000.
    assert_eq!(reynolds.into_base().to_bits(), 10_000.0_f64.to_bits());
    let kinematic = KinematicViscosity::from_base(1.0e-6);
    let pipe = ReynoldsNumber::pipe(speed, diameter, kinematic);
    assert_eq!(pipe.into_base().to_bits(), 10_000.0_f64.to_bits());

    let mach = MachNumber::new(
        Velocity::from_base(150.0_f64),
        Velocity::from_base(300.0_f64),
    );
    assert_eq!(mach.into_base().to_bits(), 0.5_f64.to_bits());
    let courant = CourantNumber::new(
        Velocity::from_base(2.0_f64),
        Time::from_base(0.1_f64),
        Length::from_base(0.2_f64),
    );
    assert_eq!(courant.into_base().to_bits(), 1.0_f64.to_bits());

    let far = AbsolutePressure::from_base(150_000.0);
    let vapour = AbsolutePressure::from_base(100_000.0);
    let cavitation = aequitas::systems::si::quantities::CavitationNumber::from_absolute(
        far,
        vapour,
        MassDensity::from_base(1_000.0_f64),
        Velocity::from_base(10.0_f64),
    );
    // Δp = 50_000, ½ρu² = 50_000, σ = 1.
    assert_eq!(cavitation.into_base().to_bits(), 1.0_f64.to_bits());
}

#[test]
fn attenuation_converts_decibel_per_centimetre_to_neper_per_metre() {
    // 0.5 dB/cm as a power reading, then the amplitude coefficient used by exp(−αx).
    let power = AttenuationCoefficient::<f64, aequitas::systems::si::levels::PowerRatio>::from_unit::<
        DecibelPerCentimeter,
    >(0.5_f64);
    let amplitude = power.square_law_amplitude();
    let expected = 0.5 * LN_10 / 20.0 * 100.0;
    assert!(ulps(amplitude.in_unit::<NeperPerMeter>(), expected) <= 1);
    let coefficient: ReciprocalLength = amplitude.as_reciprocal_length();
    assert!(ulps(coefficient.into_base(), expected) <= 1);
    // One neper per metre is one reciprocal metre.
    let one = AttenuationCoefficient::from_unit::<NeperPerMeter>(1.0_f64);
    assert_eq!(
        one.as_reciprocal_length().into_base().to_bits(),
        1.0_f64.to_bits()
    );
    // One decibel per metre is ln(10)/20 neper per metre after the square law.
    let per_metre =
        AttenuationCoefficient::<f64, aequitas::systems::si::levels::PowerRatio>::from_unit::<
            DecibelPerMeter,
        >(1.0);
    assert!(
        ulps(
            per_metre.square_law_amplitude().in_unit::<NeperPerMeter>(),
            LN_10 / 20.0
        ) <= 1
    );
    // The level divided by a length is the same density.
    let level = PowerLevel::from_unit::<Decibel>(0.5_f64);
    let over_centimetre =
        level.per_length(Length::from_unit::<aequitas::systems::si::units::Centimeter>(1.0_f64));
    assert_eq!(
        over_centimetre.in_unit::<DecibelPerCentimeter>().to_bits(),
        power.in_unit::<DecibelPerCentimeter>().to_bits()
    );
    let recovered: PowerLevel = over_centimetre.over(Length::from_base(0.01));
    assert!(ulps(recovered.in_unit::<Decibel>(), 0.5) <= 1);
    let _amplitude_level: AmplitudeLevel = AmplitudeLevel::from_unit::<Neper>(1.0);
}
