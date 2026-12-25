//! Laws that scale an exponential keep a representable result when the
//! exponential alone overflows or underflows (#289, #290, #291), decay laws
//! accept stable species at infinite time (#291), and checked constructors read
//! the sign of their input before dividing (#292).
//!
//! References are the closed forms at 40 digits (mpmath) for the exact binary
//! inputs. The exponent is rounded in the scalar type, which a result near the
//! end of the range magnifies by its magnitude, about 750 in binary64 and 120
//! in binary32; the tolerances allow four such roundings.

use aequitas::systems::si::{
    FractionError, NormalizedFrequencyError,
    quantities::{
        Activity, DecayConstant, Dimensionless, FirstOrderRateConstant, Frequency, Intensity,
        Length, MolarEnergy, NormalizedFrequency, ReciprocalLength, ReciprocalTime, SampleRate,
        ThermodynamicTemperature, Time, VolumeFraction,
    },
};
use eunomia::{F16, FloatElement, NumericElement, RealField};

const TOLERANCE_64: f64 = 4.0 * 750.0 * f64::EPSILON;
// Binary32 epsilon is exactly 2^-23.
const TOLERANCE_32: f64 = 4.0 * 120.0 / 8_388_608.0;

#[track_caller]
fn assert_close(got: f64, want: f64, tolerance: f64) {
    assert!(
        ((got - want) / want).abs() <= tolerance,
        "{got:e} differs from {want:e} by more than {tolerance:e}"
    );
}

/// Same bits, so a result of zero must also be positive.
#[track_caller]
fn assert_exact(got: f64, want: f64) {
    assert_eq!(got.to_bits(), want.to_bits(), "{got:e} is not {want:e}");
}

fn vant_hoff<T: FloatElement>(known: T, enthalpy: T, t1: T, t2: T) -> f64 {
    MolarEnergy::from_base(enthalpy)
        .vant_hoff_extrapolate(
            Dimensionless::from_base(known),
            ThermodynamicTemperature::from_base(t1),
            ThermodynamicTemperature::from_base(t2),
        )
        .into_base()
        .to_f64()
}

fn arrhenius<T: FloatElement>(factor: T, energy: T, temperature: T) -> f64 {
    MolarEnergy::from_base(energy)
        .arrhenius_rate(
            ReciprocalTime::from_base(factor),
            ThermodynamicTemperature::from_base(temperature),
        )
        .into_base()
        .to_f64()
}

fn daughters<T: FloatElement>(initial: T, parent: T, daughter: T, elapsed: T) -> f64 {
    DecayConstant::from_base(parent)
        .daughter_number(
            Dimensionless::from_base(initial),
            DecayConstant::from_base(daughter),
            Time::from_base(elapsed),
        )
        .into_base()
        .to_f64()
}

#[test]
fn vant_hoff_constant_survives_an_out_of_range_exponential() {
    for (known, enthalpy, want) in [
        (1e-300_f64, 3.6e6, 2.521_858_549_216_859e13),
        (1e300, -3.75e6, 3.466_364_644_881_755e-27),
    ] {
        assert_close(vant_hoff(known, enthalpy, 300.0, 600.0), want, TOLERANCE_64);
    }
    for (known, enthalpy, want) in [
        (1e-30_f32, 5.0e5, 3.373_003_318_873_866_4e13),
        (1e30, -5.5e5, 1.315_774_794_679_723_5e-18),
    ] {
        assert_close(vant_hoff(known, enthalpy, 300.0, 600.0), want, TOLERANCE_32);
    }
    // The identity keeps its bits even where e^0 multiplies an extreme constant.
    for known in [f64::MIN_POSITIVE / 8.0, 2.5, f64::MAX] {
        let same = vant_hoff(known, 5.0e4, 300.0, 300.0);
        assert_eq!(same.to_bits(), known.to_bits());
    }
    // Results truly out of range still leave it.
    assert_exact(vant_hoff(1.0_f64, 5.0e6, 300.0, 600.0), f64::INFINITY);
    assert_exact(vant_hoff(1.0_f64, -5.0e6, 300.0, 600.0), 0.0);
}

#[test]
fn arrhenius_rate_survives_an_out_of_range_exponential() {
    for (factor, energy, want) in [
        (1e13_f32, 2.75e5, 1.315_774_752_245_110_3e-35),
        (1e30, 3.0e5, 5.839_556_785_147_041e-23),
    ] {
        assert_close(arrhenius(factor, energy, 300.0), want, TOLERANCE_32);
    }
    for (factor, energy, want) in [
        (1e100_f64, 1.875e6, 3.466_364_644_881_755e-227),
        // Apparent activation energies can be negative.
        (1e-300, -1.8e6, 2.521_858_549_216_859e13),
    ] {
        assert_close(arrhenius(factor, energy, 300.0), want, TOLERANCE_64);
    }
    assert_exact(arrhenius(1.0_f64, 1.0e7, 300.0), 0.0);
    // An ordinary rate keeps the bits of the direct product.
    let exponent = 5.0e4_f64 / (8.314_462_618_153_24 * 300.0);
    assert_eq!(
        arrhenius(1.0e13_f64, 5.0e4, 300.0).to_bits(),
        (1.0e13 * (-exponent).exp()).to_bits()
    );
}

#[test]
fn temperature_laws_hold_in_binary16() {
    // 300 K · 310 K = 93 000 exceeds the binary16 range (65 504), which made
    // the exponent 0 and both factors 1.
    let half = F16::from_f64;
    let moved = vant_hoff(half(2.5), half(5.0e4), half(300.0), half(310.0));
    assert_close(moved, 4.772_719_635_514_41, 1e-2);
    let q10 = ThermodynamicTemperature::from_base(half(300.0))
        .q10_factor(MolarEnergy::from_base(half(5.0e4)))
        .into_base()
        .to_f64();
    assert_close(q10, 1.909_087_854_205_763_8, 1e-2);
}

#[test]
fn decay_and_attenuation_survive_an_underflowing_fraction() {
    let decayed =
        Activity::from_base(1e10_f32).decayed(DecayConstant::from_base(2.0), Time::from_base(50.0));
    assert_close(
        f64::from(decayed.into_base()),
        3.720_075_976_020_836e-34,
        TOLERANCE_32,
    );
    let deep_32 = Intensity::from_base(1e10_f32)
        .beer_lambert(ReciprocalLength::from_base(50.0), Length::from_base(2.0));
    assert_close(
        f64::from(deep_32.into_base()),
        3.720_075_976_020_836e-34,
        TOLERANCE_32,
    );
    let vacuum = Intensity::from_base(5.0_f64).beer_lambert(
        ReciprocalLength::from_base(0.0),
        Length::from_base(f64::INFINITY),
    );
    assert_exact(vacuum.into_base(), 5.0);
    let deep_64 = Intensity::from_base(1e10_f64)
        .beer_lambert(ReciprocalLength::from_base(360.0), Length::from_base(2.0));
    assert_close(
        deep_64.into_base(),
        2.032_230_802_424_293e-303,
        TOLERANCE_64,
    );
}

#[test]
fn bateman_daughter_keeps_the_tail_of_a_large_population() {
    assert_close(
        daughters(1e23_f32, 1.0, 1.0, 110.0),
        1.857_803_027_040_227_6e-23,
        TOLERANCE_32,
    );
    assert_close(
        daughters(1e300_f64, 1.0, 1.0, 750.0),
        1.426_263_722_606_255e-23,
        TOLERANCE_64,
    );
    assert_close(
        daughters(1e23_f32, 2.0, 1.0, 110.0),
        3.377_823_685_527_686_6e-25,
        TOLERANCE_32,
    );
    assert_close(
        daughters(1e300_f64, 1.0, 3.0, 750.0),
        9.508_424_817_375_034e-27,
        TOLERANCE_64,
    );
}

#[test]
fn bateman_daughter_keeps_a_subnormal_tail() {
    // Each result is a subnormal of its type, where e^(-t) alone is already 0.
    // One unit in the last place is the whole precision left.
    for (got, want, ulp) in [
        (daughters(1.0_f32, 1.0, 1.0, 105.0), 2.63e-44, 1.4e-45),
        (daughters(1e23_f32, 1.0, 1.0, 157.0), 1.03e-43, 1.4e-45),
        (daughters(1.0_f64, 1.0, 1.0, 750.0), 1.43e-323, 5.0e-324),
        (
            daughters(F16::from_f64(1.0), F16::ONE, F16::ONE, F16::from_f64(19.0)),
            1.06e-7,
            6.0e-8,
        ),
    ] {
        assert!((got - want).abs() <= ulp, "{got:e} vs {want:e}");
    }
    assert!(daughters(1.0_f32, 1.0, 1.0001, 105.0) > 0.0);
    // The same where N0 * growth is past the range of the type.
    for (got, want, ulp) in [
        (
            daughters(
                F16::from_f64(5000.0),
                F16::ONE,
                F16::ONE,
                F16::from_f64(26.0),
            ),
            6.642e-7,
            6.0e-8,
        ),
        (daughters(1e37_f32, 1.0, 1.0, 190.0), 5.792e-44, 1.4e-45),
        (daughters(1e308_f64, 1.0, 1.0, 1455.0), 1.838e-321, 5.0e-324),
    ] {
        assert!((got - want).abs() <= ulp, "{got:e} vs {want:e}");
    }
    // Past the range of N0 * growth the exponential still comes first.
    assert_close(
        daughters(1e308_f64, 1.0, 1.0, 100.0),
        3.720_075_976_020_836e266,
        TOLERANCE_64,
    );
    assert_exact(daughters(f64::MAX, 1.0, 1.0, f64::INFINITY), 0.0);
}

fn stable_species_reach_their_limits<T: RealField>() {
    let value = T::from_f64;
    let (zero, one, initial) = (T::ZERO, T::ONE, value(1000.0));
    let forever = value(f64::INFINITY);
    // A stable daughter collects every parent; a stable parent makes none.
    assert_exact(daughters(initial, one, zero, forever), 1000.0);
    assert_close(
        daughters(initial, one, zero, value(2.0)),
        864.664_716_763_387_3,
        4.0 * T::EPSILON.to_f64(),
    );
    for elapsed in [zero, one, forever] {
        assert_exact(daughters(initial, zero, one, elapsed), 0.0);
        assert_exact(daughters(initial, zero, zero, elapsed), 0.0);
    }
    // Decaying daughters are gone at infinite time and absent at zero time.
    for daughter in [value(0.5), one, value(2.0)] {
        assert_exact(daughters(initial, one, daughter, forever), 0.0);
        assert_exact(daughters(initial, one, daughter, zero), 0.0);
    }

    let survival = |rate: T, elapsed: T| {
        let decay = DecayConstant::from_base(rate).remaining_fraction(Time::from_base(elapsed));
        let first_order =
            FirstOrderRateConstant::from_base(rate).remaining_fraction(Time::from_base(elapsed));
        let fraction = decay.into_base().to_f64();
        assert_exact(first_order.into_base().to_f64(), fraction);
        fraction
    };
    assert_exact(survival(zero, forever), 1.0);
    assert_exact(survival(one, forever), 0.0);
    // NaN is not mistaken for a zero factor.
    let nan = value(f64::NAN);
    assert!(survival(nan, zero).is_nan());
    assert!(survival(zero, nan).is_nan());
    assert!(daughters(initial, one, nan, one).is_nan());
    assert!(daughters(initial, one, nan, forever).is_nan());
    assert!(daughters(initial, nan, zero, one).is_nan());
}

#[test]
fn stable_species_reach_their_limits_in_both_native_widths() {
    stable_species_reach_their_limits::<f32>();
    stable_species_reach_their_limits::<f64>();
}

fn checked_constructors_read_the_sign_first<T: RealField>(tiny: T, large_rate: T) {
    let ratio = |frequency: T, rate: T| {
        NormalizedFrequency::try_from_ratio(
            Frequency::from_base(frequency),
            SampleRate::from_base(rate),
        )
        .map(|value| value.value().into_base().to_f64())
    };
    // −tiny/large rounds to −0, which compares equal to the valid lower bound.
    assert_eq!(
        ratio(T::ZERO - tiny, large_rate),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(ratio(tiny, large_rate), Ok(0.0));
    assert_eq!(ratio(T::ZERO, large_rate), Ok(0.0));
    assert_eq!(ratio(T::ONE, T::from_f64(2.0)), Ok(0.5));
    assert_eq!(
        ratio(T::from_f64(f64::NEG_INFINITY), T::ONE),
        Err(NormalizedFrequencyError::NonFinite)
    );

    let percent = |value: T| {
        VolumeFraction::try_from_percent(value).map(|fraction| fraction.into_base().to_f64())
    };
    assert_eq!(percent(T::ZERO - tiny), Err(FractionError::OutOfRange));
    assert_eq!(percent(tiny), Ok(0.0));
    assert_eq!(percent(T::ZERO), Ok(0.0));
    assert_eq!(percent(T::from_f64(100.0)), Ok(1.0));
    assert_eq!(
        percent(T::from_f64(100.001)),
        Err(FractionError::OutOfRange)
    );
    for value in [f64::NEG_INFINITY, f64::INFINITY, f64::NAN] {
        assert_eq!(percent(T::from_f64(value)), Err(FractionError::NonFinite));
    }
}

#[test]
fn checked_constructors_read_the_sign_first_in_both_native_widths() {
    checked_constructors_read_the_sign_first(f32::from_bits(1), 1.0e10);
    checked_constructors_read_the_sign_first(f64::from_bits(1), 1.0e10);
}
