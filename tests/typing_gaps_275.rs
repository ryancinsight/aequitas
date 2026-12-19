//! Unit, dimensional, and round-trip tests for #275 typing additions.

use core::any::TypeId;

use aequitas::dimension::WireDimension;
use aequitas::systems::si::dimensions;
use aequitas::systems::si::quantities::{
    Area, AreaPerMass, AreaPerTime, BeamFlexuralRigidity, DiffusionWeighting, Dimensionless,
    ElasticModulus, Intensity, KinematicViscosity, MassDiffusivity, ReciprocalMass,
    SecondMomentOfArea, ThermalDiffusivity, TimePerArea,
};
use aequitas::systems::si::units::{
    MeterToFourth, MilliwattPerSquareCentimeter, NewtonSquareMeter, Pascal, PerGram, PerKilogram,
    SecondPerSquareMeter, SecondPerSquareMillimeter, SquareCentimeter, SquareMeterPerKilogram,
    SquareMeterPerSecond, SquareMillimeterPerSecond, WattPerSquareCentimeter, WattPerSquareMeter,
};

#[test]
fn reciprocal_mass_combines_with_area_to_area_per_mass() {
    assert_eq!(
        <dimensions::ReciprocalMass as WireDimension>::EXPONENTS,
        [0, -1, 0, 0, 0, 0, 0]
    );
    let electrons_per_g = ReciprocalMass::from_unit::<PerGram>(3.0e23_f64);
    assert_eq!(
        electrons_per_g.in_unit::<PerKilogram>().to_bits(),
        3.0e26_f64.to_bits()
    );
    assert_eq!(
        electrons_per_g.in_unit::<PerGram>().to_bits(),
        3.0e23_f64.to_bits()
    );
    let cross_section = Area::from_unit::<SquareCentimeter>(2.0_f64);
    let mass_attenuation: AreaPerMass = cross_section * electrons_per_g;
    assert!((mass_attenuation.in_unit::<SquareMeterPerKilogram>() - 6.0e22).abs() <= 1.0e8);
}

#[test]
fn diffusion_weighting_and_diffusivity_units_compose_to_dimensionless() {
    assert_eq!(
        TypeId::of::<DiffusionWeighting>(),
        TypeId::of::<TimePerArea>()
    );
    assert_eq!(
        <dimensions::TimePerArea as WireDimension>::EXPONENTS,
        [-2, 0, 1, 0, 0, 0, 0]
    );
    let b = DiffusionWeighting::from_unit::<SecondPerSquareMillimeter>(1000.0_f64);
    assert_eq!(
        b.in_unit::<SecondPerSquareMeter>().to_bits(),
        1.0e9_f64.to_bits()
    );
    let d = MassDiffusivity::from_unit::<SquareMillimeterPerSecond>(1.0e-3_f64);
    assert!(
        d.in_unit::<SquareMeterPerSecond>()
            .to_bits()
            .abs_diff(1.0e-9_f64.to_bits())
            <= 1
    );

    let bd: Dimensionless = b * d;
    let db: Dimensionless = d * b;
    assert!((bd.into_base() - 1.0).abs() <= 1.0e-12);
    assert!((db.into_base() - 1.0).abs() <= 1.0e-12);
    let b_recovered: TimePerArea = bd / d;
    assert!((b_recovered.in_unit::<SecondPerSquareMillimeter>() - 1000.0).abs() <= 1.0e-9);

    let apt = AreaPerTime::from_unit::<SquareMillimeterPerSecond>(2.5_f64);
    let th = ThermalDiffusivity::from_unit::<SquareMillimeterPerSecond>(2.5_f64);
    let kv = KinematicViscosity::from_unit::<SquareMillimeterPerSecond>(2.5_f64);
    for value in [
        apt.in_unit::<SquareMeterPerSecond>(),
        th.in_unit::<SquareMeterPerSecond>(),
        kv.in_unit::<SquareMeterPerSecond>(),
    ] {
        assert!(value.to_bits().abs_diff(2.5e-6_f64.to_bits()) <= 1);
    }
}

#[test]
fn watt_per_square_centimeter_matches_milliwatt_and_si_intensity() {
    let beam = Intensity::from_unit::<WattPerSquareCentimeter>(2.5_f64);
    assert_eq!(
        beam.in_unit::<WattPerSquareMeter>().to_bits(),
        25_000.0_f64.to_bits()
    );
    assert_eq!(
        beam.in_unit::<MilliwattPerSquareCentimeter>().to_bits(),
        2_500.0_f64.to_bits()
    );
    let back = Intensity::from_unit::<MilliwattPerSquareCentimeter>(500.0_f64);
    assert_eq!(
        back.in_unit::<WattPerSquareCentimeter>().to_bits(),
        0.5_f64.to_bits()
    );
}

#[test]
fn second_moment_of_area_and_beam_flexural_rigidity() {
    assert_eq!(
        <dimensions::SecondMomentOfArea as WireDimension>::EXPONENTS,
        [4, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::BeamFlexuralRigidity as WireDimension>::EXPONENTS,
        [3, 1, -2, 0, 0, 0, 0]
    );
    let modulus = ElasticModulus::from_unit::<Pascal>(2.0e11_f64);
    let inertia = SecondMomentOfArea::from_unit::<MeterToFourth>(4.0e-6_f64);
    let rigidity: BeamFlexuralRigidity = modulus.beam_flexural_rigidity(inertia);
    let via_mul: BeamFlexuralRigidity = modulus * inertia;
    assert_eq!(
        rigidity.in_unit::<NewtonSquareMeter>().to_bits(),
        8.0e5_f64.to_bits()
    );
    assert_eq!(
        via_mul.in_unit::<NewtonSquareMeter>().to_bits(),
        8.0e5_f64.to_bits()
    );
}
