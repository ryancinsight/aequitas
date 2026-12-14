//! Every additive semantic marker admits `+`, `-`, `+=` and `-=` and keeps
//! its marker through them (#213, ADR 0005).
//!
//! Each line names the quantity alias, so a marker that loses additivity is
//! a compile error here, and the returned type is checked by annotation.

use aequitas::systems::si::quantities::{
    Activity, ActivityConcentration, Angle, AngularAcceleration, AngularMomentum, AngularVelocity,
    DecayConstant, DoseEquivalent, DoseEquivalentRate, FlexuralRigidity, Information, Length,
    Luminance, LuminousFlux, MassDiffusivity, MassFlowRate, MechanicalImpedance,
    MolarConcentration, OpticalPower, Radiance, RadiantIntensity, RadiationExposure, ReactivePower,
    ReciprocalVolume, SolidAngle, SpringStiffness, Stress, SurfaceTension, TemperatureDifference,
    Torque, TurnoverRate,
};
use aequitas::systems::si::quantities::{
    AngularWavenumber, ApparentPower, ElasticModulus, FirstOrderRateConstant,
};

macro_rules! additive {
    ($($quantity:ident),+ $(,)?) => {
        $({
            let one = $quantity::from_base(1.0_f64);
            let two = $quantity::from_base(2.0_f64);
            let sum: $quantity = one + two;
            let difference: $quantity = two - one;
            let mut accumulated: $quantity = one;
            accumulated += two;
            accumulated -= one;
            assert_eq!(sum.into_base().to_bits(), 3.0_f64.to_bits(), stringify!($quantity));
            assert_eq!(difference.into_base().to_bits(), 1.0_f64.to_bits());
            assert_eq!(accumulated.into_base().to_bits(), 2.0_f64.to_bits());
        })+
    };
}

#[test]
fn every_linear_marker_adds_and_subtracts_like_values() {
    additive!(
        Length,
        Angle,
        ReciprocalVolume,
        MolarConcentration,
        Stress,
        MassFlowRate,
        AngularMomentum,
        SpringStiffness,
        MechanicalImpedance,
        FlexuralRigidity,
        SurfaceTension,
        MassDiffusivity,
        OpticalPower,
        Activity,
        ActivityConcentration,
        DecayConstant,
        TurnoverRate,
        DoseEquivalent,
        DoseEquivalentRate,
        RadiationExposure,
        SolidAngle,
        LuminousFlux,
        Luminance,
        Torque,
        AngularVelocity,
        AngularAcceleration,
        RadiantIntensity,
        Radiance,
        ReactivePower,
        Information,
        TemperatureDifference,
        FirstOrderRateConstant,
        ApparentPower,
        AngularWavenumber,
        ElasticModulus,
    );
}
