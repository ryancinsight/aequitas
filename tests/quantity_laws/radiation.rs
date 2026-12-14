//! Radiation-law values: decay, inverse square, Beer–Lambert, SAR and dose.

use aequitas::systems::si::{
    quantities::{
        AbsorbedDose, Activity, DecayConstant, Dimensionless, Intensity, Length, MassDensity,
        Power, RadiantIntensity, ReciprocalLength, Time, VolumetricPowerDensity,
    },
    units::{
        Becquerel, Centimeter, Gray, KilogramPerCubicMeter, Meter, Second, Watt, WattPerSquareMeter,
    },
};

#[test]
fn decayed_activity_matches_closed_form() {
    let activity = Activity::from_unit::<Becquerel>(1_000.0_f64);
    let lambda = DecayConstant::from_base(0.1_f64);
    let time = Time::from_unit::<Second>(10.0_f64);

    let remaining = activity.decayed(lambda, time);
    let want = 1_000.0 * (-1.0_f64).exp();

    assert!((remaining.into_base() - want).abs() <= 1e-9 * want.abs());
}

#[test]
fn decayed_activity_halves_over_one_half_life() {
    let activity = Activity::from_unit::<Becquerel>(1_000.0_f64);
    let half_life = Time::from_unit::<Second>(6.0_f64 * 3_600.0);
    let lambda = DecayConstant::from_half_life(half_life);

    let remaining = activity.decayed(lambda, half_life);

    assert!((remaining.into_base() - 500.0).abs() <= 1e-9);
}

#[test]
fn inverse_square_from_is_independent_of_the_distance_unit() {
    // 100 W/m² read at 10 cm falls to 25 W/m² at 20 cm (#255): the old
    // hidden 1 m reference gave 2500 W/m².
    let intensity = Intensity::from_unit::<WattPerSquareMeter>(100.0_f64);

    let at_twenty = intensity.inverse_square_from(
        Length::from_unit::<Centimeter>(10.0_f64),
        Length::from_unit::<Centimeter>(20.0_f64),
    );
    let in_meters = intensity.inverse_square_from(
        Length::from_unit::<Meter>(0.1_f64),
        Length::from_unit::<Meter>(0.2_f64),
    );

    assert!((at_twenty.into_base() - 25.0).abs() <= 1e-12);
    assert_eq!(
        at_twenty.into_base().to_bits(),
        in_meters.into_base().to_bits()
    );
}

#[test]
#[allow(deprecated)]
fn deprecated_inverse_square_keeps_its_one_meter_reference() {
    let intensity = Intensity::from_unit::<WattPerSquareMeter>(100.0_f64);

    let at_two = intensity.inverse_square(Length::from_unit::<Meter>(2.0_f64));

    assert_eq!(at_two.into_base().to_bits(), 25.0_f64.to_bits());
}

#[test]
fn isotropic_point_source_spreads_over_a_sphere() {
    let power = Power::from_unit::<Watt>(4.0 * core::f64::consts::PI * 100.0_f64);

    let irradiance: Intensity = power.isotropic_irradiance(Length::from_unit::<Meter>(10.0_f64));

    assert!((irradiance.into_base() - 1.0).abs() <= 1e-12);
}

#[test]
fn radiant_intensity_falls_off_as_inverse_square() {
    let source = RadiantIntensity::from_base(50.0_f64);

    let irradiance: Intensity = source.irradiance_at(Length::from_unit::<Meter>(5.0_f64));

    assert_eq!(irradiance.into_base().to_bits(), 2.0_f64.to_bits());
}

#[test]
fn beer_lambert_matches_closed_form() {
    use aequitas::systems::si::units::PerMeter;
    let intensity = Intensity::from_unit::<WattPerSquareMeter>(100.0_f64);
    let attenuation = ReciprocalLength::from_unit::<PerMeter>(0.5_f64);

    let transmitted = intensity.beer_lambert(attenuation, Length::from_unit::<Meter>(2.0_f64));
    let want = 100.0 * (-1.0_f64).exp();

    assert!((transmitted.into_base() - want).abs() <= 1e-9 * want.abs());
}

#[test]
fn sar_and_dose_chain_matches_closed_form() {
    use aequitas::systems::si::{
        quantities::SpecificAbsorptionRate,
        units::{GrayPerSecond, Second as SecondUnit, WattPerCubicMeter, WattPerKilogram},
    };
    let deposition = VolumetricPowerDensity::from_unit::<WattPerCubicMeter>(2_000.0_f64);
    let density = MassDensity::from_unit::<KilogramPerCubicMeter>(1_000.0_f64);

    let sar: SpecificAbsorptionRate = deposition.specific_absorption_rate(density);
    assert_eq!(
        sar.in_unit::<WattPerKilogram>().to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(sar.in_unit::<GrayPerSecond>().to_bits(), 2.0_f64.to_bits());

    let dose: AbsorbedDose = sar.absorbed_dose(Time::from_unit::<SecondUnit>(60.0_f64));
    assert_eq!(dose.in_unit::<Gray>().to_bits(), 120.0_f64.to_bits());
}

#[test]
fn dose_equivalent_scales_by_quality_factor() {
    use aequitas::systems::si::{quantities::DoseEquivalent, units::Sievert};
    let dose = AbsorbedDose::from_unit::<Gray>(1.0_f64);
    let quality = Dimensionless::from_base(20.0_f64);

    let equivalent = DoseEquivalent::from_absorbed_dose(dose, quality);

    assert_eq!(
        equivalent.in_unit::<Sievert>().to_bits(),
        20.0_f64.to_bits()
    );
}

#[test]
fn optical_depth_is_attenuation_times_path() {
    use aequitas::systems::si::units::PerMeter;
    let attenuation = ReciprocalLength::from_unit::<PerMeter>(0.5_f64);

    let depth: Dimensionless = attenuation.optical_depth(Length::from_unit::<Meter>(4.0_f64));

    assert_eq!(depth.into_base().to_bits(), 2.0_f64.to_bits());
}
