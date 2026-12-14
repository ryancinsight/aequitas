//! Gravitation values: escape and orbital velocities, Kepler periods,
//! surface gravity, Schwarzschild radius, Hill sphere and Roche limit.

use aequitas::systems::si::{
    quantities::{
        Acceleration, Dimensionless, Length, Mass, MassDensity, StandardGravitationalParameter,
        Time, Velocity,
    },
    units::{Kilogram, KilogramPerCubicMeter, Meter, Second},
};

const G: f64 = 6.674_30e-11;
const C: f64 = 299_792_458.0;

fn earth_mu() -> StandardGravitationalParameter<f64> {
    Mass::from_unit::<Kilogram>(5.972_37e24_f64).gravitational_parameter()
}

#[test]
fn earth_mu_matches_closed_form() {
    // μ = G·M from the same inputs the implementation multiplies:
    // 6.67430e-11 × 5.97237e24. This pins the composition to f64 precision.
    // (Against the published μ⊕ = 3.986004418e14 it sits 3.4e-5 high —
    // input rounding between central G and rounded Earth mass, dominated by
    // G's own 2.2e-5 uncertainty, not an implementation error.)
    let mu = earth_mu();

    assert!((mu.into_base() - 6.674_30e-11 * 5.972_37e24).abs() / 3.986_004_418e14 <= 1e-12);
}

#[test]
fn escape_velocity_of_earth_matches_closed_form() {
    // v_e = sqrt(2μ/R), R = 6371 km: ≈ 11.186 km/s.
    let mu = earth_mu();
    let radius = Length::from_unit::<Meter>(6_371_000.0_f64);

    let velocity: Velocity = mu.escape_velocity(radius);

    assert!((velocity.into_base() - 11_186.0).abs() <= 1.0);
}

#[test]
fn circular_orbit_velocity_matches_closed_form() {
    // LEO at 400 km altitude: v = sqrt(μ/r), r = 6771 km: ≈ 7.67 km/s.
    let mu = earth_mu();
    let radius = Length::from_unit::<Meter>(6_771_000.0_f64);

    let velocity: Velocity = mu.circular_orbit_velocity(radius);

    assert!((velocity.into_base() - 7672.0).abs() <= 1.0);
}

#[test]
fn leo_period_matches_closed_form() {
    // T = 2π√(r³/μ) for r = 6771 km: ≈ 5544 s (≈ 92.4 min).
    let mu = earth_mu();
    let radius = Length::from_unit::<Meter>(6_771_000.0_f64);

    let period: Time = mu.orbital_period(radius);

    // ±2 s: the G floor contributes ~0.1 s; the hand reference rounds last.
    assert!((period.in_unit::<Second>() - 5544.0).abs() <= 2.0);
}

#[test]
fn escape_to_circular_ratio_is_sqrt_two() {
    let ratio: Dimensionless<f64> = Dimensionless::escape_to_circular_ratio();

    assert!((ratio.into_base() - 2.0_f64.sqrt()).abs() <= 1e-15);
}

#[test]
fn surface_gravity_of_earth_matches_closed_form() {
    // g = G·M/r² from the same inputs, pinned to f64 precision (see the
    // μ test for why this differs from 9.80665 by input rounding).
    let earth = Mass::from_unit::<Kilogram>(5.972_37e24_f64);
    let radius = Length::from_unit::<Meter>(6_371_000.0_f64);

    let gravity: Acceleration = earth.surface_gravity(radius);

    let want = 6.674_30e-11 * 5.972_37e24 / 6_371_000.0_f64.powi(2);
    assert!((gravity.into_base() - want).abs() <= 1e-9);
}

#[test]
fn schwarzschild_radius_of_earth_is_nine_millimetres() {
    // r_s = 2GM/c² ≈ 8.87 mm for Earth.
    let earth = Mass::from_unit::<Kilogram>(5.972_37e24_f64);

    let radius: Length = earth.schwarzschild_radius();

    let want = 2.0 * G * 5.972_37e24 / (C * C);
    assert!((radius.into_base() - want).abs() <= 1e-9);
    assert!((radius.into_base() - 0.008_87).abs() <= 1e-5);
}

#[test]
fn hill_sphere_of_earth_matches_closed_form() {
    // r ≈ a·(m/3M)^{1/3}: a = 1 AU, m = 5.97e24, M = 1.99e30: ≈ 1.5e9 m.
    let orbit = Length::from_unit::<Meter>(1.495_978_707e11_f64);
    let earth = Mass::from_unit::<Kilogram>(5.972_37e24_f64);
    let sun = Mass::from_unit::<Kilogram>(1.988_47e30_f64);

    let hill: Length = orbit.hill_radius(earth, sun);

    assert!((hill.into_base() - 1.496_1e9).abs() <= 1e7);
}

#[test]
fn roche_limit_of_earth_moon_matches_the_satellite_radius_form() {
    // d = R_E·(2ρ_E/ρ_m)^{1/3}. The oracle is the independent mass form
    // R_m·(2M/m)^{1/3} ≈ 9.48e6 m for the rigid-body Moon (#214).
    let (earth_radius, earth_mass) = (6_371_000.0_f64, 5.972_37e24_f64);
    let (moon_radius, moon_mass) = (1_737_400.0_f64, 7.347_673e22_f64);
    let density = |mass: f64, radius: f64| {
        MassDensity::from_unit::<KilogramPerCubicMeter>(
            mass / (4.0 / 3.0 * core::f64::consts::PI * radius.powi(3)),
        )
    };

    let limit: Length = Length::from_unit::<Meter>(earth_radius).roche_limit(
        density(earth_mass, earth_radius),
        density(moon_mass, moon_radius),
    );

    let want = moon_radius * (2.0 * earth_mass / moon_mass).cbrt();
    assert!((want - 9_482_192.7).abs() < 0.1);
    assert!((limit.into_base() - want).abs() <= 1e-9 * want);
}

#[test]
fn free_fall_time_matches_closed_form() {
    // t = (π/2)·sqrt(r³/2μ) from r = 6771 km, with the same μ the
    // implementation composes (not the published μ⊕).
    let mu = earth_mu();
    let radius = Length::from_unit::<Meter>(6_771_000.0_f64);

    let fall: Time = mu.free_fall_time(radius);

    let mu_here = 6.674_30e-11 * 5.972_37e24_f64;
    let want = core::f64::consts::FRAC_PI_2 * (6_771_000.0_f64.powi(3) / (2.0 * mu_here)).sqrt();
    assert!((fall.into_base() - want).abs() <= 1e-9);
}
