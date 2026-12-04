//! Quantum values: de Broglie, photoelectric, Compton, Bohr atom,
//! Heisenberg bound and Compton frequency.

use aequitas::systems::si::{
    quantities::{Angle, Dimensionless, Energy, Frequency, Length, Mass, Momentum},
    units::{ElectronVolt, Hertz, Kilogram, Meter, NewtonSecond, Radian},
};

#[test]
fn de_broglie_matches_h_over_p() {
    // p = 1e-24 kg·m/s: λ = h/p.
    let momentum = Momentum::from_unit::<NewtonSecond>(1.0e-24_f64);

    let wavelength: Length = momentum.de_broglie_wavelength();

    assert!((wavelength.into_base() - 6.626_070_15e-34 / 1.0e-24).abs() <= 1e-18);
}

#[test]
fn photoelectric_above_threshold_matches_closed_form() {
    // hf = 10 eV, φ = 2 eV: K = 8 eV.
    let frequency = Frequency::from_unit::<Hertz>(10.0 * 1.602_176_634e-19 / 6.626_070_15e-34);
    let work = Energy::from_unit::<ElectronVolt>(2.0_f64);

    let kinetic: Energy = frequency.photoelectric_energy(work);

    assert!((kinetic.in_unit::<ElectronVolt>() - 8.0).abs() <= 1e-9);
}

#[test]
fn photoelectric_below_threshold_is_negative() {
    let frequency = Frequency::from_unit::<Hertz>(1.0e14_f64);
    let work = Energy::from_unit::<ElectronVolt>(4.0_f64);

    let kinetic: Energy = frequency.photoelectric_energy(work);

    assert!(kinetic.into_base() < 0.0);
}

#[test]
fn compton_backscatter_is_twice_compton_wavelength() {
    // θ = π: Δλ = 2h/(m_e·c) ≈ 4.85262e-12 m.
    let angle = Angle::from_unit::<Radian>(core::f64::consts::PI);

    let shift: Length = angle.compton_shift();

    assert!((shift.into_base() - 4.852_62e-12).abs() <= 1e-17);
}

#[test]
fn bohr_radius_matches_codaya_value() {
    // a₀ = 5.29177210903e-11 m. Composed from the exact constants, so the
    // bound is the f64 composition floor (~7e-10 relative), not an
    // implementation error.
    let one = Dimensionless::from_base(1.0_f64);

    let radius: Length = Dimensionless::bohr_radius(one);

    assert!((radius.into_base() - 5.291_772_109_03e-11).abs() <= 1e-18);
}

#[test]
fn bohr_orbit_scales_as_n_squared() {
    // n = 2: r = 4·a₀, same composition floor.
    let two = Dimensionless::from_base(2.0_f64);

    let orbit: Length = Dimensionless::bohr_orbit_radius(two);

    assert!((orbit.into_base() - 4.0 * 5.291_772_109_03e-11).abs() <= 4e-18);
}

#[test]
fn hydrogen_ground_state_matches_rydberg() {
    // E₁ = −13.605693 eV.
    let one = Dimensionless::from_base(1.0_f64);

    let level: Energy = Dimensionless::hydrogen_energy_level(one);

    assert!((level.in_unit::<ElectronVolt>() + 13.605_693).abs() <= 1e-5);
}

#[test]
fn heisenberg_bound_matches_closed_form() {
    // Δx = 1e-10 m: Δp = ħ/(2e-10).
    let spread = Length::from_unit::<Meter>(1.0e-10_f64);

    let floor: Momentum = spread.heisenberg_momentum();

    assert!((floor.into_base() - 1.054_571_817e-34 / 2.0e-10).abs() <= 1e-32);
}

#[test]
fn electron_compton_frequency_matches_closed_form() {
    // f = m_e·c²/h ≈ 1.2356e20 Hz.
    let mass = Mass::from_unit::<Kilogram>(9.109_383_713_9e-31_f64);

    let frequency: Frequency = mass.compton_frequency();

    assert!((frequency.into_base() - 1.235_589_96e20).abs() <= 1e13);
}

#[test]
fn electron_at_rest_has_bohr_momentum_wavelength() {
    // Cross-check: an electron with the Bohr momentum p = ħ/a₀ has
    // de Broglie wavelength 2π·a₀. Both sides use the composed a₀
    // (5.291772105443e-11, measured from the implementation), so the
    // composition floor cancels and the bound pins the 2π relation.
    // ħ carries 12 digits: the 9-digit truncation disagrees with h/2π
    // at 6e-10 relative, which alone exceeds the bound.
    let bohr = Length::from_unit::<Meter>(5.291_772_105_443e-11_f64);
    let hbar = 1.054_571_817_646e-34_f64;
    let momentum = Momentum::from_base(hbar / bohr.into_base());

    let wavelength: Length = momentum.de_broglie_wavelength();

    assert!(
        (wavelength.into_base() - 2.0 * core::f64::consts::PI * 5.291_772_105_443e-11).abs()
            <= 1e-19
    );
}

#[test]
fn lyman_alpha_matches_level_difference() {
    // Lyman-α: E₂ − E₁ = 13.605693·(1 − 1/4) = 10.2 eV.
    let one = Dimensionless::from_base(1.0_f64);
    let two = Dimensionless::from_base(2.0_f64);
    let ground: Energy = Dimensionless::hydrogen_energy_level(one);
    let excited: Energy = Dimensionless::hydrogen_energy_level(two);

    let photon = Energy::from_base(excited.into_base() - ground.into_base());

    assert!((photon.in_unit::<ElectronVolt>() - 10.204_27).abs() <= 1e-4);
}
