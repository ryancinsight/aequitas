//! Atlas physical-quantity and dimensional-law foundation.
//!
//! Aequitas stores quantities in canonical SI base units and expresses
//! dimensions through zero-sized type parameters. A quantity whose unit only the
//! running program knows says so in its type, as [`dimension::Local`]. Unit
//! conversion is monomorphized over Eunomia's [`eunomia::UnitScalar`] seam; real
//! arithmetic retains [`eunomia::FloatElement`] semantics and complex phasors
//! use Eunomia's native `Complex` representation. Neither path uses dynamic
//! dispatch, allocation, or runtime dimension metadata.

#![doc = include_str!("../README.md")]
#![no_std]
#![cfg_attr(test, recursion_limit = "512")]
#![deny(unsafe_code)]
#![deny(missing_docs)]

pub mod dimension;
pub mod quantity;
pub mod systems;
pub mod unit;

pub use quantity::Quantity;
