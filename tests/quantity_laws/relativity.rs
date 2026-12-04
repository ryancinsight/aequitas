//! Special-relativity values: Lorentz factor, dilation, contraction,
//! mass–energy, momentum and velocity addition.

use aequitas::systems::si::{
    quantities::{Energy, Length, Mass, Time, Velocity},
    units::{Joule, Kilogram, Meter, MeterPerSecond, NewtonSecond, Second},
};

const LIGHT: f64 = 299_792_458.0;

#[test]
fn lorentz_factor_matches_closed_form() {
    // v = 0.6c: γ = 1/0.8 = 1.25.
    let velocity = Velocity::from_unit::<MeterPerSecond>(0.6 * LIGHT);

    let gamma = velocity.lorentz_factor();

    assert!((gamma.into_base() - 1.25).abs() <= 1e-12);
}

#[test]
fn lorentz_factor_is_unity_at_rest() {
    let velocity = Velocity::from_base(0.0_f64);

    assert!((velocity.lorentz_factor().into_base() - 1.0).abs() <= 1e-15);
}

#[test]
fn time_dilation_and_length_contraction_are_reciprocal() {
    // v = 0.6c, γ = 1.25: 1 s proper -> 1.25 s dilated; 1 m proper -> 0.8 m.
    let velocity = Velocity::from_unit::<MeterPerSecond>(0.6 * LIGHT);

    let dilated: Time = Time::from_unit::<Second>(1.0_f64).dilated(velocity);
    let contracted: Length = Length::from_unit::<Meter>(1.0_f64).contracted(velocity);

    assert!((dilated.in_unit::<Second>() - 1.25).abs() <= 1e-12);
    assert!((contracted.in_unit::<Meter>() - 0.80).abs() <= 1e-12);
}

#[test]
fn rest_energy_of_one_kilogram_matches_c_squared() {
    let mass = Mass::from_unit::<Kilogram>(1.0_f64);

    let energy: Energy = mass.rest_energy();

    assert!((energy.in_unit::<Joule>() - LIGHT * LIGHT).abs() <= 1.0);
}

#[test]
fn relativistic_energy_scales_by_gamma() {
    // 1 kg at 0.6c: E = 1.25 c².
    let mass = Mass::from_unit::<Kilogram>(1.0_f64);
    let velocity = Velocity::from_unit::<MeterPerSecond>(0.6 * LIGHT);

    let energy: Energy = mass.relativistic_energy(velocity);

    assert!((energy.in_unit::<Joule>() - 1.25 * LIGHT * LIGHT).abs() <= 1.0);
}

#[test]
fn relativistic_momentum_matches_closed_form() {
    use aequitas::systems::si::quantities::Momentum;
    // 1 kg at 0.6c: p = 1.25 · 0.6c = 0.75c.
    let mass = Mass::from_unit::<Kilogram>(1.0_f64);
    let velocity = Velocity::from_unit::<MeterPerSecond>(0.6 * LIGHT);

    let momentum: Momentum = mass.relativistic_momentum(velocity);

    assert!((momentum.in_unit::<NewtonSecond>() - 0.75 * LIGHT).abs() <= 1e-3);
}

#[test]
fn invariant_mass_recovers_rest_mass() {
    // E = 1.25c², p = 0.75c (1 kg at 0.6c): m = sqrt(E² − (pc)²)/c² = 1 kg.
    let energy = Energy::from_unit::<Joule>(1.25 * LIGHT * LIGHT);
    let momentum =
        aequitas::systems::si::quantities::Momentum::from_unit::<NewtonSecond>(0.75 * LIGHT);

    let mass: Mass = energy.invariant_mass(momentum);

    assert!((mass.in_unit::<Kilogram>() - 1.0).abs() <= 1e-9);
}

#[test]
fn velocity_addition_stays_subluminal() {
    // 0.5c ⊕ 0.5c = 0.8c.
    let half = Velocity::from_unit::<MeterPerSecond>(0.5 * LIGHT);

    let combined = half.relativistic_sum(half);

    assert!((combined.in_unit::<MeterPerSecond>() - 0.8 * LIGHT).abs() <= 1e-6);
    assert!(combined.into_base() < LIGHT);
}

#[test]
fn velocity_addition_reduces_to_galilean_sum_at_low_speed() {
    // 100 m/s ⊕ 200 m/s ≈ 300 m/s to 1e-9 relative.
    let slow = Velocity::from_unit::<MeterPerSecond>(100.0_f64);
    let slower = Velocity::from_unit::<MeterPerSecond>(200.0_f64);

    let combined = slow.relativistic_sum(slower);

    assert!((combined.in_unit::<MeterPerSecond>() - 300.0).abs() / 300.0 <= 1e-9);
}
