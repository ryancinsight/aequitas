//! 0.12.0 capability laws, checked against SI definitions.
//!
//! Exponents come from `WireDimension`. Scales are compared by bits to the
//! defining expression. Affine and semantic splits that must not compile are
//! doctests on the quantity aliases.

use core::any::TypeId;
use core::f64::consts::LN_10;

use aequitas::dimension::{SemanticTag, WireDimension};
use aequitas::quantity::IntegerUnitError;
use aequitas::systems::si::calendar::{
    Calendar, CalendarDuration, CalendarError, elapsed_seconds, elapsed_time,
};
use aequitas::systems::si::calibration::{Calibration, CalibrationError};
use aequitas::systems::si::levels::{
    AmplitudeLevel, AttenuationCoefficient, Decibel, DecibelPerCentimeter, DecibelPerMeter, Neper,
    NeperPerMeter, PowerLevel,
};
use aequitas::systems::si::quantities::{
    AbsolutePressure, AreaPerTime, BodyMassSpecificDoseRate, CourantNumber, CurrentNoisePsd,
    DecadicMolarAttenuationCoefficient, Dimensionless, DynamicViscosity, EnergyDensity, Frequency,
    GaugePressure, Information, KinematicPressure, KinematicViscosity, Length, LengthNoisePsd,
    MachNumber, Mass, MassDensity, MassFlowRate, MolarConcentration, Position, Pressure,
    PressureDifference, PressureNoisePsd, ReciprocalLength, ReynoldsNumber, SampleRate, ShearRate,
    SpecificEnergy, Stress, ThermalDiffusivity, Time, TurbulentDissipationRate,
    TurbulentKineticEnergy, Velocity, VoltageNoisePsd, VolumeFraction,
};
use aequitas::systems::si::spectral::{
    CurrentAmplitudeSpectralDensity, LengthAmplitudeSpectralDensity,
    PressureAmplitudeSpectralDensity, SpectralRoot, VoltageAmplitudeSpectralDensity,
};
use aequitas::systems::si::units::{
    Byte, Hertz, JoulePerCubicMeter, JoulePerKilogram, LiterPerMoleCentimeter, Meter,
    MicrogramPerKilogramMinute, MilligramPerKilogramHour, Millimeter, MolePerLiter, Pascal,
    PerSecond, SamplePerSecond, SquareMeterPerMole, SquareMeterPerSecond,
    SquareMeterPerSecondCubed,
};
use aequitas::systems::si::{FractionError, dimensions};
use aequitas::unit::{
    CoordinateDescriptor, CoordinateKind, LinearUnit, Prefixed,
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
fn calendar_seconds_match_the_cf_mean_lengths() {
    for calendar in [
        Calendar::Standard,
        Calendar::ProlepticGregorian,
        Calendar::NoLeap,
        Calendar::AllLeap,
        Calendar::ThreeSixtyDay,
        Calendar::Julian,
    ] {
        assert_eq!(calendar.seconds(CalendarDuration::Day), 86_400);
        assert_eq!(calendar.seconds(CalendarDuration::Hour), 3_600);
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
        elapsed_seconds(1, CalendarDuration::Year, Calendar::NoLeap).expect("year"),
        365 * 86_400
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Year, Calendar::ThreeSixtyDay).expect("year"),
        360 * 86_400
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Year, Calendar::Julian).expect("year"),
        31_557_600
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Year, Calendar::Standard).expect("year"),
        31_556_952
    );
    assert_eq!(
        elapsed_seconds(1, CalendarDuration::Month, Calendar::ThreeSixtyDay).expect("month"),
        30 * 86_400
    );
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
