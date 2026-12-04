//! Statistical-mechanics values: Maxwell–Boltzmann speeds, equipartition,
//! Boltzmann factor, thermal voltage and the speed distribution.

use aequitas::systems::si::{
    quantities::{
        Dimensionless, ElectricPotential, Energy, Mass, ReciprocalVelocity,
        ThermodynamicTemperature, Velocity,
    },
    units::{Kelvin, MeterPerSecond, Volt},
};

const KB: f64 = 1.380_649e-23;

#[test]
fn maxwell_speeds_match_closed_forms() {
    // N₂ at 300 K: m = 28.0134 u = 4.6517e-26 kg.
    let mass = Mass::from_base(28.0134 * 1.660_539_066_60e-27_f64);
    let temp = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);

    let most_probable: Velocity = mass.maxwell_most_probable_speed(temp);
    let mean: Velocity = mass.maxwell_mean_speed(temp);
    let rms: Velocity = mass.maxwell_rms_speed(temp);

    let m = 28.0134 * 1.660_539_066_60e-27_f64;
    assert!((most_probable.into_base() - (2.0 * KB * 300.0 / m).sqrt()).abs() <= 1e-9);
    assert!(
        (mean.into_base() - (8.0 * KB * 300.0 / (core::f64::consts::PI * m)).sqrt()).abs() <= 1e-9
    );
    assert!((rms.into_base() - (3.0 * KB * 300.0 / m).sqrt()).abs() <= 1e-9);
    // Ordering v_p < v̄ < v_rms.
    assert!(most_probable.into_base() < mean.into_base());
    assert!(mean.into_base() < rms.into_base());
}

#[test]
fn equipartition_monatomic_matches_three_halves_kt() {
    let mass = Mass::from_base(1.0_f64);
    let temp = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);
    let three = Dimensionless::from_base(3.0_f64);

    let energy: Energy = mass.equipartition_energy(temp, three);

    assert!((energy.into_base() - 1.5 * KB * 300.0).abs() <= 1e-25);
}

#[test]
fn boltzmann_factor_matches_closed_form() {
    // E = k·300 K at T = 300 K: factor = 1/e.
    let energy = Energy::from_base(KB * 300.0_f64);
    let temp = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);

    let factor: Dimensionless = energy.boltzmann_factor(temp);

    assert!((factor.into_base() - (-1.0_f64).exp()).abs() <= 1e-15);
}

#[test]
fn thermal_voltage_at_room_temperature() {
    // V_T = k·300/e ≈ 25.85 mV.
    let temp = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);

    let voltage: ElectricPotential = ElectricPotential::thermal_voltage(temp);

    assert!((voltage.in_unit::<Volt>() - 0.025_852).abs() <= 1e-6);
}

#[test]
fn maxwell_density_peaks_at_most_probable_speed() {
    // The density maximum sits at v_p: f(v_p) > f(v_p/2) and f(v_p) > f(2 v_p).
    let mass = Mass::from_base(28.0134 * 1.660_539_066_60e-27_f64);
    let temp = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);
    let peak: Velocity = mass.maxwell_most_probable_speed(temp);
    let half = Velocity::from_base(peak.into_base() / 2.0);
    let double = Velocity::from_base(peak.into_base() * 2.0);

    let at_peak: ReciprocalVelocity = peak.maxwell_density(mass, temp);
    let at_half: ReciprocalVelocity = half.maxwell_density(mass, temp);
    let at_double: ReciprocalVelocity = double.maxwell_density(mass, temp);

    assert!(at_peak.into_base() > at_half.into_base());
    assert!(at_peak.into_base() > at_double.into_base());
}

#[test]
fn maxwell_density_matches_closed_form() {
    // Direct evaluation at v = 100 m/s for N₂ at 300 K.
    let mass = Mass::from_base(28.0134 * 1.660_539_066_60e-27_f64);
    let temp = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);
    let speed = Velocity::from_unit::<MeterPerSecond>(100.0_f64);

    let density: ReciprocalVelocity = speed.maxwell_density(mass, temp);

    let m = 28.0134 * 1.660_539_066_60e-27_f64;
    let want = 4.0
        * core::f64::consts::PI
        * (m / (2.0 * core::f64::consts::PI * KB * 300.0)).powf(1.5)
        * 100.0
        * 100.0
        * (-m * 100.0 * 100.0 / (2.0 * KB * 300.0)).exp();
    assert!((density.into_base() - want).abs() / want.abs() <= 1e-12);
}
