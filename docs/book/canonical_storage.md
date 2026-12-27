# 2. Canonical SI Storage

Aequitas stores a quantity in the coherent SI base unit for its dimension.
A `Length` contains metres, a `Pressure` contains pascals, and a
`MassDensity` contains kilograms per cubic metre. The representation never
carries a runtime unit tag or a hidden scale factor.

```rust
extern crate aequitas;

use aequitas::systems::si::{quantities::Length, units::{Meter, Kilometer}};

let distance = Length::from_unit::<Kilometer>(1.25_f64);
assert_eq!(distance.into_base(), 1_250.0);
assert_eq!(Length::from_unit::<Meter>(1_250.0).in_unit::<Kilometer>(), 1.25);
```

`from_unit` performs the conversion once at the input boundary. `in_unit`
converts a stored base value for presentation or serialization. Arithmetic
therefore has one unambiguous representation: a solver can multiply and divide
base values without carrying unit-specific branches through its hot path.

The conversion uses Eunomia's `UnitScalar::scale_by_factor` for input and
`UnitScalar::divide_by_factor` for output. Native division avoids overflowing
an intermediate reciprocal for subnormal conversion coefficients. The seam
works for the provider's supported real and complex scalar types and
is monomorphized with the quantity. For compile-time unit constants, ordinary
optimization can fold the scale multiplication; there is no dynamic dispatch
or allocation.

The quantity fields are private. `from_unit` establishes that the stored value
is in base units, and `from_base` is the caller's statement that it is already. Extract the scalar explicitly with
`as_base` or `into_base` when crossing into a numerical kernel or storage layer.

## Units known only at run time

A mesh or a drawing states its unit in the file. Its coordinates are lengths
before anyone has said how long a step is. `Local<D>` marks such a dimension:
the stored number counts the unit that its owner states, and `LocalUnit` is that
unit as a value.

```rust
extern crate aequitas;

use aequitas::{
    Quantity,
    dimension::Local,
    systems::si::{dimensions::Length, quantities::{self, Area}, units::{Inch, Millimeter}},
    unit::LocalUnit,
};

let file_says_inches = false;
let unit: LocalUnit<Length> =
    if file_says_inches { LocalUnit::of::<Inch>() } else { LocalUnit::of::<Millimeter>() };

let edge = Quantity::<f64, Local<Length>>::from_base(2.0);
let area: Area = unit.to_si(edge * edge);
assert_eq!(area.into_base(), 4.0e-6);

let limit = quantities::Length::from_unit::<Inch>(1.0);
assert!(edge < unit.count(limit));
```

A local quantity has the arithmetic of its dimension. It does not mix with a
quantity in SI units, and no unit symbol can be printed for it. The type does
not say which owner the number came from. Nor does it say that a local speed and
a local length were counted in units that fit together.
[ADR 0025](../adr/0025-local-units.md) records the rules.
