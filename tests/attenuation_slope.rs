//! Unit conversions, frequency scaling, and square-law tests for attenuation slope (#272).

use core::f64::consts::LN_10;

use aequitas::systems::si::levels::{
    AttenuationCoefficient, AttenuationSlope, DecibelPerCentimeter, DecibelPerCentimeterMegahertz,
    DecibelPerMeter, DecibelPerMeterMegahertz, LogarithmicSlopeUnit, NeperPerMeter,
    NeperPerMeterHertz, PowerRatio,
};
use aequitas::systems::si::quantities::Frequency;
use aequitas::systems::si::units::{Hertz, Megahertz};

fn ulps(left: f64, right: f64) -> u64 {
    assert_eq!(
        left.is_sign_negative(),
        right.is_sign_negative(),
        "{left} vs {right}"
    );
    left.to_bits().abs_diff(right.to_bits())
}

#[test]
fn attenuation_slope_converts_units_and_evaluates_at_frequency() {
    assert_eq!(NeperPerMeterHertz::SYMBOL, "Np/(m·Hz)");
    assert_eq!(DecibelPerMeterMegahertz::SYMBOL, "dB/(m·MHz)");
    assert_eq!(DecibelPerCentimeterMegahertz::SYMBOL, "dB/(cm·MHz)");

    let slope =
        AttenuationSlope::<f64, PowerRatio>::from_unit::<DecibelPerCentimeterMegahertz>(0.5_f64);
    assert!(ulps(slope.in_unit::<DecibelPerMeterMegahertz>(), 50.0) <= 1);
    assert!(ulps(slope.in_unit::<DecibelPerCentimeterMegahertz>(), 0.5) <= 1);

    let freq = Frequency::from_unit::<Megahertz>(2.0_f64);
    let power_coeff: AttenuationCoefficient<f64, PowerRatio> = slope.at_frequency(freq);
    assert!(ulps(power_coeff.in_unit::<DecibelPerCentimeter>(), 1.0) <= 1);
    assert!(ulps(power_coeff.in_unit::<DecibelPerMeter>(), 100.0) <= 1);

    let expected_np_per_m = 0.5 * LN_10 / 10.0 * 100.0;
    let amplitude_coeff: AttenuationCoefficient = power_coeff.square_law_amplitude();
    assert!(
        ulps(
            amplitude_coeff.in_unit::<NeperPerMeter>(),
            expected_np_per_m
        ) <= 1
    );

    let amp_slope = slope.square_law_amplitude();
    let from_amp_slope = amp_slope.at_frequency(freq);
    assert!(ulps(from_amp_slope.in_unit::<NeperPerMeter>(), expected_np_per_m) <= 1);
    assert!(
        ulps(
            amp_slope
                .square_law_power()
                .in_unit::<DecibelPerCentimeterMegahertz>(),
            0.5
        ) <= 2
    );

    let recovered = power_coeff.per_frequency(freq);
    assert!(ulps(recovered.in_unit::<DecibelPerCentimeterMegahertz>(), 0.5) <= 1);

    let coherent = AttenuationSlope::from_unit::<NeperPerMeterHertz>(1.0_f64);
    assert_eq!(coherent.per_metre_hertz().to_bits(), 1.0_f64.to_bits());
    let at_3_hz = coherent.at_frequency(Frequency::from_unit::<Hertz>(3.0_f64));
    assert_eq!(
        at_3_hz.in_unit::<NeperPerMeter>().to_bits(),
        3.0_f64.to_bits()
    );
    assert_eq!(
        at_3_hz
            .per_frequency(Frequency::from_unit::<Hertz>(3.0_f64))
            .in_unit::<NeperPerMeterHertz>()
            .to_bits(),
        1.0_f64.to_bits()
    );
}
