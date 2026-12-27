# Aequitas

Use `TurnoverRate` for catalytic events per active site, with
`TurnoversPerSecond` or `TurnoversPerMinute`. The canonical scalar is
events per site per second. Its semantic marker prevents passing a
sampling frequency or decay constant as catalytic turnover.

Aequitas is the Atlas physical-quantity, measurement-scale, unit and dimensional-law foundation. It supports SI and non-SI measurement systems, encodes dimensions and scale semantics in types, stores quantities in a documented canonical representation, and monomorphizes arithmetic over Eunomia scalars. SI is a supported system, not the boundary of the library.

The name refers to Aequitas, the Roman personification of equity and fair
measure.

Named units and compound expressions construct the same quantity type:

```rust
use aequitas::{
    systems::si::{quantities::Intensity, units::{Watt, Meter, WattPerSquareMeter}},
    unit::{Product, Quotient},
};

let intensity = Intensity::from_unit::<Quotient<Watt, Product<Meter, Meter>>>(12.0_f64);
assert_eq!(intensity, Intensity::from_unit::<WattPerSquareMeter>(12.0));
```

`Product`, `Quotient` and `Power<Unit, typenum::P2>` compose dimensions and
conversion factors, including expressions without catalog names. Compound
formatting preserves the expression; it does not select a named-unit spelling.
See [linear units](docs/book/linear_units.md) and [the composition decision](docs/adr/0018-unit-composition.md).

## Units known only at run time

The coordinates of a mesh count the unit that its file names. `Local<D>` marks a
dimension counted in such a unit, and `LocalUnit` is the unit as a value:

```rust
use aequitas::{
    Quantity,
    dimension::Local,
    systems::si::{dimensions::Length, quantities::Volume, units::Millimeter},
    unit::LocalUnit,
};

let unit = LocalUnit::<Length>::of::<Millimeter>(); // chosen while reading the file
let edge = Quantity::<f64, Local<Length>>::from_base(2.0);
let volume: Volume = unit.to_si(edge * edge * edge);
assert_eq!(volume.into_base(), 8.0e-9);
```

A local quantity has the arithmetic of its dimension and does not mix with SI
quantities. See [the decision](docs/adr/0025-local-units.md).

## CT attenuation coordinates

`systems::ct` provides transparent, checked non-SI imaging coordinates:
`StandardHu<T>`, `HuDifference<T>`, and `ShiftedCtNumber<T>`. Absolute
coordinates cannot be added; checked differences and translations distinguish
points from intervals, and interval ratios return Aequitas `Dimensionless<T>`.
The shifted convention is explicitly standard HU + 1000, not a DICOM rescale
operation or a material calibration.

Scanner ranges, DICOM padding/rescale semantics, and HU-to-material
calibrations remain consumer policy. The Rust API supports Eunomia real
scalars, with optional checked scalar serde round-trips. It does not register
HU as an SI linear unit or as a generic dimensionless ratio.

Python exposes the same coordinate classes through the compiled binding:

```python
import pyaequitas as aq
water = aq.StandardHu(0.0)
air = aq.StandardHu(-1000.0)
assert water.difference(air).hu == 1000.0
assert air.to_shifted().number == 0.0
```

## Runtime fractional dimensions

Use the companion `aequitas-runtime` crate when the exponent is selected
at runtime. One `RuntimeDimension` carries seven exact rational SI powers
for a scalar or an entire homogeneous buffer. `RuntimeQuantity::from`
reflects the axes of a static quantity in coherent SI units. For example,
the time half derivative of pressure carries exponents (−1, 1, −5/2, 0,
0, 0, 0). [Design and verification](docs/adr/0023-runtime-fractional-dimensions.md)

## SI Brochure coverage

Aequitas covers the seven SI base units, 22 specially named SI derived
units, the coherent examples in Tables 5–6, and all 23 entries in Table 8
of the BIPM SI Brochure (9th edition, version 4.01). Rust
`Prefixed<P, U>` composes with `Product`, `Quotient` and `Power`.
The generated Python registry accepts the named units and their valid
prefixed symbols. See the [conversion laws and examples](docs/book/scaled_units.md)
and the [BIPM SI Brochure](https://doi.org/10.59161/AUEZ1291).

## Boundary

Aequitas owns:

- type-level dimensional algebra and semantic measurement scales;
- transparent physical quantities;
- SI and non-SI conversions, affine measurement coordinates, and logarithmic ratio levels;
- compound unit expressions and unit-aware quantity display;
- dimensional arithmetic over Eunomia scalar types.

Aequitas does not own scalar representations, arrays, solvers, material laws,
domain validation, application presentation, persistence, or accelerator execution. Those
remain with Eunomia, Leto, domain packages, Consus, and Hephaestus.

The SI surface includes thermophysical dimensions needed by material
providers. Thermal diffusivity is derived without a raw-scalar escape:

```rust
use aequitas::systems::si::quantities::{
    MassDensity, SpecificHeatCapacity, ThermalConductivity, ThermalDiffusivity,
};

let density = MassDensity::from_base(1_000.0_f64);
let heat_capacity = SpecificHeatCapacity::from_base(4_000.0_f64);
let conductivity = ThermalConductivity::from_base(0.6_f64);
let diffusivity: ThermalDiffusivity = conductivity / (density * heat_capacity);

assert_eq!(diffusivity.into_base(), 1.5e-7);
```

Mechanical specific energy names the absorbed-dose dimension through
`SpecificEnergy` and `JoulePerKilogram`. Turbulent kinetic energy and
kinematic pressure are separate markers on those exponents.

Fluid and acoustic transport laws retain their dimensions through the same
arithmetic. `DynamicViscosity::kinematic_viscosity` yields kinematic viscosity,
and planar flow per unit width uses the named area-per-time contract,
volumetric flow divided by area yields velocity, and absorption times
intensity yields volumetric power density; pressure times area yields force.
Pressure-per-current transducer
gain, quadratic hydraulic resistance, and hydraulic conductance are named
dimensions as well, so nonlinear flow and device-response coefficients cannot
be substituted across contracts:

```rust
use aequitas::systems::si::{
    quantities::{
        Area, DynamicViscosity, Intensity, KinematicViscosity, MassDensity,
        ReciprocalLength, Velocity, VolumetricFlowRate, VolumetricPowerDensity,
    },
    units::{
        CubicMeterPerSecond, KilogramPerCubicMeter, PascalSecond, SquareMeter,
        WattPerSquareMeter,
    },
};

let dynamic = DynamicViscosity::from_unit::<PascalSecond>(0.004_f64);
let density = MassDensity::from_unit::<KilogramPerCubicMeter>(1_000.0_f64);
let kinematic = dynamic.kinematic_viscosity(density);
let flow = VolumetricFlowRate::from_unit::<CubicMeterPerSecond>(0.002_f64);
let area = Area::from_unit::<SquareMeter>(0.01_f64);
let velocity: Velocity = flow / area;
let intensity = Intensity::from_unit::<WattPerSquareMeter>(12.0_f64);
let absorption = ReciprocalLength::from_base(2.0_f64);
let power_density: VolumetricPowerDensity = absorption * intensity;

assert_eq!(kinematic.into_base(), 4.0e-6);
assert_eq!(velocity.into_base(), 0.2);
assert_eq!(power_density.into_base(), 24.0);
```

Entity concentration has its own number-density contract, so population
models do not pass a raw scalar where a mass density is expected:

```rust
use aequitas::systems::si::{
    quantities::NumberDensity,
    units::PerCubicMeter,
};

let concentration = NumberDensity::from_unit::<PerCubicMeter>(1.0e12_f64);
assert_eq!(concentration.into_base(), 1.0e12);
```

Volumetric power density divided by mass density yields specific absorption
rate, which is the same coherent dimension as absorbed dose rate. `W/kg` and
`Gy/s` therefore name one axis, so radiofrequency and radiation dosimetry share
a deposition vocabulary without a conversion:

```rust
use aequitas::systems::si::{
    quantities::{AbsorbedDose, MassDensity, SpecificAbsorptionRate, Time, VolumetricPowerDensity},
    units::{GrayPerSecond, KilogramPerCubicMeter, Second, WattPerCubicMeter, WattPerKilogram},
};

let deposition = VolumetricPowerDensity::from_unit::<WattPerCubicMeter>(2_000.0_f64);
let density = MassDensity::from_unit::<KilogramPerCubicMeter>(1_000.0_f64);
let rate: SpecificAbsorptionRate = deposition / density;
let dose: AbsorbedDose = rate * Time::from_unit::<Second>(60.0_f64);

assert_eq!(rate.in_unit::<WattPerKilogram>(), 2.0);
assert_eq!(rate.in_unit::<GrayPerSecond>(), 2.0);
assert_eq!(dose.into_base(), 120.0);
```

Temperature-response coefficients retain their inverse-temperature dimensions:

```rust
use aequitas::systems::si::{
    quantities::{Dimensionless, ReciprocalTemperature, TemperatureDifference},
    units::{Kelvin, PerKelvin},
};

let slope = ReciprocalTemperature::from_unit::<PerKelvin>(0.01_f64);
let delta = TemperatureDifference::from_unit::<Kelvin>(5.0_f64);
let response: Dimensionless = slope * delta;

assert_eq!(response.into_base(), 0.05);
```

Interfacial tension is distinct from energy per area even though the SI base
exponents coincide. This prevents a surface-tension input from being confused
with an areal energy while retaining dimensional pressure recovery:

```rust
use aequitas::systems::si::{
    quantities::{Length, Pressure, SurfaceTension},
    units::{Meter, NewtonPerMeter, Pascal},
};

let tension = SurfaceTension::from_unit::<NewtonPerMeter>(0.072_f64);
let radius = Length::from_unit::<Meter>(2.0e-3_f64);
let pressure: Pressure = tension / radius;

assert_eq!(pressure.in_unit::<Pascal>(), 36.0);
```

Angles are represented as a distinct dimensionless semantic quantity, stored in
radians and readable in either radians or degrees:

```rust
use aequitas::systems::si::{quantities::Angle, units::{Degree, Radian}};

let quarter_turn = Angle::from_unit::<Radian>(core::f64::consts::FRAC_PI_2);
assert_eq!(quarter_turn.in_unit::<Radian>(), core::f64::consts::FRAC_PI_2);

// The same angle, constructed and read in degrees.
let right_angle = Angle::from_unit::<Degree>(90.0);
assert!((right_angle.in_unit::<Radian>() - core::f64::consts::FRAC_PI_2).abs() <= f64::EPSILON);
```

Electrical contracts compose current, time, and potential without raw unit
conventions:

```rust
use aequitas::systems::si::{
    quantities::{Capacitance, ElectricCharge, ElectricCurrent, ElectricPotential, Time},
    units::{Ampere, Coulomb, Farad, Second, Volt},
};

let current = ElectricCurrent::from_unit::<Ampere>(2.0_f64);
let charge: ElectricCharge = current * Time::from_unit::<Second>(3.0_f64);
let potential = ElectricPotential::from_unit::<Volt>(5.0_f64);
let capacitance: Capacitance = charge / potential;

assert_eq!(charge.in_unit::<Coulomb>(), 6.0);
assert_eq!(capacitance.in_unit::<Farad>(), 1.2);
```

Absolute temperature and temperature difference use distinct semantic markers.
Subtracting two absolute temperatures produces a difference; adding a
difference to an absolute temperature produces an absolute temperature:

```rust
use aequitas::systems::si::{
    quantities::{TemperatureDifference, ThermodynamicTemperature},
    units::Kelvin,
};

let lower = ThermodynamicTemperature::from_unit::<Kelvin>(290.0_f64);
let upper = ThermodynamicTemperature::from_unit::<Kelvin>(300.0_f64);
let delta: TemperatureDifference = upper - lower;
let restored = lower + delta;

assert_eq!(delta.in_unit::<Kelvin>(), 10.0);
assert_eq!(restored.in_unit::<Kelvin>(), 300.0);
```

Degrees Celsius and Fahrenheit are affine for a temperature and linear for a
difference. The same marker serves both, and the dimension picks the
conversion, so the ice-point offset reaches a temperature and never a
difference:

```rust
use aequitas::systems::si::{
    quantities::{TemperatureDifference, ThermodynamicTemperature},
    units::{DegreeCelsius, Kelvin},
};

let freezing = ThermodynamicTemperature::from_affine_unit::<DegreeCelsius>(0.0_f64);
let warmer = TemperatureDifference::from_unit::<DegreeCelsius>(10.0_f64);

assert_eq!(freezing.in_unit::<Kelvin>(), 273.15);
assert_eq!(warmer.in_unit::<Kelvin>(), 10.0);
```

Energy density is available as a first-class quantity for acoustic, thermal,
and cavitation metrics:

```rust
use aequitas::systems::si::{
    quantities::{Energy, EnergyPerVolume, Volume},
    units::{CubicMeter, Joule, JoulePerCubicMeter},
};

let energy = Energy::from_unit::<Joule>(12.0_f64);
let volume = Volume::from_unit::<CubicMeter>(3.0_f64);
let density: EnergyPerVolume = energy / volume;

assert_eq!(density.in_unit::<JoulePerCubicMeter>(), 4.0);
```

Biological-response models can state dose and kinetic parameters without raw
unit conventions:

```rust
use aequitas::systems::si::{
    quantities::{AbsorbedDose, MolarEnergy, MolarHeatCapacity, ReciprocalTime},
    units::{Gray, JoulePerMole, JoulePerMoleKelvin, PerSecond},
};

let dose = AbsorbedDose::from_unit::<Gray>(2.0_f64);
let activation = MolarEnergy::from_unit::<JoulePerMole>(284_000.0_f64);
let gas_constant =
    MolarHeatCapacity::from_unit::<JoulePerMoleKelvin>(8.314_462_618_153_24_f64);
let frequency_factor = ReciprocalTime::from_unit::<PerSecond>(1.0e44_f64);

assert_eq!(dose.into_base(), 2.0);
assert_eq!(activation.into_base(), 284_000.0);
assert_eq!(gas_constant.into_base(), 8.314_462_618_153_24);
assert_eq!(frequency_factor.into_base(), 1.0e44);
```

Photon-interaction contracts compose attenuation, material density, and path
length without raw unit conventions:

```rust
use aequitas::systems::si::{
    quantities::{AreaPerMass, Dimensionless, Length, MassDensity, ReciprocalLength},
    units::{GramPerCubicCentimeter, Meter, SquareCentimeterPerGram},
};

let mass_attenuation =
    AreaPerMass::from_unit::<SquareCentimeterPerGram>(0.06_f64);
let density = MassDensity::from_unit::<GramPerCubicCentimeter>(1.0_f64);
let attenuation: ReciprocalLength = mass_attenuation * density;
let path = Length::from_unit::<Meter>(0.1_f64);
let optical_depth: Dimensionless = attenuation * path;

assert_eq!(attenuation.into_base(), 6.0);
// Three multiplicative conversions contribute at most gamma_3; 4ε is a
// conservative first-order bound because 3ε / (1 - 3ε) < 4ε.
assert!((optical_depth.into_base() - 0.6).abs() <= 4.0 * f64::EPSILON * 0.6);
```

## Example

```rust
use aequitas::quantity::Quantity;
use aequitas::systems::si::{
    dimensions,
    quantities::{Length, Time, Velocity},
    units::{Meter, MeterPerSecond, Second},
};

let distance = Length::from_unit::<Meter>(1500.0_f64);
let duration = Time::from_unit::<Second>(1.0_f64);
let velocity: Velocity = distance / duration;

assert_eq!(velocity.in_unit::<MeterPerSecond>(), 1500.0);

// The generic representation remains available when a named alias is absent.
let _: Quantity<f64, dimensions::Velocity> = velocity;
```

Adding a length to a time is rejected at compile time:

```compile_fail
use aequitas::systems::si::{
    quantities::{Length, Time},
    units::{Meter, Second},
};

let length = Length::from_unit::<Meter>(1.0_f64);
let time = Time::from_unit::<Second>(1.0_f64);
let _invalid = length + time;
```

## Architecture

```text
src/
├── dimension/
│   ├── algebra.rs       # type-level dimension composition
│   └── model.rs         # seven-axis SI exponent vector and semantics
├── quantity/
│   ├── arithmetic/      # additive, multiplicative, scalar, unary operations
│   ├── construction.rs  # base/unit boundary
│   └── model.rs         # transparent Quantity<T, D>
├── systems/
│   └── si/
│       ├── dimensions.rs
│       ├── quantities.rs
│       └── units/       # base, scaled, and derived ZST unit markers
└── unit/
    └── linear.rs        # sealed linear-unit contract and conversion SSOT
```

`lib.rs` and every `mod.rs` are manifests. Operation families live in leaf
modules. Unit markers and dimensions are zero-sized; `Quantity<T, D>` is
`#[repr(transparent)]` over `T`.

## Python bindings

[`crates/aequitas-python`](crates/aequitas-python) publishes this surface as
the `aequitas-python` wheel, importable as `pyaequitas`. The law crate stays
`no_std` and never depends on `pyo3`; the binding is the only place the two
meet.

Dimensions here are type parameters and are erased at codegen, so the binding
exports a runtime image instead: a base-unit magnitude carried with the seven
SI exponents and a semantic discriminant. Both are derived from the type
parameters, and every unit symbol and scale is read from the `LinearUnit`
associated constants, so a Python conversion cannot disagree with a Rust one.
Dimensional errors `rustc` rejects at compile time raise there instead.

The inventory and the type stubs are generated by
[`scripts/generate-surface.py`](scripts/generate-surface.py); CI runs its
`check` mode, so a quantity added here that never reached the binding fails the
gate. The decision and its alternatives are in
[ADR 0016](docs/adr/0016-python-quantity-binding.md).

## `uom` gap analysis

The capability comparison against [`uom` 0.38.0](https://docs.rs/uom/0.38.0/uom/),
including the intentional boundary and deferred items, is maintained in
[`gap_audit.md`](gap_audit.md#uom-gap-analysis). `uom` remains a development-only
differential oracle.

## Verification

The committed gates are:

```sh
cargo fmt --all -- --check
cargo check --locked --no-default-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo nextest run --locked --workspace --all-features
cargo test --locked --workspace --doc --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --all-features
cargo deny check
```

### Pre-push hook

Install the hooks once per clone:

```sh
git config core.hooksPath .githooks
```

### Keeping workspace versions aligned

Core, runtime and Python have independent package versions. Their manifests inherit
the shared Aequitas, Eunomia and typenum requirements from `[workspace.dependencies]`
where used. Core and runtime also inherit their shared test dependencies.
When moving core to an incompatible release line, update its package
version and its workspace dependency requirement together. Features such as the
Python binding’s `std` stay on the consuming member. The Python distribution
gets its version from the binding’s Cargo manifest.

[CI](.github/workflows/ci.yml) calls [Conformance repair](.github/workflows/conformance-repair.yml)
on pull requests and pushes to main. The repair workflow also runs Mondays at
07:43 UTC. Both workflows support manual dispatch on a selected branch.
The job checks the committed lock and five generated Rust inventory and Python
stub files. When it can correct drift, it uploads a patch named for the source
commit and marks the run failed until the correction lands. Download the
artifact, extract it, and run `git apply --check conformance.patch && git apply conformance.patch`
on that revision. The job retains compatible locked versions and proposes a full
rebuild when the lock is unreadable TOML. A manifest conflict leaves a diagnostic
for the maintainer. Clean runs produce no patch.

To verify an automatic PR update, select the CI run by its event and the pushed
commit. GitHub can take several minutes to register the run. Repeat the lookup
if the list is empty. The PR checks page can show the run link sooner. Watch
the returned run ID:

```sh
gh run list --workflow ci.yml --event pull_request --commit "$(git rev-parse HEAD)"
gh run watch RUN_ID --exit-status
```

For PRs that change Rust sources or manifests, inspect the `SemVer (informational)`
job for the packages compared and the verdict. A manually dispatched run skips
that PR-only comparison.

For local diagnosis or a full refresh, use Python 3.11 or newer:

```sh
python3 scripts/lockfile.py --update-workspace  # refresh Cargo.lock after a version edit
python3 scripts/lockfile.py --check             # read-only check using the locked graph
python3 scripts/lockfile.py --semver-packages   # emit the verified crates.io member list
```

Cargo runs outside the Atlas overlay. The check verifies the resolved Eunomia
registry checksums (and `eunomia-derive` when present), rejects separately
declared shared requirements and checks
that direct sibling dependencies resolve to the workspace package ID. CI and the
release workflow use the generated package list. A crates.io member needs a registry
version requirement for each sibling it ships as a normal or build dependency.

Both repair modes resolve and check a temporary lock before replacing `Cargo.lock`.
`--update-workspace` starts from the current lock. Use `--regenerate` to resolve
from scratch. Repairs require Cargo 1.97+ for isolated lockfile resolution. With
rustup, the script selects the repository toolchain unless `RUSTUP_TOOLCHAIN` is
explicitly set. A failed check reports the affected dependency on stderr.
If two repairs overlap, retry after the other writer finishes. If a terminated
process leaves `.aequitas-lock-update`, confirm the updater has stopped before
removing that marker and retrying.

The `--check-staged` hook reads the Git index. After correcting a staged provider
error, run `--check`, stage the verified lock with `git add -- Cargo.lock`, and
rerun `--check-staged`.
After a release, verify the normalized archive and run the registry consumer
separately. [Release backlog](backlog.md#aequitas-stable-qualification)

The release-mode codegen fixture compares typed velocity arithmetic with raw
scalar division. Layout tests prove the dimension and unit markers are
zero-sized and `Quantity<T, D>` has the size and alignment of `T`.

## License

Licensed under either the MIT License or Apache License 2.0.
