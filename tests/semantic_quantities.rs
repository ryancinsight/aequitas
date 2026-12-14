//! First-order rate constant, apparent power, angular wavenumber and elastic
//! modulus: distinct semantic dimensions with explicit bridges (#259, #221,
//! #257, #241).
//!
//! Laws are checked against closed forms evaluated independently of the
//! implementation, and unit scales by their bit patterns.

use core::any::TypeId;
use core::f64::consts::{LN_2, TAU};

use aequitas::{
    dimension::SemanticTag,
    systems::si::{
        dimensions,
        quantities::{
            Angle, AngularWavenumber, ApparentPower, DecayConstant, Dimensionless, ElasticModulus,
            FirstOrderRateConstant, Frequency, Length, MassDensity, Power, Pressure, ReactivePower,
            Stress, Time, TurnoverRate, Wavenumber,
        },
        units::{
            Hour, Kilopascal, Megapascal, Minute, Pascal, PerHour, PerMeter, PerMinute, PerSecond,
            RadianPerMeter, Second, Var, VoltAmpere,
        },
    },
    unit::{
        LinearUnit, Prefixed,
        prefixes::{Giga, Kilo, Mega},
    },
};

/// Distance in units in the last place between two finite values of one sign.
fn ulps(a: f64, b: f64) -> u64 {
    assert_eq!(a.is_sign_negative(), b.is_sign_negative(), "{a} vs {b}");
    a.to_bits().abs_diff(b.to_bits())
}

fn scale<U: LinearUnit<D>, D>() -> u64 {
    U::SCALE.to_bits()
}

// ---------------------------------------------------------------- #259 ----

#[test]
fn first_order_rate_units_are_reciprocal_minutes_and_hours() {
    // One e-fold per minute is 1/60 s⁻¹ and per hour 1/3600 s⁻¹, rounded once.
    type K = dimensions::FirstOrderRateConstant;
    type L = dimensions::DecayConstant;
    assert_eq!(scale::<PerSecond, K>(), 1.0_f64.to_bits());
    assert_eq!(scale::<PerMinute, K>(), (1.0_f64 / 60.0).to_bits());
    assert_eq!(scale::<PerHour, K>(), (1.0_f64 / 3600.0).to_bits());
    // The tokens are shared with the nuclear decay constant at one scale.
    assert_eq!(scale::<PerSecond, L>(), scale::<PerSecond, K>());
    assert_eq!(scale::<PerMinute, L>(), scale::<PerMinute, K>());
    assert_eq!(scale::<PerHour, L>(), scale::<PerHour, K>());
    assert_eq!(<PerHour as LinearUnit<K>>::SYMBOL, "h⁻¹");
    assert_eq!(<PerMinute as LinearUnit<K>>::SYMBOL, "min⁻¹");

    // 120 per minute is exactly 2 per second, in either scalar.
    let k32 = FirstOrderRateConstant::<f32>::from_unit::<PerMinute>(120.0);
    assert_eq!(k32.in_unit::<PerSecond>().to_bits(), 2.0_f32.to_bits());
    let k = FirstOrderRateConstant::from_unit::<PerHour>(0.1_f64);
    assert!(ulps(k.in_unit::<PerHour>(), 0.1) <= 1);
}

#[test]
fn first_order_laws_match_closed_forms() {
    // A 6 h half-life: after one half-life half remains, after two a quarter.
    let half_life = Time::from_unit::<Hour>(6.0_f64);
    let k = FirstOrderRateConstant::from_half_life(half_life);
    assert!(ulps(k.into_base(), LN_2 / 21_600.0) <= 1);
    assert!(ulps(k.remaining_fraction(half_life).into_base(), 0.5) <= 2);
    let twice = Time::from_unit::<Hour>(12.0_f64);
    assert!(ulps(k.remaining_fraction(twice).into_base(), 0.25) <= 2);
    assert!(ulps(k.half_life().in_unit::<Hour>(), 6.0) <= 2);
    // τ·k = 1.
    assert!(ulps(k.mean_life().into_base() * k.into_base(), 1.0) <= 2);

    // PK elimination, k = 0.1 h⁻¹: ten hours is one e-fold, e⁻¹ remains.
    let elimination = FirstOrderRateConstant::from_unit::<PerHour>(0.1_f64);
    let ten_hours = Time::from_unit::<Hour>(10.0);
    let e_folds: Dimensionless = elimination * ten_hours;
    assert!(ulps(e_folds.into_base(), 1.0) <= 2);
    let remaining = elimination.remaining_fraction(ten_hours).into_base();
    assert!(ulps(remaining, 0.367_879_441_171_442_33) <= 4);
    assert!(ulps(elimination.mean_life().in_unit::<Hour>(), 10.0) <= 2);

    // Two elimination pathways add, k = k₁ + k₂: 0.25 + 0.5 per minute.
    let renal = FirstOrderRateConstant::from_unit::<PerMinute>(0.25_f64);
    let hepatic = FirstOrderRateConstant::from_unit::<PerMinute>(0.5_f64);
    let total: FirstOrderRateConstant = renal + hepatic;
    assert!(ulps(total.in_unit::<PerSecond>(), 0.75 / 60.0) <= 1);
    assert!(ulps(total.in_unit::<PerMinute>(), 0.75) <= 1);
    let one_minute = Time::from_unit::<Minute>(1.0_f64);
    assert!(
        ulps(
            total.remaining_fraction(one_minute).into_base(),
            0.472_366_552_741_014_7
        ) <= 4
    );
}

#[test]
fn first_order_and_decay_constants_share_one_law_and_bridge_losslessly() {
    for seconds in [1.0e-6_f64, 0.75, 3.7e4, 1.0e9] {
        let half_life = Time::from_unit::<Second>(seconds);
        let k = FirstOrderRateConstant::from_half_life(half_life);
        let lambda = DecayConstant::from_half_life(half_life);
        assert_eq!(k.into_base().to_bits(), lambda.into_base().to_bits());
        assert_eq!(
            k.half_life().into_base().to_bits(),
            lambda.half_life().into_base().to_bits()
        );
        assert_eq!(
            k.mean_life().into_base().to_bits(),
            lambda.mean_life().into_base().to_bits()
        );
        assert_eq!(
            k.remaining_fraction(half_life).into_base().to_bits(),
            lambda.remaining_fraction(half_life).into_base().to_bits()
        );

        let bridged: DecayConstant = k.decay_constant();
        assert_eq!(bridged.into_base().to_bits(), k.into_base().to_bits());
        let back = FirstOrderRateConstant::from_decay_constant(bridged);
        assert_eq!(back.into_base().to_bits(), k.into_base().to_bits());
    }
}

#[test]
fn first_order_rate_constant_is_its_own_reciprocal_time() {
    let tag = TypeId::of::<FirstOrderRateConstant>();
    assert_ne!(tag, TypeId::of::<Frequency>());
    assert_ne!(tag, TypeId::of::<DecayConstant>());
    assert_ne!(tag, TypeId::of::<TurnoverRate>());
    assert_eq!(size_of::<FirstOrderRateConstant<f32>>(), size_of::<f32>());
}

// ---------------------------------------------------------------- #221 ----

#[test]
fn volt_ampere_reads_apparent_and_reactive_power() {
    type S = dimensions::ApparentPower;
    type Q = dimensions::ReactivePower;
    assert_eq!(scale::<VoltAmpere, S>(), 1.0_f64.to_bits());
    assert_eq!(<VoltAmpere as LinearUnit<S>>::SYMBOL, "V·A");
    assert_eq!(
        <Prefixed<Kilo, VoltAmpere> as LinearUnit<S>>::SYMBOL,
        "kV·A"
    );
    assert_eq!(
        <Prefixed<Mega, VoltAmpere> as LinearUnit<S>>::SYMBOL,
        "MV·A"
    );
    assert_eq!(
        scale::<Prefixed<Kilo, VoltAmpere>, S>(),
        1.0e3_f64.to_bits()
    );
    assert_eq!(
        scale::<Prefixed<Mega, VoltAmpere>, Q>(),
        1.0e6_f64.to_bits()
    );

    // A 2.5 kV·A transformer rating.
    let rating = ApparentPower::from_unit::<Prefixed<Kilo, VoltAmpere>>(2.5_f64);
    assert_eq!(rating.into_base().to_bits(), 2500.0_f64.to_bits());
    assert_eq!(
        rating.in_unit::<VoltAmpere>().to_bits(),
        2500.0_f64.to_bits()
    );
    let sum: ApparentPower = rating + ApparentPower::from_unit::<VoltAmpere>(500.0);
    assert_eq!(sum.into_base().to_bits(), 3000.0_f64.to_bits());

    // The reactive-power readings are unchanged.
    let q = ReactivePower::from_unit::<VoltAmpere>(600.0_f64);
    assert_eq!(q.in_unit::<Var>().to_bits(), 600.0_f64.to_bits());

    let tag = TypeId::of::<ApparentPower>();
    assert_ne!(tag, TypeId::of::<ReactivePower>());
    assert_ne!(tag, TypeId::of::<Power>());
}

// ---------------------------------------------------------------- #257 ----

#[test]
fn angular_wavenumber_bridges_wavenumber_and_wavelength() {
    type K = dimensions::AngularWavenumber;
    assert_eq!(scale::<RadianPerMeter, K>(), 1.0_f64.to_bits());
    assert_eq!(<RadianPerMeter as LinearUnit<K>>::SYMBOL, "rad/m");

    // λ = 0.5 m: σ = 2 m⁻¹ and k = 4π rad/m.
    let four_pi = 12.566_370_614_359_172_f64;
    let sigma = Wavenumber::from_unit::<PerMeter>(2.0_f64);
    let k = AngularWavenumber::from_wavenumber(sigma);
    assert!(ulps(k.in_unit::<RadianPerMeter>(), four_pi) <= 1);
    assert!(ulps(k.wavenumber().into_base(), 2.0) <= 1);

    let wavelength = Length::from_base(0.5_f64);
    let from_length = AngularWavenumber::from_wavelength(wavelength);
    assert!(ulps(from_length.into_base(), four_pi) <= 1);
    assert!(ulps(from_length.wavelength().into_base(), 0.5) <= 1);

    // One wavelength accumulates one full cycle of phase.
    let phase: Angle = from_length.phase(wavelength);
    assert!(ulps(phase.into_base(), TAU) <= 2);

    let added: AngularWavenumber = k + from_length;
    assert!(ulps(added.into_base(), 2.0 * four_pi) <= 2);
    assert_ne!(
        TypeId::of::<AngularWavenumber>(),
        TypeId::of::<Wavenumber>()
    );
}

// ---------------------------------------------------------------- #241 ----

#[test]
fn elastic_modulus_uses_the_pascal_family_and_bridges_pressure() {
    type E = dimensions::ElasticModulus;
    assert_eq!(scale::<Pascal, E>(), 1.0_f64.to_bits());
    assert_eq!(scale::<Kilopascal, E>(), 1.0e3_f64.to_bits());
    assert_eq!(scale::<Megapascal, E>(), 1.0e6_f64.to_bits());
    assert_eq!(scale::<Prefixed<Giga, Pascal>, E>(), 1.0e9_f64.to_bits());

    // Steel: E = 200 GPa.
    let young = ElasticModulus::from_unit::<Prefixed<Giga, Pascal>>(200.0_f64);
    assert_eq!(young.into_base().to_bits(), 2.0e11_f64.to_bits());
    assert_eq!(young.in_unit::<Megapascal>().to_bits(), 2.0e5_f64.to_bits());

    // Modulus algebra is closed: K = λ + 2μ/3.
    let lambda = ElasticModulus::from_unit::<Prefixed<Giga, Pascal>>(100.0_f64);
    let mu = ElasticModulus::from_unit::<Prefixed<Giga, Pascal>>(75.0_f64);
    let bulk: ElasticModulus = lambda + mu * 2.0 / 3.0;
    assert_eq!(bulk.into_base().to_bits(), 1.5e11_f64.to_bits());

    // The bridge is lossless both ways.
    let quoted = Pressure::from_base(2.2e9_f64);
    let water = ElasticModulus::from_pressure(quoted);
    assert_eq!(water.into_base().to_bits(), quoted.into_base().to_bits());
    assert_eq!(
        water.pressure().into_base().to_bits(),
        quoted.into_base().to_bits()
    );
    // Newton–Laplace through the bridge: c² = K/ρ.
    let c = MassDensity::from_base(1000.0_f64).sound_speed(water.pressure());
    let c2 = c.into_base() * c.into_base();
    assert!((c2 - 2.2e6).abs() <= 2.2e6 * 4.0 * f64::EPSILON);

    let tag = TypeId::of::<ElasticModulus>();
    assert_ne!(tag, TypeId::of::<Pressure>());
    assert_ne!(tag, TypeId::of::<Stress>());
}

// ------------------------------------------------------------ tags --------

#[test]
fn new_semantic_tags_extend_the_vocabulary_in_order() {
    for (name, tag, discriminant) in [
        ("first_order_rate", SemanticTag::FirstOrderRateConstant, 35),
        ("apparent_power", SemanticTag::ApparentPower, 36),
        ("angular_wavenumber", SemanticTag::AngularWavenumber, 37),
        ("elastic_modulus", SemanticTag::ElasticModulus, 38),
    ] {
        assert_eq!(SemanticTag::from_name(name), Some(tag));
        assert_eq!(tag.name(), name);
        assert_eq!(tag.discriminant(), discriminant);
        // Framed coordinate records bound names at the longest prior name.
        assert!(name.len() <= "temperature_difference".len());
    }
}
