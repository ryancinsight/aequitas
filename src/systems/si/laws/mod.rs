//! Quantity identities that require more information than a common dimension.
//!
//! One leaf per physical domain; each leaf holds inherent methods on the
//! quantity types it extends, so no re-export is needed. The pre-existing
//! rotation bridge and dose-equivalent constructor live in `rotation` and
//! `radiation` respectively.

pub mod acoustics;
pub mod chemistry;
mod dose;
pub mod elasticity;
pub mod electromagnetism;
pub mod equilibrium;
mod extinction;
pub mod first_order;
pub mod fluid;
pub mod gravitation;
pub mod groups;
pub mod index;
pub mod mechanics;
pub mod nuclear;
pub mod optics;
mod pressure_kind;
pub mod quantum;
pub mod radiation;
pub mod radiation_thermal;
pub mod rates;
mod rejection;
pub mod relativity;
pub mod rotation;
pub mod statistical;
pub mod thermal;
mod turbulence;
mod viscosity;
pub mod wavenumber;
pub mod waves;
