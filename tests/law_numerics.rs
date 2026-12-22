//! Numerical regressions for the named laws: IEEE square roots (#218),
//! the cancellation-free Bateman daughter (#260), narrow-scalar parity of the
//! composite atomic constants (#216), the exact defining speed of light
//! (#222) and the documented NaN/∞ domains (#215).
//!
//! Oracles are independent of the implementation: 60-digit decimal values
//! of the closed forms, the exact defining constant, or the binary64 law
//! itself when checking binary32 parity.

use aequitas::systems::si::{
    constants::SPEED_OF_LIGHT,
    quantities::{
        Angle, Area, DecayConstant, Dimensionless, Energy, Length, MagneticPermeability, Momentum,
        NumberDensity, Permittivity, Time, Velocity,
    },
};

fn relative_error(got: f64, want: f64) -> f64 {
    ((got - want) / want).abs()
}

#[test]
fn sqrt_follows_ieee_754_at_the_signed_edges() {
    let negative_infinity: Length = Area::from_base(f64::NEG_INFINITY).sqrt();
    assert!(negative_infinity.into_base().is_nan());

    let negative_zero: Length = Area::from_base(-0.0_f64).sqrt();
    assert_eq!(negative_zero.into_base().to_bits(), (-0.0_f64).to_bits());

    let negative: Length = Area::from_base(-4.0_f64).sqrt();
    assert!(negative.into_base().is_nan());

    let positive: Length = Area::from_base(2.0_f64).sqrt();
    assert_eq!(positive.into_base().to_bits(), 2.0_f64.sqrt().to_bits());
}

#[test]
fn bateman_daughter_is_accurate_for_near_equal_constants() {
    // N₀ = 1, λ₁ = 1 s⁻¹, t = 1 s; references are the closed form evaluated
    // at 60 digits for the binary64 value of λ₂.
    let parent = DecayConstant::from_base(1.0_f64);
    let one = Dimensionless::from_base(1.0_f64);
    let elapsed = Time::from_base(1.0_f64);
    for (daughter, want) in [
        (1.000_000_000_001_f64, 0.367_879_441_171_258_37),
        (1.000_000_001, 0.367_879_440_987_502_6),
    ] {
        let got = parent
            .daughter_number(one, DecayConstant::from_base(daughter), elapsed)
            .into_base();
        assert!(
            relative_error(got, want) < 1e-15,
            "{daughter}: {got} vs {want}"
        );
    }
}

#[test]
fn bateman_daughter_is_accurate_in_binary32() {
    let parent = DecayConstant::from_base(1.0_f32);
    let one = Dimensionless::from_base(1.0_f32);
    let elapsed = Time::from_base(1.0_f32);
    for (daughter, want) in [
        (1.0_f32 + 1.0e-4, 0.367_861_044_760_420_9_f64),
        (1.0_f32 + 1.0e-3, 0.367_695_554_158_989_1),
    ] {
        let got = parent
            .daughter_number(one, DecayConstant::from_base(daughter), elapsed)
            .into_base();
        assert!(relative_error(f64::from(got), want) < 4.0 * f64::from(f32::EPSILON));
    }
}

#[test]
fn bateman_daughter_takes_the_equal_constant_limit_and_wide_separations() {
    let one = Dimensionless::from_base(1.0_f64);
    let elapsed = Time::from_base(1.0_f64);
    let rate = DecayConstant::from_base(1.0_f64);
    // Equal constants: N₀·λt·e^(−λt) = e⁻¹.
    let limit = rate.daughter_number(one, rate, elapsed).into_base();
    assert!(relative_error(limit, 0.367_879_441_171_442_33) < 1e-15);
    // A fast parent feeding a slow daughter: e^(+790) must not overflow.
    let wide = DecayConstant::from_base(800.0_f64)
        .daughter_number(one, DecayConstant::from_base(10.0), elapsed)
        .into_base();
    assert!(relative_error(wide, 4.597_461_241_770_618e-5) < 1e-14);
    // Infinite time and a huge N₀·λt both decay to no daughter, not ∞·0.
    let forever = rate
        .daughter_number(
            one,
            DecayConstant::from_base(2.0),
            Time::from_base(f64::INFINITY),
        )
        .into_base();
    assert_eq!(forever.to_bits(), 0.0_f64.to_bits());
    let huge = DecayConstant::from_base(1.0_f32)
        .daughter_number(
            Dimensionless::from_base(6.0e23_f32),
            DecayConstant::from_base(2.0),
            Time::from_base(1.0e15),
        )
        .into_base();
    assert_eq!(huge.to_bits(), 0.0_f32.to_bits());
    // No time elapsed: no daughter.
    let none = rate
        .daughter_number(one, DecayConstant::from_base(2.0), Time::from_base(0.0))
        .into_base();
    assert_eq!(none.to_bits(), 0.0_f64.to_bits());
}

fn assert_binary32_parity(narrow: f32, wide: f64) {
    assert!(narrow.is_finite(), "binary32 result {narrow} is not finite");
    assert!(
        relative_error(f64::from(narrow), wide) < 4.0 * f64::from(f32::EPSILON),
        "{narrow} vs {wide}"
    );
}

#[test]
fn atomic_laws_keep_binary32_parity() {
    let radius_32: Length<f32> = Dimensionless::bohr_radius(Dimensionless::from_base(1.0_f32));
    let radius_64: Length = Dimensionless::bohr_radius(Dimensionless::from_base(1.0_f64));
    assert_binary32_parity(radius_32.into_base(), radius_64.into_base());

    let orbit_32: Length<f32> = Dimensionless::bohr_orbit_radius(Dimensionless::from_base(3.0_f32));
    let orbit_64: Length = Dimensionless::bohr_orbit_radius(Dimensionless::from_base(3.0_f64));
    assert_binary32_parity(orbit_32.into_base(), orbit_64.into_base());

    let level_32: Energy<f32> =
        Dimensionless::hydrogen_energy_level(Dimensionless::from_base(2.0_f32));
    let level_64: Energy = Dimensionless::hydrogen_energy_level(Dimensionless::from_base(2.0_f64));
    assert_binary32_parity(level_32.into_base(), level_64.into_base());

    let plasma_32 = NumberDensity::from_base(1.0e18_f32).plasma_frequency();
    let plasma_64 = NumberDensity::from_base(1.0e18_f64).plasma_frequency();
    assert_binary32_parity(plasma_32.into_base(), plasma_64.into_base());
}

#[test]
fn medium_speeds_scale_the_exact_defining_constant() {
    let one = Dimensionless::from_base(1.0_f64);
    let vacuum: Velocity = MagneticPermeability::medium_wave_speed(one, one);
    assert_eq!(
        vacuum.into_base().to_bits(),
        SPEED_OF_LIGHT.into_base().to_bits()
    );

    let glass: Velocity = Permittivity::dielectric_wave_speed(Dimensionless::from_base(4.0_f64));
    assert_eq!(glass.into_base().to_bits(), 149_896_229.0_f64.to_bits());
}

#[test]
fn out_of_domain_laws_return_nan_or_infinity() {
    assert!(
        Angle::asin_value(Dimensionless::from_base(1.2_f64))
            .into_base()
            .is_nan()
    );

    let incidence = Angle::from_base(60.0_f64.to_radians());
    let reflected = incidence.snell_transmit(
        Dimensionless::from_base(1.5_f64),
        Dimensionless::from_base(1.0_f64),
    );
    assert!(reflected.into_base().is_nan());

    let no_critical = Angle::critical_angle(
        Dimensionless::from_base(1.0_f64),
        Dimensionless::from_base(1.5_f64),
    );
    assert!(no_critical.into_base().is_nan());

    let light = SPEED_OF_LIGHT.into_base();
    let diverged = Velocity::from_base(light).lorentz_factor().into_base();
    assert!(diverged.is_infinite() && diverged.is_sign_positive());
    assert!(
        Velocity::from_base(1.1 * light)
            .lorentz_factor()
            .into_base()
            .is_nan()
    );

    let tachyonic = Energy::from_base(1.0_f64).invariant_mass(Momentum::from_base(2.0 / light));
    assert!(tachyonic.into_base().is_nan());
}

#[test]
fn law_numerics_avoid_f32_overflow_and_inf_nan() {
    use aequitas::systems::si::quantities::{
        Frequency, Intensity, Mass, StandardGravitationalParameter,
    };

    // Equal decay rates at t = +inf must decay to 0.0, not 0.0 * inf = NaN.
    let rate = DecayConstant::from_base(1.0_f64);
    let decayed = rate
        .daughter_number(
            Dimensionless::from_base(100.0_f64),
            rate,
            Time::from_base(f64::INFINITY),
        )
        .into_base();
    assert_eq!(decayed.to_bits(), 0.0_f64.to_bits());

    // Pluto aphelion (~49.3 AU) overflows r^3 in f32 when unfactored.
    let mu_sun = StandardGravitationalParameter::from_base(1.327_124_4e20_f32);
    let pluto_r = Length::from_base(7.375_93e12_f32);
    let period = mu_sun.orbital_period(pluto_r).into_base();
    let free_fall = mu_sun.free_fall_time(pluto_r).into_base();
    assert!(period.is_finite() && period > 0.0);
    assert!(free_fall.is_finite() && free_fall > 0.0);

    // 250 kg rest energy overflows E^2 in f32 when unfactored.
    let heavy = Mass::from_base(250.0_f32);
    let recovered = heavy
        .rest_energy()
        .invariant_mass(Momentum::from_base(0.0_f32))
        .into_base();
    assert!(recovered.is_finite());
    assert!((recovered - 250.0_f32).abs() < 1e-3);

    // Intense optical pulse in f32 overflows I/(h*f) before dividing by N_A.
    let flux = Intensity::from_base(2.0e20_f32)
        .molar_photon_flux(Frequency::from_base(5.0e14_f32))
        .into_base();
    assert!(flux.is_finite() && flux > 0.0);

    // Small-angle Compton shift avoids 1 - cos(theta) cancellation.
    let small = Angle::from_base(1e-7_f64).compton_shift().into_base();
    assert!(small > 0.0);
}
