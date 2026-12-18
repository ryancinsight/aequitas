//! Bounds, conversions, and semantic identity for normalized frequency (#271).

use core::any::TypeId;

use aequitas::dimension::{SemanticTag, WireDimension};
use aequitas::systems::si::quantities::{
    Dimensionless, Frequency, NormalizedFrequency, SampleRate,
};
use aequitas::systems::si::units::{Hertz, SamplePerSecond};
use aequitas::systems::si::{NormalizedFrequencyError, dimensions};

#[test]
fn normalized_frequency_wire_identity_is_distinct() {
    assert_eq!(
        <dimensions::NormalizedFrequency as WireDimension>::EXPONENTS,
        [0, 0, 0, 0, 0, 0, 0]
    );
    assert_eq!(
        <dimensions::NormalizedFrequency as WireDimension>::SEMANTICS,
        SemanticTag::NormalizedFrequency
    );
    assert_eq!(
        SemanticTag::NormalizedFrequency.name(),
        "normalized_frequency"
    );
    assert_eq!(
        SemanticTag::from_name("normalized_frequency"),
        Some(SemanticTag::NormalizedFrequency)
    );
    assert_ne!(
        TypeId::of::<NormalizedFrequency>(),
        TypeId::of::<Frequency>()
    );
    assert_ne!(
        TypeId::of::<NormalizedFrequency>(),
        TypeId::of::<Dimensionless>()
    );
}

#[test]
fn sample_and_nyquist_fraction_boundaries_and_conversions() {
    let dc = NormalizedFrequency::try_from_sample_fraction(0.0_f64).expect("dc");
    assert_eq!(dc.as_sample_fraction().to_bits(), 0.0_f64.to_bits());
    assert_eq!(dc.as_nyquist_fraction().to_bits(), 0.0_f64.to_bits());
    assert_eq!(dc.value().into_base().to_bits(), 0.0_f64.to_bits());

    let nyquist = NormalizedFrequency::try_from_sample_fraction(0.5_f64).expect("nyquist");
    assert_eq!(nyquist.as_sample_fraction().to_bits(), 0.5_f64.to_bits());
    assert_eq!(nyquist.as_nyquist_fraction().to_bits(), 1.0_f64.to_bits());

    let from_nyq_zero = NormalizedFrequency::try_from_nyquist_fraction(0.0_f64).expect("0 nyquist");
    let from_nyq_one = NormalizedFrequency::try_from_nyquist_fraction(1.0_f64).expect("1 nyquist");
    let from_nyq_half = NormalizedFrequency::try_from_nyquist_fraction(0.5_f64).expect("0.5 nyq");
    assert_eq!(
        from_nyq_zero.as_sample_fraction().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        from_nyq_one.as_sample_fraction().to_bits(),
        0.5_f64.to_bits()
    );
    assert_eq!(
        from_nyq_half.as_sample_fraction().to_bits(),
        0.25_f64.to_bits()
    );

    assert_eq!(
        NormalizedFrequency::try_from_sample_fraction(-0.01_f64),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_sample_fraction(0.51_f64),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_sample_fraction(f64::NAN),
        Err(NormalizedFrequencyError::NonFinite)
    );
    assert_eq!(
        NormalizedFrequency::try_from_sample_fraction(f64::INFINITY),
        Err(NormalizedFrequencyError::NonFinite)
    );
    assert_eq!(
        NormalizedFrequency::try_from_sample_fraction(f64::NEG_INFINITY),
        Err(NormalizedFrequencyError::NonFinite)
    );
    assert_eq!(
        NormalizedFrequency::try_from_nyquist_fraction(-0.01_f64),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_nyquist_fraction(1.01_f64),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_nyquist_fraction(f64::NAN),
        Err(NormalizedFrequencyError::NonFinite)
    );
    assert_eq!(
        NormalizedFrequency::try_from_nyquist_fraction(f64::INFINITY),
        Err(NormalizedFrequencyError::NonFinite)
    );
}

#[test]
fn ratio_round_trip_and_invalid_inputs() {
    let rate = SampleRate::from_unit::<SamplePerSecond>(1_000.0_f64);
    let freq = Frequency::from_unit::<Hertz>(125.0_f64);
    let norm = freq.normalized_by(rate).expect("valid ratio");
    assert_eq!(norm.as_sample_fraction().to_bits(), 0.125_f64.to_bits());
    assert_eq!(norm.as_nyquist_fraction().to_bits(), 0.25_f64.to_bits());
    assert_eq!(
        norm.to_frequency(rate).into_base().to_bits(),
        125.0_f64.to_bits()
    );

    let at_nyquist = NormalizedFrequency::try_from_ratio(Frequency::from_base(500.0_f64), rate)
        .expect("exact nyquist");
    assert_eq!(at_nyquist.as_sample_fraction().to_bits(), 0.5_f64.to_bits());

    assert_eq!(
        NormalizedFrequency::try_from_ratio(Frequency::from_base(501.0_f64), rate),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_ratio(Frequency::from_base(-1.0_f64), rate),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_ratio(freq, SampleRate::from_base(0.0_f64)),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_ratio(freq, SampleRate::from_base(-1_000.0_f64)),
        Err(NormalizedFrequencyError::OutOfRange)
    );
    assert_eq!(
        NormalizedFrequency::try_from_ratio(Frequency::from_base(f64::NAN), rate),
        Err(NormalizedFrequencyError::NonFinite)
    );
    assert_eq!(
        NormalizedFrequency::try_from_ratio(freq, SampleRate::from_base(f64::INFINITY)),
        Err(NormalizedFrequencyError::NonFinite)
    );

    let err_non_finite = NormalizedFrequencyError::NonFinite;
    let err_range = NormalizedFrequencyError::OutOfRange;
    assert!(!err_non_finite.to_string().is_empty());
    assert!(!err_range.to_string().is_empty());
    let _: &dyn core::error::Error = &err_non_finite;
}
