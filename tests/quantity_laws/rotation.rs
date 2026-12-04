//! Rotation-law values: angular momentum, torque, rotational kinetic
//! energy and the angular-velocity inverse, over exact binary values.

use aequitas::systems::si::{
    quantities::{
        AngularAcceleration, AngularMomentum, AngularVelocity, Energy, MomentOfInertia, Torque,
    },
    units::{
        Joule, JouleSecond, KilogramSquareMeter, NewtonMeter, RadianPerSecond,
        RadianPerSecondSquared,
    },
};

#[test]
fn angular_momentum_matches_closed_form() {
    let inertia = MomentOfInertia::from_unit::<KilogramSquareMeter>(2.0_f64);
    let omega = AngularVelocity::from_unit::<RadianPerSecond>(3.0_f64);

    let momentum: AngularMomentum = inertia.angular_momentum(omega);

    assert_eq!(
        momentum.in_unit::<JouleSecond>().to_bits(),
        6.0_f64.to_bits()
    );
}

#[test]
fn torque_matches_closed_form() {
    let inertia = MomentOfInertia::from_unit::<KilogramSquareMeter>(2.0_f64);
    let alpha = AngularAcceleration::from_unit::<RadianPerSecondSquared>(4.0_f64);

    let torque: Torque = inertia.torque(alpha);

    assert_eq!(torque.in_unit::<NewtonMeter>().to_bits(), 8.0_f64.to_bits());
}

#[test]
fn rotational_kinetic_energy_matches_closed_form() {
    let inertia = MomentOfInertia::from_unit::<KilogramSquareMeter>(2.0_f64);
    let omega = AngularVelocity::from_unit::<RadianPerSecond>(3.0_f64);

    let energy: Energy = inertia.rotational_kinetic_energy(omega);

    assert_eq!(energy.in_unit::<Joule>().to_bits(), 9.0_f64.to_bits());
}

#[test]
fn angular_velocity_inverts_angular_momentum() {
    let inertia = MomentOfInertia::from_unit::<KilogramSquareMeter>(2.0_f64);
    let momentum = AngularMomentum::from_unit::<JouleSecond>(6.0_f64);

    let omega: AngularVelocity = momentum.angular_velocity(inertia);

    assert_eq!(
        omega.in_unit::<RadianPerSecond>().to_bits(),
        3.0_f64.to_bits()
    );
}
