//! Type-identity, quotient, and unit-conversion checks for force densities (#268).

use core::any::TypeId;

use aequitas::systems::si::dimensions;
use aequitas::systems::si::quantities::{
    Area, EnergyPerArea, Force, ForcePerArea, ForcePerLength, ForcePerVolume, Length, Pressure,
    PressureGradient, SpringStiffness, SurfaceTension, Volume,
};
use aequitas::systems::si::units::{
    KilonewtonPerCubicMeter, KilonewtonPerMeter, NewtonPerCubicMeter, NewtonPerMeter, Pascal,
};
use aequitas::unit::LinearUnit;

#[test]
fn force_quotients_match_named_force_density_aliases() {
    let force = Force::from_base(12.0_f64);
    let length = Length::from_base(3.0_f64);
    let area = Area::from_base(4.0_f64);
    let volume = Volume::from_base(2.0_f64);

    let line_load: ForcePerLength = force / length;
    let traction: ForcePerArea = force / area;
    let body_force: ForcePerVolume = force / volume;

    assert_eq!(line_load.into_base().to_bits(), 4.0_f64.to_bits());
    assert_eq!(traction.into_base().to_bits(), 3.0_f64.to_bits());
    assert_eq!(body_force.into_base().to_bits(), 6.0_f64.to_bits());

    assert_eq!(
        TypeId::of::<ForcePerLength>(),
        TypeId::of::<EnergyPerArea>()
    );
    assert_eq!(TypeId::of::<ForcePerArea>(), TypeId::of::<Pressure>());
    assert_eq!(
        TypeId::of::<ForcePerVolume>(),
        TypeId::of::<PressureGradient>()
    );

    assert_ne!(
        TypeId::of::<ForcePerLength>(),
        TypeId::of::<SpringStiffness>()
    );
    assert_ne!(
        TypeId::of::<ForcePerLength>(),
        TypeId::of::<SurfaceTension>()
    );
}

#[test]
fn body_force_adds_with_pressure_gradient_and_units_convert() {
    let body_force = ForcePerVolume::from_unit::<KilonewtonPerCubicMeter>(9.5_f64);
    let gradient = PressureGradient::from_base(500.0_f64);
    let momentum_source: ForcePerVolume = body_force + gradient;
    assert_eq!(
        momentum_source.in_unit::<NewtonPerCubicMeter>().to_bits(),
        10_000.0_f64.to_bits()
    );

    let line_load = ForcePerLength::from_unit::<KilonewtonPerMeter>(2.5_f64);
    assert_eq!(
        line_load.in_unit::<NewtonPerMeter>().to_bits(),
        2_500.0_f64.to_bits()
    );

    let traction = ForcePerArea::from_unit::<Pascal>(1_500.0_f64);
    assert_eq!(traction.into_base().to_bits(), 1_500.0_f64.to_bits());

    assert_eq!(
        <NewtonPerMeter as LinearUnit<dimensions::ForcePerLength>>::SYMBOL,
        "N/m"
    );
    assert_eq!(
        <KilonewtonPerMeter as LinearUnit<dimensions::ForcePerLength>>::SYMBOL,
        "kN/m"
    );
    assert_eq!(
        <NewtonPerCubicMeter as LinearUnit<dimensions::ForcePerVolume>>::SYMBOL,
        "N/m³"
    );
    assert_eq!(
        <KilonewtonPerCubicMeter as LinearUnit<dimensions::ForcePerVolume>>::SYMBOL,
        "kN/m³"
    );
}
