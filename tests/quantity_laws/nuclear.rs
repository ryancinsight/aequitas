//! Nuclear decay values: half-life/mean-life relations, the exponential
//! law, activity, and the two-step Bateman daughter population.

use aequitas::systems::si::{
    quantities::{Activity, DecayConstant, Dimensionless, Time},
    units::{Becquerel, Second},
};

/// One year in seconds (365.25 days, the Julian year).
const YEAR: f64 = 365.25 * 86_400.0;

#[test]
fn carbon_14_lambda_matches_closed_form() {
    // C-14 half-life 5700 yr: λ = ln2/t½ ≈ 3.857e-12 s⁻¹.
    let half = Time::from_unit::<Second>(5700.0 * YEAR);

    let lambda: DecayConstant = DecayConstant::from_half_life(half);

    let want = core::f64::consts::LN_2 / (5700.0 * YEAR);
    assert!((lambda.into_base() - want).abs() <= 1e-20);
}

#[test]
fn half_life_round_trips_through_lambda() {
    // t½ → λ → t½ is the identity to f64 precision.
    let half = Time::from_unit::<Second>(4.468e9 * YEAR);

    let lambda: DecayConstant = DecayConstant::from_half_life(half);

    assert!((lambda.half_life().into_base() - half.into_base()).abs() <= 1.0);
}

#[test]
fn mean_life_is_half_life_over_ln_two() {
    // τ = t½/ln2 exactly (both divide the same λ).
    let half = Time::from_unit::<Second>(12.32 * YEAR);

    let lambda: DecayConstant = DecayConstant::from_half_life(half);

    let want = half.into_base() / core::f64::consts::LN_2;
    assert!((lambda.mean_life().into_base() - want).abs() <= 1e-4);
}

#[test]
fn remaining_fraction_is_one_half_after_one_half_life() {
    // The exponential law evaluated at t = t½ is exactly 1/2.
    let half = Time::from_unit::<Second>(30.08 * YEAR);
    let lambda: DecayConstant = DecayConstant::from_half_life(half);

    let fraction: Dimensionless = lambda.remaining_fraction(half);

    assert!((fraction.into_base() - 0.5).abs() <= 1e-15);
}

#[test]
fn activity_of_one_mole_of_tritium_matches_closed_form() {
    // A = λN: N = N_A nuclei of H-3 (t½ = 12.32 yr).
    let half = Time::from_unit::<Second>(12.32 * YEAR);
    let lambda: DecayConstant = DecayConstant::from_half_life(half);
    let nuclei = Dimensionless::from_base(6.022_140_76e23_f64);

    let activity: Activity = lambda.activity(nuclei);

    let want = core::f64::consts::LN_2 / (12.32 * YEAR) * 6.022_140_76e23;
    assert!((activity.in_unit::<Becquerel>() - want).abs() / want <= 1e-12);
}

#[test]
fn bateman_daughter_matches_closed_form() {
    // Two-step chain with λ₁ = 1/s, λ₂ = 3/s from N₀ = 1000:
    // N₂(1) = 1000·1/2·(e⁻¹ − e⁻³) ≈ 159.046.
    let parent = DecayConstant::from_base(1.0);
    let daughter = DecayConstant::from_base(3.0);
    let initial = Dimensionless::from_base(1000.0);
    let elapsed = Time::from_unit::<Second>(1.0);

    let n2: Dimensionless = parent.daughter_number(initial, daughter, elapsed);

    let want = 1000.0 * ((-1.0_f64).exp() - (-3.0_f64).exp()) / 2.0;
    assert!((n2.into_base() - want).abs() <= 1e-9);
}

#[test]
fn bateman_secular_equilibrium_matches_ratio() {
    // λ₂ ≫ λ₁ (daughter much shorter-lived): after many daughter
    // half-lives the daughter tracks N₁·λ₁/λ₂ (secular equilibrium).
    let parent = DecayConstant::from_base(1.0e-6);
    let daughter = DecayConstant::from_base(1.0);
    let initial = Dimensionless::from_base(1.0e12);
    let elapsed = Time::from_unit::<Second>(100.0);

    let n2: Dimensionless = parent.daughter_number(initial, daughter, elapsed);

    // N₁(100) ≈ N₀·e^(−1e−4) and N₂ ≈ N₁·λ₁/λ₂. Tolerance 1e-5: secular
    // equilibrium itself errs at λ₁/λ₂ = 1e-6 (the 1/(λ₂−λ₁) denominator),
    // so the bound sits one order above the approximation floor.
    let n1 = 1.0e12 * (-1.0e-6 * 100.0_f64).exp();
    assert!((n2.into_base() - n1 * 1.0e-6).abs() / (n1 * 1.0e-6) <= 1e-5);
}
