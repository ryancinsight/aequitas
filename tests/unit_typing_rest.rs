//! Fluid, calendar, calibration, information, molar, dose and spectral laws.

use core::any::TypeId;
use core::f64::consts::LN_10;

use aequitas::dimension::WireDimension;
use aequitas::quantity::IntegerUnitError;
use aequitas::systems::si::calendar::{
    Calendar, CalendarDuration, CalendarError, elapsed_seconds, elapsed_time,
};
use aequitas::systems::si::calibration::{Calibration, CalibrationError};
use aequitas::systems::si::dimensions;
use aequitas::systems::si::quantities::{
    AreaPerTime, BodyMassSpecificDoseRate, CurrentNoisePsd, DecadicMolarAttenuationCoefficient,
    DynamicViscosity, EnergyDensity, Frequency, Information, KinematicPressure, KinematicViscosity,
    Length, LengthNoisePsd, Mass, MassDensity, MassFlowRate, MolarConcentration, Pressure,
    PressureNoisePsd, ReciprocalLength, SampleRate, ShearRate, SpecificEnergy, Stress,
    ThermalDiffusivity, TurbulentDissipationRate, TurbulentKineticEnergy, VoltageNoisePsd,
};
use aequitas::systems::si::spectral::{
    CurrentAmplitudeSpectralDensity, LengthAmplitudeSpectralDensity,
    PressureAmplitudeSpectralDensity, SpectralRoot, VoltageAmplitudeSpectralDensity,
};
use aequitas::systems::si::units::{
    Byte, Hertz, JoulePerCubicMeter, JoulePerKilogram, LiterPerMoleCentimeter,
    MicrogramPerKilogramMinute, MilligramPerKilogramHour, Millimeter, MolePerLiter, PerSecond,
    SamplePerSecond, SquareMeterPerMole, SquareMeterPerSecond, SquareMeterPerSecondCubed,
};
use aequitas::unit::{
    LinearUnit, Prefixed,
    prefixes::{Kibi, Kilo},
};

fn ulps(left: f64, right: f64) -> u64 {
    assert_eq!(
        left.is_sign_negative(),
        right.is_sign_negative(),
        "{left} vs {right}"
    );
    left.to_bits().abs_diff(right.to_bits())
}

#[test]
fn fluid_markers_implement_the_defining_products() {
    assert_eq!(
        <dimensions::ShearRate as WireDimension>::EXPONENTS,
        [0, 0, -1, 0, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::KinematicViscosity as WireDimension>::EXPONENTS,
        [2, 0, -1, 0, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::TurbulentKineticEnergy as WireDimension>::EXPONENTS,
        [2, 0, -2, 0, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::TurbulentDissipationRate as WireDimension>::EXPONENTS,
        [2, 0, -3, 0, 0, 0, 0]
    );
    assert_ne!(TypeId::of::<ShearRate>(), TypeId::of::<Frequency>());
    assert_ne!(
        TypeId::of::<KinematicViscosity>(),
        TypeId::of::<ThermalDiffusivity>()
    );
    assert_ne!(
        TypeId::of::<KinematicViscosity>(),
        TypeId::of::<AreaPerTime>()
    );
    assert_ne!(
        TypeId::of::<TurbulentKineticEnergy>(),
        TypeId::of::<SpecificEnergy>()
    );

    let mu = DynamicViscosity::from_base(0.004_f64);
    let rho = MassDensity::from_base(1_000.0);
    let nu = mu.kinematic_viscosity(rho);
    // ν = 0.004 / 1000 = 4e-6 m²/s.
    assert_eq!(
        nu.in_unit::<SquareMeterPerSecond>().to_bits(),
        4.0e-6_f64.to_bits()
    );
    let back = KinematicViscosity::from_diffusivity(nu.into_diffusivity());
    assert_eq!(back.into_base().to_bits(), nu.into_base().to_bits());
    let rate = ShearRate::from_unit::<PerSecond>(25.0);
    let stress: Stress = mu.shear_stress(rate);
    assert_eq!(stress.into_base().to_bits(), 0.1_f64.to_bits());

    let pressure = Pressure::from_base(2_000.0);
    let kinematic = pressure.kinematic(rho);
    assert_eq!(
        kinematic.in_unit::<JoulePerKilogram>().to_bits(),
        2.0_f64.to_bits()
    );
    assert_eq!(
        kinematic.pressure(rho).into_base().to_bits(),
        2_000.0_f64.to_bits()
    );
    assert_ne!(
        TypeId::of::<KinematicPressure>(),
        TypeId::of::<SpecificEnergy>()
    );

    let kinetic = TurbulentKineticEnergy::from_unit::<JoulePerKilogram>(0.25);
    let dissipation = TurbulentDissipationRate::from_unit::<SquareMeterPerSecondCubed>(0.125);
    // k/ν = 0.25 / 4e-6 = 62500 s⁻¹. ε/k = 0.5 s⁻¹. k²/ε = 0.5 m²/s.
    assert_eq!(
        kinetic.per_viscosity(nu).into_base().to_bits(),
        62_500.0_f64.to_bits()
    );
    assert_eq!(
        dissipation.per_energy(kinetic).into_base().to_bits(),
        0.5_f64.to_bits()
    );
    assert_eq!(
        kinetic.viscosity_scale(dissipation).into_base().to_bits(),
        0.5_f64.to_bits()
    );

    let density = EnergyDensity::from_unit::<JoulePerCubicMeter>(12.0_f64);
    assert_eq!(density.pressure().into_base().to_bits(), 12.0_f64.to_bits());
    assert_ne!(TypeId::of::<EnergyDensity>(), TypeId::of::<Pressure>());
}

#[test]
fn calendar_day_is_fixed_and_month_year_follow_cftime() {
    for calendar in [
        Calendar::Standard,
        Calendar::ProlepticGregorian,
        Calendar::NoLeap,
        Calendar::AllLeap,
        Calendar::ThreeSixtyDay,
        Calendar::Julian,
    ] {
        assert_eq!(calendar.seconds(CalendarDuration::Day), Some(86_400));
        assert_eq!(calendar.seconds(CalendarDuration::Hour), Some(3_600));
        assert_eq!(
            elapsed_seconds(1, CalendarDuration::Hour, calendar).expect("hour"),
            3_600
        );
    }
    assert_eq!(
        Calendar::from_cf_name("365_day").expect("alias"),
        Calendar::NoLeap
    );
    assert_eq!(
        Calendar::from_cf_name("366_day").expect("alias"),
        Calendar::AllLeap
    );
    assert_eq!(
        CalendarDuration::from_cf_name("days").expect("plural"),
        CalendarDuration::Day
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Year, Calendar::NoLeap).expect("365-day year"),
        365 * 86_400
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Year, Calendar::ThreeSixtyDay).expect("360-day year"),
        360 * 86_400
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Month, Calendar::ThreeSixtyDay).expect("30-day month"),
        30 * 86_400
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Month, Calendar::NoLeap),
        Err(CalendarError::Undefined)
    );
    for calendar in [
        Calendar::Standard,
        Calendar::ProlepticGregorian,
        Calendar::AllLeap,
        Calendar::Julian,
    ] {
        assert_eq!(
            elapsed_seconds(1, CalendarDuration::Year, calendar),
            Err(CalendarError::Undefined)
        );
        assert_eq!(
            elapsed_seconds(1, CalendarDuration::Month, calendar),
            Err(CalendarError::Undefined)
        );
    }
    assert_eq!(
        elapsed_time::<f64>(2, CalendarDuration::Day, Calendar::NoLeap)
            .expect("two days")
            .into_base()
            .to_bits(),
        (2.0 * 86_400.0_f64).to_bits()
    );
    assert_eq!(
        elapsed_time::<f64>(
            (1_i64 << 53) + 1,
            CalendarDuration::Second,
            Calendar::Standard
        ),
        Err(CalendarError::Inexact)
    );
    let exact = elapsed_seconds(
        (1_i64 << 53) + 1,
        CalendarDuration::Second,
        Calendar::Standard,
    )
    .expect("exact integer");
    assert_eq!(exact, i128::from((1_i64 << 53) + 1));
}

#[test]
fn calibration_applies_scale_and_offset_and_rejects_overflow() {
    let map = Calibration::<f64, dimensions::Length>::try_from_unit::<Millimeter>(2.0, 5.0)
        .expect("finite");
    // stored 3 mm with scale 2 mm and offset 5 mm → 11 mm = 0.011 m.
    let length = map.apply(3.0).expect("finite");
    assert!(ulps(length.in_unit::<Millimeter>(), 11.0) <= 1);
    assert!(ulps(map.invert(length).expect("invert"), 3.0) <= 1);
    let from_count = map.apply_count(3).expect("i64");
    assert_eq!(
        from_count.into_base().to_bits(),
        length.into_base().to_bits()
    );
    assert_eq!(
        Calibration::<f64, dimensions::Length>::try_new(f64::INFINITY, 0.0),
        Err(CalibrationError::NonFinite)
    );
    assert_eq!(
        Calibration::<f64, dimensions::Length>::try_new(1.0e308, 0.0)
            .expect("finite scale")
            .apply(1.0e308),
        Err(CalibrationError::NonFinite)
    );
    assert_eq!(
        Calibration::<f64, dimensions::Length>::try_new(0.0, 1.0)
            .expect("offset only")
            .invert(Length::from_base(1.0)),
        Err(CalibrationError::ZeroScale)
    );
}

#[test]
fn byte_prefixes_and_integer_counts_round_trip() {
    assert_eq!(
        <Byte as LinearUnit<dimensions::Information>>::SCALE.to_bits(),
        8.0_f64.to_bits()
    );
    let one = Information::from_unit::<Byte>(1.0_f64);
    assert_eq!(one.into_base().to_bits(), 8.0_f64.to_bits());
    let kibibyte = Information::from_unit::<Prefixed<Kibi, Byte>>(1.0_f64);
    assert_eq!(kibibyte.into_base().to_bits(), 8_192.0_f64.to_bits());
    let kilobyte = Information::from_unit::<Prefixed<Kilo, Byte>>(1.0_f64);
    assert_eq!(kilobyte.into_base().to_bits(), 8_000.0_f64.to_bits());

    let count = (1_u64 << 53) | 1;
    let exact = Information::<u64>::try_from_unit::<Byte>(count).expect("fits");
    assert_eq!(exact.try_in_unit::<Byte>().expect("bytes"), count);
    assert_eq!(
        exact
            .try_in_unit::<aequitas::systems::si::units::Bit>()
            .expect("bits"),
        count * 8
    );
    let one_kib = Information::<u64>::try_from_unit::<Prefixed<Kibi, Byte>>(1).expect("KiB");
    assert_eq!(
        one_kib
            .try_in_unit::<aequitas::systems::si::units::Bit>()
            .expect("bits"),
        8_192
    );
    let summed = exact + Information::<u64>::try_from_unit::<Byte>(1).expect("one");
    assert_eq!(summed.try_in_unit::<Byte>().expect("sum"), count + 1);
    assert_eq!(
        Information::<u64>::try_from_unit::<Byte>(u64::MAX),
        Err(IntegerUnitError::Overflow)
    );
    let small = Information::<usize>::try_from_unit::<Prefixed<Kibi, Byte>>(2).expect("usize");
    assert_eq!(small.try_in_unit::<Byte>().expect("bytes"), 2 * 1_024);
}

#[test]
fn molar_attenuation_uses_the_litre_centimetre_and_ln10() {
    assert_eq!(
        <dimensions::DecadicMolarAttenuation as WireDimension>::EXPONENTS,
        [2, 0, 0, 0, 0, -1, 0]
    );
    let scale = <LiterPerMoleCentimeter as LinearUnit<dimensions::DecadicMolarAttenuation>>::SCALE;
    assert_eq!(scale.to_bits(), (1.0e-3_f64 / 1.0e-2).to_bits());
    assert_eq!(
        <SquareMeterPerMole as LinearUnit<dimensions::NapierianMolarAttenuation>>::SCALE.to_bits(),
        1.0_f64.to_bits()
    );
    // 1 M⁻¹·cm⁻¹ × 1 mol/L = 100 m⁻¹ of decadic absorbance, and ln(10) times that napierian.
    let epsilon = DecadicMolarAttenuationCoefficient::from_unit::<LiterPerMoleCentimeter>(1.0_f64);
    let concentration = MolarConcentration::from_unit::<MolePerLiter>(1.0);
    let decadic = epsilon.absorbance_per_length(concentration);
    assert!(ulps(decadic.into_base(), 100.0) <= 1);
    let napierian = epsilon.napierian_absorption(concentration);
    assert!(ulps(napierian.into_base(), 100.0 * LN_10) <= 2);
    let kappa = epsilon.napierian();
    let product: ReciprocalLength = kappa * concentration;
    assert_eq!(
        product.into_base().to_bits(),
        napierian.into_base().to_bits()
    );
    assert_ne!(
        TypeId::of::<DecadicMolarAttenuationCoefficient>(),
        TypeId::of::<aequitas::systems::si::quantities::NapierianMolarAttenuationCoefficient>()
    );
}

#[test]
fn dose_rate_is_mass_flow_per_body_mass() {
    assert_eq!(
        <dimensions::BodyMassSpecificDoseRate as WireDimension>::EXPONENTS,
        [0, 0, -1, 0, 0, 0, 0]
    );
    let per_minute =
        <MicrogramPerKilogramMinute as LinearUnit<dimensions::BodyMassSpecificDoseRate>>::SCALE;
    assert_eq!(per_minute.to_bits(), (1.0e-9_f64 / 60.0).to_bits());
    let per_hour =
        <MilligramPerKilogramHour as LinearUnit<dimensions::BodyMassSpecificDoseRate>>::SCALE;
    assert_eq!(per_hour.to_bits(), (1.0e-6_f64 / 3_600.0).to_bits());

    // 2 µg/kg/min on a 70 kg patient is 140 µg/min = 140e-9 kg / 60 s.
    let rate = BodyMassSpecificDoseRate::from_unit::<MicrogramPerKilogramMinute>(2.0_f64);
    let flow: MassFlowRate = rate.mass_flow(Mass::from_base(70.0));
    assert!(ulps(flow.into_base(), 140.0e-9 / 60.0) <= 1);
    let recovered = flow.per_body_mass(Mass::from_base(70.0));
    assert!(ulps(recovered.into_base(), rate.into_base()) <= 1);
    // 1 mg/kg/h is the named hour unit, not a frequency.
    let hour = BodyMassSpecificDoseRate::from_unit::<MilligramPerKilogramHour>(1.0_f64);
    assert_eq!(hour.into_base().to_bits(), per_hour.to_bits());
    assert_ne!(
        TypeId::of::<BodyMassSpecificDoseRate>(),
        TypeId::of::<Frequency>()
    );
    assert_ne!(TypeId::of::<SampleRate>(), TypeId::of::<Frequency>());
    let samples = SampleRate::from_unit::<Hertz>(44_100.0_f64);
    assert_eq!(
        samples.in_unit::<SamplePerSecond>().to_bits(),
        44_100.0_f64.to_bits()
    );
}

#[test]
fn amplitude_spectral_density_squares_and_integrates_bandwidth() {
    assert_eq!(
        <dimensions::VoltageNoisePsd as WireDimension>::EXPONENTS,
        [4, 2, -5, -2, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::CurrentNoisePsd as WireDimension>::EXPONENTS,
        [0, 0, 1, 2, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::LengthNoisePsd as WireDimension>::EXPONENTS,
        [2, 0, 1, 0, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::PressureNoisePsd as WireDimension>::EXPONENTS,
        [-2, 2, -3, 0, 0, 0, 0]
    );

    let psd = VoltageNoisePsd::from_base(4.0_f64);
    let asd: VoltageAmplitudeSpectralDensity = psd.sqrt();
    assert_eq!(asd.into_base().to_bits(), 2.0_f64.to_bits());
    assert_eq!(asd.squared().into_base().to_bits(), 4.0_f64.to_bits());
    let rms = asd.rms_over(Frequency::from_unit::<Hertz>(9.0));
    assert_eq!(rms.into_base().to_bits(), 6.0_f64.to_bits());

    let current = CurrentNoisePsd::from_base(9.0_f64).sqrt();
    let _: CurrentAmplitudeSpectralDensity = current;
    assert_eq!(current.into_base().to_bits(), 3.0_f64.to_bits());
    let length = LengthNoisePsd::from_base(1.0_f64).sqrt();
    let _: LengthAmplitudeSpectralDensity = length;
    assert_eq!(
        length
            .rms_over(Frequency::from_base(4.0))
            .into_base()
            .to_bits(),
        2.0_f64.to_bits()
    );
    let pressure = PressureNoisePsd::from_base(16.0_f64).sqrt();
    let _: PressureAmplitudeSpectralDensity = pressure;
    assert_eq!(pressure.squared().into_base().to_bits(), 16.0_f64.to_bits());
}
