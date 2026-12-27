# Changelog

## Unreleased

### Added
- [minor] `dimension::Local<D>` marks a quantity that is counted in a unit
  stated at run time, such as a mesh coordinate. `Quantity<T, Local<Length>>`
  stores the count unchanged, has the arithmetic of a length, and does not mix
  with SI quantities. `Quantity` therefore stores the base unit of its
  dimension, which is still the SI unit for every `Dimension` (ADR 0025).
- [minor] `unit::LocalUnit<B>` is that unit as a value, made from an aequitas
  unit type. `to_si` and `count` convert with one rounding. A unit of length
  also converts positions, grid spacings, areas and volumes, each with the
  nearest binary64 to the exact power of the unit (`unit::PowerOf`).

### Fixed
- [patch] Decimal prefixes on the electronvolt, dalton and unified atomic mass
  unit now round the declared decimal scale only once; the named base scales
  are unchanged. Generic zeptoelectronvolts were two binary64 steps low.
  Arcsecond prefix rounding and general non-decade product/quotient rounding
  remain separate work (#300).
- [patch] `Power<U, P>` rounds once for every unit whose scale is a decimal of
  at most twelve digits, not only for powers of ten up to 10^±22. The cubic foot,
  mile, astronomical unit, nanometre and quettametre and the squared and cubed
  pound were one or two binary64 steps off, and so were most reciprocal powers of
  customary units. `Product` still multiplies rounded scales, so `Power<Foot, P3>`
  and `Product<Product<Foot, Foot>, Foot>`, which had the same scale, now differ
  by one step (#303).

## 0.14.1 (Python 0.7.2)

### Added
- [patch] `Foot`, `Yard`, `Mile`, `Pound` and `Ounce`, exact by the 1959
  international yard and pound agreement. `FootPerSecond` and `MilePerHour` now
  take their scales from `Foot` and `Mile`; their values are unchanged (#296).
- [patch] `Torr`, exactly 1/760 of a standard atmosphere. It differs from the
  conventional `MillimeterOfMercury` in the seventh digit (#294).

### Fixed
- [patch] `PoundPerSquareInch::SCALE` is the binary64 value nearest to
  8896443230521/1290320000 Pa (6894.757293168362); it was 1 ulp lower. The
  other named units with a composed scale were checked against their exact
  definitions and are correctly rounded. A decimal prefix on a unit whose own
  scale is not a power of ten, such as `Prefixed<Mega, ElectronVolt>`, can still
  be 1 ulp off (#295).
- [patch] `arrhenius_rate`, `vant_hoff_extrapolate`, `daughter_number`,
  `Activity::decayed` and `beer_lambert` evaluate their scaled exponential with
  `eunomia::scaled_exp`, so a representable result is no longer lost when the
  exponential alone overflows or underflows. An Arrhenius rate of 1.3e-35 s⁻¹ in
  binary32 was 0, and a van 't Hoff constant of 2.5e13 in binary64 was infinite
  (#289, #290, #291). `vant_hoff_extrapolate`, `q10_factor` and
  `daughter_number` also regroup their factors, so ordinary results can differ
  from before in the last digits; the others keep their bits in binary32 and
  binary64.
- [patch] `daughter_number` and `remaining_fraction` accept a stable species
  (`λ = 0`) at infinite time: all parents become a stable daughter and a stable
  species survives, where both returned NaN (#291). `beer_lambert` likewise
  transmits everything over an infinite path without attenuation.
- [patch] `vant_hoff_extrapolate` and `q10_factor` no longer multiply two
  temperatures, which overflowed binary16 at 300 K and returned the factor 1.
- [patch] `NormalizedFrequency::try_from_ratio` and
  `VolumeFraction::try_from_percent` reject a negative input whose quotient
  rounds to −0 (#292).

### Changed
- [patch] Require `eunomia` 0.13.15 (`scaled_exp` since 0.13.14).

## Python 0.7.1

Additive Python parity release for `aequitas-python` (crates.io and PyPI).

### Added
- [patch] Mirror `systems::si::laws::index` algebra in `aequitas-python` and
  generated `.pyi` stubs (`IndexOffset / IndexOffset`, `GridSpacing /
  GridSpacing`, `Dimensionless` scaling, and `GridSpacing * GridSpacing ->
  Area`).
- [patch] Add `+`, `-`, unary `-`, and ordering (`<`, `<=`, `>`, `>=`) on
  `AmplitudeLevel` and `PowerLevel`.
- [patch] Export `AttenuationCoefficient` (with `from_reciprocal_length`),
  `AttenuationSlope`, and `pyaequitas.constants` (all 24 SI/CODATA 2022
  constants as typed quantities).

## 0.14.0 (Runtime 0.6.0, Python 0.7.0)

Breaking (pre-1.0 minor): tightens compile-time and runtime dimensional
soundness bounds for non-normalizing coordinates, affine-point negation, and
`powi` exponent range, closes #277 and #278, and lands the `Copy` impls
deferred from `0.13.2`.

### Breaking
- [minor] Require `NormalizingSemantics` on `PowDimension` (both typenum and
  native exponent impls), `SqrtDimension`, and `CbrtDimension`, rejecting
  `powi`, `reciprocal`, `sqrt`, and `cbrt` on `IndexPosition`, `IndexOffset`,
  and `GridSpacing` (#278).
- [minor] Remove `NormalizingSemantics` from `PositionSemantics`, rejecting
  `Position` in blanket multiplication, division, powers, roots, and
  reciprocals.
- [minor] Constrain `Neg` for `Quantity` to `AdditiveSemantics`, rejecting
  unary negation on affine points (`Position`, `IndexPosition`,
  `ThermodynamicTemperature`, `AbsolutePressure`).
- [minor] Constrain `Quantity::powi<P>` to signed 32-bit exponents
  (`N2147483648..=P2147483647`), matching `unit::Power` and preventing silent
  truncation (#277).
- [minor] Mirror non-normalizing (`Position`, `IndexPosition`, `IndexOffset`,
  `GridSpacing`) and affine-point negation restrictions in `aequitas-python`
  (`0.7.0`) and its regenerated `.pyi` stubs; bump `aequitas-runtime` to
  `0.6.0` on the `aequitas 0.14.0` provider line.

### Added
- [minor] Implement `Copy` on `UnitDisplay`, `AffineDisplay`, and native
  exponent types (`Zero`, `Bit0`, `Bit1`, `Positive`, `Negative`) (deferred
  from `0.13.2` for `cargo-semver-checks`'s `copy_impl_added` lint).

## 0.13.2 (Python 0.6.2)

Additive ergonomics, missing unit registrations, domain completeness, and CI
hardening.

### Added
- [patch] Affine `SubAssign<Interval>` for `ThermodynamicTemperature`,
  `Position`, `AbsolutePressure`, and `IndexPosition`.
- [patch] `Position::{from_origin, offset_from_origin}`,
  `IndexOffset::from_value`, and index-space algebra (`IndexOffset /
  IndexOffset`, `GridSpacing / GridSpacing`, `Dimensionless` scaling, and
  `GridSpacing * GridSpacing -> Area`).
- [patch] `Hash` on `Quantity<T, D>`, `CoordinateKind`, and
  `CoordinateDescriptor`; structural marker trait impls on `Dimension` and
  native exponent types (`Zero`, `Bit0`, `Bit1`, `Positive`, `Negative`).
- [patch] `Clone`, `LowerExp`, and `UpperExp` on `UnitDisplay` and
  `AffineDisplay`, plus `Quantity::{display, display_affine}`. (`Copy` impls
  are deferred to `0.14.0` to satisfy `cargo-semver-checks`'s
  `copy_impl_added` lint.)
- [patch] `Quantity::{clamp, is_finite, is_nan}` and `Sum` for additive
  `Quantity<T, D>`.
- [patch] Missing `LinearUnit` registrations: `PerCubicMeter` on
  `ReciprocalVolume`; `Kilohertz`/`Megahertz` on `SampleRate`;
  `JoulePerMilliliter` on `EnergyDensity`; `KilonewtonPerMeter` on
  `SpringStiffness`; `PoundPerSquareInch` on `ElasticModulus`; and `One` on
  `NormalizedFrequency` plus all 16 tagged dimensionless groups (regenerating
  `aequitas-python` inventories and stubs → `0.6.2`).
- [patch] `LogRatio::{as_natural_log, into_natural_log}`,
  `LogRatioPerLength::from_reciprocal_length`, and `Neg`/`Add`/`Sub`/
  `PartialOrd`/`serde` on `LogRatio`, `LogRatioPerLength`, and
  `LogRatioPerLengthPerFrequency`.
- [patch] `Display` and `HuDifference::{zero, abs}` in `systems::ct`.

### Changed
- [patch] CI checks `aequitas --no-default-features --features serde` and
  `aequitas-runtime --no-default-features`; `conformance-repair.yml` installs
  the pinned Rust toolchain.

## Runtime 0.5.1 & Python 0.6.1

Patch releases for `aequitas-runtime` and `aequitas-python` fixing confirmed
runtime, Python binding, protocol-consumer, CT, and level bugs.

### Fixed
- [patch] `aequitas-runtime`: reflect Aequitas's native `DimensionExponent`
  types (`Zero`, `Positive<N>`, `Negative<N>`) in `StaticDimension`; guard
  `Exponent::from_scalar` against `i32::MIN` overflow and non-IEEE loops; add
  `Exponent::{zero,one,is_zero,is_integer}`,
  `RuntimeDimension::{dimensionless,is_dimensionless,recip,Display}`, and
  `Eq`/`Hash` on `RuntimeQuantity`; refresh `crates/aequitas-runtime/README.md`.
- [patch] `aequitas-python`: reject `root <= 0` in `DimensionTag::root` (avoids
  `i8::MIN % -1` panic); widen internal power check to `i32` so
  `Dimensionless ** 200` succeeds without changing `DimensionTag::powi(i8)`;
  raise `ZeroDivisionError` on `0.0 ** -k`; validate dimensions before zero
  check in `__rtruediv__`; restore IEEE `NaN` semantics for `==`/`!=` and
  return `NotImplemented` for foreign types in `__richcmp__`; add `__radd__`
  and `__rsub__`.
- [patch] `aequitas-python`: cap exponent iteration in `consumer::read` and
  only treat `AttributeError` as missing protocol attributes.
- [patch] `aequitas-python`: add `__repr__`, `__str__`, `__hash__`, and
  `__richcmp__` to `StandardHu`, `HuDifference`, `ShiftedCtNumber`,
  `AmplitudeLevel`, and `PowerLevel`; add `+`, `-`, unary `-`, and scalar `*`
  on `HuDifference`; accept protocol objects in `from_ratio` while rejecting
  affine coordinates (`Position`, `IndexPosition`); fix `"us"` → `"µs"` in
  `crates/aequitas-python/README.md`.

## 0.13.1

Patch release fixing physics-law numerics, an inverted thermodynamic sign,
complex scalar division rounding/overflow, coordinate wire validation,
formatter-specifier forwarding, and stale documentation.

### Fixed
- [patch] `Dimensionless::gibbs_driving_force` now computes
  `ΔG = +RT · ln Q` (reactant-rich `Q < 1` gives `ΔG < 0`, spontaneous
  forward; product-rich `Q > 1` gives `ΔG > 0`, spontaneous reverse).
- [patch] `Quantity<Complex<T>, D>` scalar division (`/` and `/=`) divides
  components directly instead of multiplying by `rhs.recip()`, eliminating
  double rounding (`49 / 49 == 1.0`) and subnormal overflow to `(inf, NaN)`.
- [patch] `CoordinateDescriptor::decode` rejects `CoordinateKind::Point`
  records (non-zero offset kind) for all strictly linear semantic tags rather
  than only four.
- [patch] `UnitDisplay` and `AffineDisplay` forward `fmt::Formatter`
  specifiers (precision, sign, width, alignment) to the formatted scalar value.
- [patch] Numerical stability in `f32`/`f64` and boundary cases:
  `DecayConstant::daughter_number` returns `0.0` instead of `NaN` for equal
  rates at `t = +∞`; `orbital_period`, `free_fall_time`, and `surface_gravity`
  avoid premature `r^3`/`r^2` overflow in `f32`; `invariant_mass` and
  `lorentz_factor` avoid `E^2` overflow/underflow and cancellation;
  `molar_photon_flux` folds `h · N_A` in `f64`; `hagen_poiseuille_drop`
  interleaves divisions by `d`; `compton_shift` uses `2 sin²(θ/2)` and
  `quantum.rs` reuses `constants::BOHR_RADIUS`; `q10_factor` and
  `vant_hoff_extrapolate` avoid `1/T₁ − 1/T₂` cancellation.
- [patch] Update stale law docs, book chapters (`linear_units.md`,
  `scaled_units.md`), and `README.md` verification/lockfile commands.

## 0.13.0

Breaking (pre-1.0 minor): `aequitas` moves to `0.13.0` covering PRs #273,
#274, #276, and #280 (including the `NormalizingSemantics` bound on blanket
`MultiplyDimension`/`DivideDimension` impls). `aequitas-runtime` moves to
`0.5.0` and `aequitas-python` moves to `0.6.0` to follow the `aequitas 0.13.0`
provider line.

### Added
- [minor] Hooke's law methods `ElasticModulus::stress_from_strain` and
  `Stress::strain_from_modulus`, landing directly on `Stress` without manual
  re-tagging through `Pressure` (#269).
- [minor] `Rankine` implements `LinearUnit<TemperatureDifference>` (and is
  registered for `temperature_difference` in `aequitas-python`) (#220).
- [minor] `AffineDisplay` formats quantities in affine units such as `Celsius`
  and `DegreeFahrenheit` alongside `UnitDisplay` (#220).
- [minor] `HuDifference::checked_add`, `HuDifference::checked_sub`, and `Neg`
  for `HuDifference`, preserving its finiteness invariant (#220).
- [minor] Untagged force-density aliases `ForcePerLength` (`EnergyPerArea`),
  `ForcePerArea` (`Pressure`), and `ForcePerVolume` (`PressureGradient`), with
  `LinearUnit<ForcePerLength>` for `NewtonPerMeter` and new units
  `KilonewtonPerMeter`, `NewtonPerCubicMeter`, and `KilonewtonPerCubicMeter`
  (#268).
- [minor] Bounded tagged `NormalizedFrequency` (cycles per sample, `f / f_s`,
  in `[0, 0.5]`) with `NormalizedFrequencyError`,
  `try_from_sample_fraction`, `try_from_nyquist_fraction`, `try_from_ratio`,
  `as_sample_fraction`, `as_nyquist_fraction`, `to_frequency`, `value`, and
  `Frequency::normalized_by` (#271).
- [minor] Typed linear `LogRatioPerLengthPerFrequency` / `AttenuationSlope`
  with sealed `LogarithmicSlopeUnit`, units `NeperPerMeterHertz`,
  `DecibelPerMeterMegahertz`, and `DecibelPerCentimeterMegahertz`, explicit
  `square_law_amplitude`/`square_law_power` bridges, `at_frequency`, and
  `LogRatioPerLength::per_frequency` (#272).
- [minor] Zero-copy `const` slice views `Quantity::from_base_slice`,
  `from_base_slice_mut`, `as_base_slice`, and `as_base_slice_mut` inside
  `src/quantity/slice.rs`, guarded by per-site `#[expect(unsafe_code)]` and a
  hard-fail Miri CI job (#267).
- [minor] Affine index-space coordinate `IndexPosition`, interval `IndexOffset`,
  and `GridSpacing` (aliased as `PixelSpacing` and `VoxelSpacing`) with
  `IndexPosition::to_position`, `Position::to_index`, `MultiplyDimension` /
  `DivideDimension` laws preserving index tags, wire kinds, and Python affine
  parity (#270).
- [minor] CODATA 2022 derived constants (`CLASSICAL_ELECTRON_RADIUS`,
  `ELECTRON_REST_ENERGY`, `PROTON_MASS`, `ATOMIC_MASS_CONSTANT`,
  `FINE_STRUCTURE_CONSTANT`, `BOHR_RADIUS`), `ReciprocalMass` (`1/kg`, `1/g`),
  `TimePerArea` / `DiffusionWeighting` (`s/m²`, `s/mm²`),
  `SquareMillimeterPerSecond` (`mm²/s`), `WattPerSquareCentimeter` (`W/cm²`),
  `SecondMomentOfArea` (`m⁴`), `BeamFlexuralRigidity` (`N·m²`), and
  `ElasticModulus::beam_flexural_rigidity` (#275).

### Fixed
- [patch] Named and prefixed units expose `SCALE` and `SYMBOL` without a
  dimension annotation. Qualified `LinearUnit<D>` constants still read the
  same values (#279, ryancinsight/gaia#397).

### Breaking
- [major, breaking] Blanket `MultiplyDimension` and `DivideDimension` impls
  in `src/dimension/algebra.rs` now require `NormalizingSemantics` on both
  markers so index-space types (`IndexPosition`, `IndexOffset`, `GridSpacing`)
  can preserve tags across `Length` division and reject affine-point products.
  External custom semantic markers or generic `Dimension<..., S>` bounds no
  longer satisfy `MultiplyDimension`/`DivideDimension` automatically; the next
  release requires `0.13.0` (matching the `0.12.0` `AdditiveSemantics`
  convention) (#270).

### Changed
- [minor] Relax `ElasticModulus::from_pressure` and `ElasticModulus::pressure`
  from `T: UnitScalar` to unconstrained `T`, since both only change the
  semantic marker (#269).

## 0.12.0

Additive semantic quantities, one breaking alias split, and the dimension
pieces horae uses for an instant. This change is not published and is not tagged.

### Changed
- [minor, breaking] `KinematicViscosity` is no longer an alias of
  `ThermalDiffusivity` or `AreaPerTime`. The bare quotient
  `DynamicViscosity / MassDensity` is still area per time.
  `DynamicViscosity::kinematic_viscosity` and
  `KinematicViscosity::from_diffusivity` / `into_diffusivity` are the bridges
  (#231).
- [minor, breaking] Scalar multiplication and division apply to an SI
  `Dimension` whose marker is scalable. Every 0.11 quantity still scales.
  `Position` does not: a coordinate is not a displacement (#212).

### Added
- [minor] `Position`, an affine length coordinate. `Position + Length` is a
  position, `Position − Position` is a length, two positions do not add, and a
  bare scalar does not scale a position. Metre-family units convert by scale
  alone. A `D`-dimensional point is `[Position<T>; D]` (Leto owns the vector).
  See ADR 0024 (#212).
- [minor] Tagged dimensionless groups and a bounded `VolumeFraction`:
  Reynolds (including `pipe` from mean speed and hydraulic diameter), Dean,
  Womersley, Mach, cavitation, pressure coefficient, Courant, Prandtl, Péclet,
  Strouhal, Weber, Deborah, capillary, and wall units `y⁺`, `u⁺`, `kₛ⁺`.
  `VolumeFraction::try_new` and `try_from_percent` reject NaN and values
  outside `[0, 1]` (#232).
- [minor] `LogRatioPerLength` / `AttenuationCoefficient`, with `NeperPerMeter`,
  `DecibelPerMeter` and `DecibelPerCentimeter`. The amplitude and power kinds
  stay distinct. `square_law_amplitude` then `as_reciprocal_length` is the
  neper-per-metre coefficient of `exp(−αx)` (#246).
- [minor] `AbsolutePressure` and `PressureDifference` (`GaugePressure`).
  Absolute minus absolute is a difference; a difference converts to absolute
  only through `to_absolute(reference)`. Untagged `Pressure` is unchanged
  (#230).
- [minor] `ShearRate`, `TurbulentKineticEnergy`, `KinematicPressure`,
  `TurbulentDissipationRate` and `EnergyDensity`, with the products
  `μ·γ̇ → Stress`, `p/ρ → KinematicPressure`, `k/ν → ShearRate` and
  `k²/ε → KinematicViscosity` (#231).
- [minor] Calendar elapsed time (`elapsed_seconds`, `elapsed_time`) and
  `Calibration` (`stored * scale + offset`). A day is 86400 s on every
  calendar. `month` and `year` follow cftime: `360_day` has a 30-day month
  and a 360-day year, `noleap`/`365_day` has a 365-day year and no month,
  and the other calendars reject both units. horae keeps `Instant`.
  `SampleRate` is distinct from `Frequency`. See ADR 0024 (#248).
- [minor] `Byte` on `Information`, with decimal and binary prefixes, and
  `Quantity<u64>::try_from_unit` / `Quantity<usize>::try_from_unit` for scales
  that are positive integers. `1 KiB = 8192 bit`, and `2^53 + 1` bytes
  round-trips in `u64` (#223).
- [minor] Decadic and napierian molar attenuation coefficients, with
  `SquareMeterPerMole` and `LiterPerMoleCentimeter` (`0.1 m²/mol`).
  `napierian()` multiplies by `ln 10`, and the napierian coefficient times a
  molar concentration is a reciprocal length (#247).
- [minor] `BodyMassSpecificDoseRate`, with `µg/(kg·min)` and `mg/(kg·h)`.
  `MassFlowRate::per_body_mass` and `mass_flow` are the laws (#242).
- [minor] `AmplitudeSpectralDensity` for voltage, current, length and
  pressure. `VoltageNoisePsd::sqrt` squares back to the PSD, and
  `rms_over(bandwidth)` multiplies by `√Hz` (#256).

## 0.11.0

Breaking (pre-1.0 minor): Aequitas moves to Eunomia 0.13, whose scalar
traits appear in the public API. `aequitas-runtime` moves to 0.4.0 for the
same reason (`Exponent::from_scalar` is bounded by Eunomia's
`RealField`). The Python package version is unchanged.

### Changed
- [minor] Depend on `eunomia` 0.13. Generic code that names
  `Complex<T>: NumericElement` adds `T: RealElement`; custom
  `AbsoluteTolerance` epsilons rename `ZERO` to `ZERO_TOLERANCE`; `I8`,
  `I16` and `I32` division by zero panics. See the Eunomia 0.13.0 changelog.
- [minor] `UnitScalar` conversions round once against the exact `f64`
  coefficient for every storage type narrower than `f64`. A unit whose
  coefficient is subnormal in `f32`, such as `cm^20` (`1e-40`), stores the
  nearest subnormal (17 significant bits), so `f32` `1.0` converted in and
  back out is `0.9999946`, the correctly rounded quotient, not `1.0`. The
  old exact round trip came from rounding the coefficient into `f32` first,
  which also overflowed, saturated or underflowed prefixes outside the
  storage range. The single-precision small-power test asserts the new
  contract.

## 0.10.1

Additive only, so `^0.10` consumers resolve it unchanged. Four semantic
tags extend the end of the vocabulary (discriminants 35–38); every one is
additive.

### Added
- [patch] `FirstOrderRateConstant` (s⁻¹, tag `first_order_rate_constant`) for
  pharmacokinetic and chemical first-order constants, with
  `from_half_life`, `half_life`, `mean_life` and `remaining_fraction`.
  `k·t` closes to `Dimensionless`. `DecayConstant` stays nuclear; the
  lossless bridges are `FirstOrderRateConstant::from_decay_constant` and
  `decay_constant`. Both types share one scalar kernel for the law.
  `PerSecond`, and the new `PerMinute` and `PerHour`, read both (#259).
- [patch] `MicroamperePerSquareCentimeter` (`1e-2` A/m²) for the existing
  `CurrentDensity`, so `mS/cm² · mV` and `µF/cm² · mV / ms` close to a
  named membrane current (#252).
- [patch] `ApparentPower` (V·A). `VoltAmpere` reads both apparent and
  reactive power, and takes decimal prefixes (`kV·A`, `MV·A`).
  `ReactivePower::from_unit::<VoltAmpere>` is unchanged (#221).
- [patch] `AngularWavenumber` (rad/m) with `RadianPerMeter`. Like
  `AngularVelocity::from_frequency`, `from_wavenumber` and `wavenumber`
  apply 2π. `from_wavelength`, `wavelength` and `phase(distance) -> Angle`
  are also added (#257).
- [patch] `ElasticModulus`, which shares the pressure dimension. The
  explicit `from_pressure` and `pressure` bridges convert it, and it uses
  `Pascal`, `Kilopascal`, `Megapascal` and prefixed pascals (#241).

## 0.10.0

Breaking (pre-1.0 minor). Python 0.5.0 and runtime 0.3.0 package versions are
unchanged; the Python binding already adds same-tag quantities, so it now
agrees with Rust.

### Changed
- [minor] Additivity is declared at the semantic tag. Every tagged quantity
  except absolute temperature now adds and subtracts with its own tag
  (`Angle + Angle`, `Stress + Stress`, `Information + Information`, …);
  absolute temperature keeps its affine rules. Temperature difference now
  uses the same additive kernel instead of its own duplicate impls (#213).
- [minor, breaking] `Activity::decayed` takes a `DecayConstant` and an
  `elapsed` time and delegates to `DecayConstant::remaining_fraction`, so a
  frequency or perfusion rate can no longer stand in for `λ` (#255).
  Migrate: `ReciprocalTime` → `DecayConstant::from_base(λ)` or
  `DecayConstant::from_half_life(t½)`.
- [minor, breaking] `Length::roche_limit` takes the primary's and the
  satellite's `MassDensity`: `d = R_M·(2ρ_M/ρ_m)^{1/3}`. The old mass form
  paired the primary radius with a mass ratio and gave 3.48e7 m for
  Earth–Moon instead of 9.48e6 m (#214).

### Added
- [minor] `Intensity::inverse_square_from(reference, distance)`,
  `Power::isotropic_irradiance(distance)` and
  `RadiantIntensity::irradiance_at(distance)`, inverse-square laws whose
  dimensions close without a hidden reference distance (#255).

### Deprecated
- `Intensity::inverse_square(distance)`: it assumes the reading was taken at
  1 m. It now delegates to `inverse_square_from` with a 1 m reference, which
  can differ from the old `I·r⁻²` in the last bit (#255).

## 0.9.3

### Fixed
- [patch] Composed decade units round their scale once: `Product` and
  `Quotient` of decade-exact units (including the coherent `1.0`) now
  compute `10^(a±b)` directly, so `dm·dm` matches `Power<dm, 2>` and
  `SquareDecimeter` at exactly `1e-2`, and `g/cm³` is exactly `1e3` (#217).

## 0.9.2

### Fixed
- [patch] `Quantity::sqrt` and the law square roots use the native IEEE 754
  `sqrt`: `sqrt(−∞)` is NaN and `sqrt(−0)` is −0, no libm `pow` call (#218).
- [patch] `DecayConstant::daughter_number` uses an `expm1` form anchored on
  the slower constant: accurate for near-equal constants, returns the
  equal-constant limit `N₀·λt·e^(−λt)` instead of NaN, and cannot overflow
  (#260).
- [patch] The Bohr radius, hydrogen levels and plasma frequency compose
  their constants once in binary64, so f32 no longer underflows to NaN or
  loses ~260 ulp (#216).
- [patch] `medium_wave_speed` and `dielectric_wave_speed` scale the exact
  defining `SPEED_OF_LIGHT`; ε₀ and mₑ are described as CODATA 2022 values
  (#222).
- [patch] `asin_value`, `snell_transmit`, `critical_angle`, `lorentz_factor`
  and `invariant_mass` document the NaN/∞ they return out of domain instead
  of a panic they never raised (#215).

## 0.9.1

### Added
- [patch] Typed second- and third-order mass-action coefficients
  (`SecondOrderRateCoefficient`, m³/(mol·s); `ThirdOrderRateCoefficient`,
  m⁶/(mol²·s)) with coherent and litre-based units (`CubicMeterPerMoleSecond`,
  `LiterPerMoleSecond`, `SexticMeterPerSquareMoleSecond`,
  `SquareLiterPerSquareMoleSecond`). `k₂·c·c` and `k₃·c·c·c` close to
  `ReactionRate`. Additive only, so `^0.9` consumers resolve it unchanged.
  Units are declared through the shared `linear_units!` catalog (#208).

## 0.9.0 (core candidate)

### Added
- [minor] Tag catalytic turnover separately from frequency and radioactive
  decay. Add per-second and per-minute units and generate the Python surface.

### Fixed
- [patch] Validate optional derive provenance against resolved dependencies.
  Eunomia 0.12.2 omits both derive crates on the scalar-only path.

## Unreleased

- [patch, Core 0.8.1 candidate] Add `MagneticFluxDensityRate` for
  Faraday’s law (Atlas #959). In coherent SI, electric field divided by
  length and magnetic flux density divided by time both yield T/s. This
  Core-only release candidate also includes the typed thermal-index
  unit additions below; Python and runtime package versions are unchanged.

- [minor] Add scaled power and intensity units (`Milliwatt`,
  `MilliwattPerSquareCentimeter`) for the Kwavers IEC thermal-index
  conversion (aequitas#244, kwavers#1674). Add power-per-length and
  power-frequency dimensions and units for dimensionally correct divisors.

- [minor, breaking] Candidate Core 0.8.0 completes the coordinate provider
  after the intermediate 0.7.0 registry publication at `d97d2e42`.
  The published error enum had four exhaustive variants; adding Semantic,
  Kind and Coefficients and making it non-exhaustive requires a new
  pre-1.0 minor. Add a wildcard arm to downstream exhaustive matches.
  The protocol version and existing typed wire verification are preserved.
  The clean archive example now requires checked decode, SI/non-SI point
  and interval identities, and the exact longest-name framing boundary.
  Runtime and Python manifests retain their published versions in this
  Core-only release slice; qualify and version those separately after an
  independently installed registry Core. No release or compatibility
  verdict is implied by the candidate manifest.

- [patch, unreleased correction] Restore the provider-derived maximum semantic
  name length lost during the #225 re-slice, preserving coordinate decode
  framing and its typed errors. No version or wire change.

- [patch, verification] Rehearse version-changing provider PRs against the
  existing blocking registry SemVer gate and an isolated, locked Core archive
  consumer at the declared Rust floor before publication. No publishing step.

- [minor, breaking] Candidate provider cohort: Aequitas 0.7.0,
  runtime 0.3.0, Python 0.5.0. The coordinate API is additive in the
  law crate, but relocating the public adapter enum and trait changes
  their defining crate; the Python adapter SemVer comparison against
  0.4.0 reports two missing-item findings. Preserve the public import
  paths and protocol-v1 names through reexports, with one provider-owned
  type and trait, rather than copying the catalog or suppressing lints.
  Runtime and Python follow the new provider dependency identity;
  rebuild consumers against the same provider version. No publication
  or gate closure is implied by these candidate manifest versions.

- [minor] Share versioned coordinate descriptors for typed Rust archives.
  Preserve the Python wire names, bound signed-byte static reflection, and
  retain point, interval, SI and CT identities with their provider coefficients.
  Add the international inch to the unit catalog.

- [minor] Candidate provider-owned bounded wire coordinate identity: share the existing stable semantic vocabulary and checked signed-byte dimension reflection with the Python adapter. Add allocation-free typed coordinate encoding and exact verification for named/composed linear and affine units. Coordinate records identify physical maps (not spelling), carry the existing semantic wire name, and do not apply affine offsets to uncertainties. This is a typed verification contract, not a dynamic unit registry or the separate CT-coordinate family. Native and downstream qualification pending; do not fold this feature into the 0.5.1 release cohort.

- [minor] Python adapter 0.3.0: reject dimensions outside the protocol-v1 signed-byte exponent range at compile time; make the semantic tag vocabulary non-exhaustive with an extensible inventory slice. Retain existing wire names and protocol version. This adapter release is independently versioned and targets the published 0.6.0 provider; 0.2.0 already shipped from main without these changes.

- [minor] Add per-area electrical dimensions, quantities and units
  (`ConductancePerArea`, `CapacitancePerArea`; `SiemensPerSquareMeter`,
  `SiemensPerSquareCentimeter`, `FaradPerSquareMeter`,
  `FaradPerSquareCentimeter`, `MillisiemensPerSquareCentimeter`,
  `MicrofaradPerSquareCentimeter`) and scaled electrical units
  (`Millivolt`, `Millisiemens`, `Microfarad`) for membrane and
  Hodgkin–Huxley consumers in Kwavers.

- [patch] Add checked, transparent non-SI CT coordinates (`StandardHu`,
  `HuDifference`, `ShiftedCtNumber`) and dimensionless interval ratios for
  shared Kwavers, Helios and Ritk consumers. Keep scanner policy downstream.
  Rust 0.6.0 carries the current provider identity; Python 0.2.0 exposes the
  same checked coordinates against ^0.6.0, and runtime 0.2.0 aligns the
  dependency floor.
- [minor, breaking] Runtime 0.2.0 bridges Aequitas 0.6 quantities. Upgrade
  both dependencies together; consumers pinned to Aequitas 0.5 should keep
  runtime 0.1.0.

- [minor, breaking] Python adapter 0.4.0 matches the Rust affine temperature
  laws (#219). Two absolute temperatures now subtract to a temperature
  interval, and adding two absolutes raises an error. For statically checked
  addition and subtraction, use concrete constructors (such as `length`)
  or narrow a plain `Quantity` to its concrete class first. The Rust core
  dependency remains 0.6.0. The separate PyPI wheel release uses
  `pypi-aequitas-python-v<version>`.

- [patch] Refresh the locked tracing dependency `pin-project-lite` to 0.2.19 after crates.io yanked 0.2.17.

- [patch] Automate reviewable correction patches for workspace lock and generated binding drift.

- [patch] Validate registry requirements for publishable sibling dependencies and verify candidate lockfiles before replacing the repository lock.
- [patch] Check shared dependency declarations and locked sibling package identities. Derive SemVer coverage for CI and release from crates.io-eligible workspace members.

## [aequitas-runtime 0.1.0](https://crates.io/crates/aequitas-runtime/0.1.0) — 2026-11-22

- [minor] Add exact rational SI dimension algebra and dimensioned scalars
  and buffers with a bridge from the existing Aequitas 0.5.0 quantities.


## [aequitas-python 0.1.0] - 2026-11-21

### Added

- [minor] Offer the Python quantity protocol and `Dimensioned<D>` adapter
  to Rust extensions through crates.io. The package uses Aequitas 0.5.0.

## [0.5.0] - 2026-11-19

### Added

- [minor] Publish typed standard atmosphere, gravity, molar gas, reduced
  Planck, Stefan–Boltzmann, vacuum electromagnetic, and electron mass
  constants. Values follow CODATA 2022 and NIST reference definitions.
- [minor] Add dimension-preserving scalar materialization through
  `Quantity::cast` and mutable canonical storage access through
  `Quantity::as_base_mut`.

### Fixed

- [minor] Preserve the surface tension dimension through additive
  arithmetic, including assignment.

## [0.4.0] - 2026-11-19

### Added

- [minor] Implement the current BIPM SI Brochure catalog with its seven
  defining constants, all named SI and Table 8 units, typed logarithmic
  levels, and decimal and binary prefix composition. Expose named and
  prefixed units and logarithmic levels in Python.

### Changed

- [minor] Resolve Eunomia and Eunomia Derive from crates.io. Aequitas keeps
  its `no_std` support with default features disabled.

### Breaking

- Move direct Eunomia dependencies to the 0.12 line when sharing scalar
  types with Aequitas 0.4.0. Aequitas 0.3.2 accepts Eunomia 0.10 and 0.11.

## [0.3.2] - 2026-10-30

### Changed

- [patch] The Eunomia requirement widens to `>=0.10.0, <0.13.0`, admitting the
  published Eunomia 0.12 const-float factory while retaining the 0.10 and 0.11
  provider lines. No quantity, unit, dimensional-law or numeric behavior
  changes.

## Eunomia 0.11 compatibility — 0.3.1 (2026-10-19)

### Added

- [minor] `MagneticFluxDensity` quantity with coherent `Tesla` unit
  (`F = B·I·L` Lorentz law, proven in `tests/dimension_laws/electrical.rs`).
- [minor] Non-SI pressure units `Bar`, `StandardAtmosphere`,
  `PoundPerSquareInch`, and `MillimeterOfMercury` (conventional, distinct
  from the torr), velocity units `KilometerPerHour`, `MilePerHour`, `Knot`,
  and `FootPerSecond`, and the linear `Rankine` temperature unit, each with
  `Pressure`/`Stress`, `Velocity`, or `ThermodynamicTemperature` impls and
  derivation-proving tests (`tests/non_si_pressure_velocity.rs`).

### Changed

- [patch] Aequitas 0.3.1: admit Eunomia `>=0.10.0, <0.12.0` without
  removing current-provider support. The 0.11 addition is a const constructor;
  existing numeric APIs and implementation behavior remain unchanged.
- Preserve all Rust sources, tests, features, deadlines and external lock
  records. No compatibility adapter or provider-source override is introduced.
  Final CI, publication and the actual 0.11 consumer gate remain pending.

All externally observable changes are recorded here.

## [0.3.0] - 2026-10-15

### Breaking

- Require Eunomia 0.10 for the public quantity scalar bounds and conversion
  surface. Provider scalar identities must come from that same version line;
  this adopts the provider's CastFrom/CastTo retirement without adding aliases.

### Migration

- Advance Rust consumers to `aequitas = "0.3"` and Eunomia 0.10, retaining a
  single reviewed provider identity in the lock. Use the provider's named
  conversion contracts. Rust algorithms, tests and Python API behavior remain
  unchanged; the independently versioned Python distribution stays 0.1.0.
  See [ADR 0019](docs/adr/0019-eunomia-010-cohort.md).

## [Unreleased]

### Changed

- The Python floor moves from 3.8 to 3.10, and the structural read allocates
  nothing. `abi3-py310` is the lowest stable-ABI level that exposes
  `PyUnicode_AsUTF8AndSize`, so it is the lowest at which the tag's marker name
  can be borrowed rather than copied into a `String` on every call; that is the
  read's last Rust heap allocation, now gone (measured 1.0000 -> 0.0000 per
  call, with the floor and the code change separated so neither alone accounts
  for it). Observable to a Python user twice over: `requires-python` is now
  `>=3.10` and the abi3 wheel is tagged `cp310-abi3`. Python 3.8 and 3.9 are
  past end of life, and `kwavers-python` still publishes the 3.8 floor, so a
  user on either version can install that distribution but not this one.

- The semantic wire name resolves to its marker through
  `SemanticTag::from_name`, beside `name()` in the file that owns the
  vocabulary, instead of a scan of `SemanticTag::ALL` that both the consumer and
  the round-trip test wrote out separately. Not observable — the same names map
  to the same markers and an unknown name raises the same `ValueError` — but the
  mapping now has one owner, and the read path resolves it by `match` rather
  than by comparing every earlier name.

- The structural quantity read allocates once per call instead of twice. The
  protocol tag's exponents are read straight into the fixed-width axis array,
  where unpacking the tag as `(Vec<i64>, String)` built a seven-element vector
  only to copy it and drop it. Nothing observable changes: the admitted input is
  the same (any iterable of integers, not merely a sequence, which is why
  pyo3's array extractor was rejected), and every error message this function
  raises is unchanged, with the malformed-tag cases that assert them extended to
  cover an over-long tag and an out-of-range exponent. Measured 2.000 -> 1.000
  allocations per call on both the read and the `Dimensioned` path. The
  remaining allocation is the semantic marker's name, which cannot be borrowed
  under this crate's `abi3-py38` floor.

- Split the law crate's dimensional-identity tests into one leaf per SI unit
  domain (kinematics, mechanics, thermal, transport, hydraulics, electrical,
  radiation), moved the complex-valued identities into the leaf that already
  owns the value-kind axis, and reduced the aggregate file to `#[path]` wiring.
  The affine temperature arithmetic is likewise separated from the
  dimension-generic additive kernel it was mixed with. Nothing observable
  changes: the 40 test functions are identical by name, the public quantity and
  unit paths are untouched, and `scripts/generate-surface.py check` still
  reports all four generated artifacts current.

- Enable executable mdBook samples through the shared Atlas Pages workflow.
  The nine existing Rust fences now compile against the packaged `aequitas`
  library under the pinned Rust 1.97.0 gate instead of being silently ignored.
  The caller also pins the existing Atlas workflow commit so the hosted reusable
  workflow resolves before job creation.

- Split the derived SI unit implementations into domain-named modules while
  retaining the existing public unit paths and transport boundary. The
  `derived` manifest now contains only module declarations and re-exports.

- Split the binding's test files and production modules into one leaf per
  contract, with shared fixtures defined once instead of per leaf. Nothing
  observable changes: the declaration surface is identical (71 function
  definitions, none added and none removed), the generated classes, stubs and
  method behaviour are untouched, and the suite still reports 239 tests.

- `DimensionTag::combine` takes its checked operation as a generic parameter
  instead of a `fn` pointer, so both call sites monomorphize and the seven-axis
  loop inlines. Not observable, and no speedup is claimed: the measured change
  (1.70 ns to 1.79 ns per call) is noise for a loop of seven checked
  additions, so the justification is that the abstraction is now zero-cost.

- The Eunomia manifest requirement moves to 0.9. Nothing observable changes
  in this crate's surface — the quantity and unit seams route through
  Eunomia's renamed `UnitScalar::scale_by_factor`/`divide_by_factor` methods
  internally — but a consumer workspace now resolves `eunomia 0.9.0`, the
  first Eunomia to carry the `eunomia-derive` derive macros, and the
  registry floor for the renamed seam is that version.

### Added

- `aequitas-python` publishes an x86_64 macOS wheel per ABI. The release matrix
  ran four native runners and Intel macOS was not among them, so `pip` there
  fell back to the sdist and needed a Rust toolchain. The cell uses
  `macos-15-intel`, the only standard-runner label for that architecture
  (`macos-13` and its larger siblings were retired on 2025-12-04), and that
  label is itself the last x86_64 image Actions publishes, retiring with the
  macOS 15 image in August 2027 -- so the architecture's end date is recorded
  in the matrix rather than discovered at that point. Both ABIs are built and
  smoke-tested there: `setup-python` serves the free-threaded interpreter on
  Intel macOS as well as the GIL build.

- Compose SI units without adding a named marker per derived unit: `Unit<D>`
  owns conversion scale and allocation-free symbol formatting, a blanket impl
  derives it from `LinearUnit<D>`, and explicit impls cover `Product`,
  `Quotient` and integer `Power`. Coherence stays closed because `LinearUnit`
  now also requires a private named-marker trait, which additionally requires
  `UnitDimension`, so a named unit cannot ship without its composition
  dimension. Decision:
  [ADR 0018](docs/adr/0018-unit-composition.md). Compound scales are
  const-evaluated, inverse conversions divide natively instead of multiplying
  by a reciprocal that could overflow first, and Celsius/Fahrenheit contribute
  temperature *intervals* only -- a compound expression cannot construct an
  affine absolute temperature. Nothing observable changes for named units:
  `scripts/generate-surface.py check` still reports all four generated
  artifacts current. Evidence: `tests/unit_composition.rs` compares named and
  composed units, signed and zero powers, scaled denominators, nested
  expressions, unnamed dimensions and formatting, and compile-fail doctests
  reject dimension and semantic mismatches. No performance improvement is
  claimed.

- `pyaequitas` declares itself safe on free-threaded Python: importing it on
  3.14t leaves the GIL off, and CI runs the Python suite on a free-threaded
  interpreter.

- `pyaequitas` stubs type arithmetic: to a type checker `aq.length(1.0) *
  aq.length(2.0)` is an `aq.Area`, and `aq.length(1.0) + aq.time(1.0)` is an
  error, as it is a `ValueError` at runtime.

- `pyaequitas` has a class per named dimension. `aq.length(2.0)` is an
  `aq.Length`, the product of two lengths an `aq.Area`, and a dimension no
  alias names a plain `aq.Quantity`. Aliases of one dimension are one class
  (`aq.ThermalDiffusivity is aq.AreaPerTime`); the stubs declare every class
  and type each constructor as returning its own, and `aq.CLASSES` maps every
  name to its class.

- Added the `Degree` linear unit for the `Angle` dimension, with
  `SCALE = pi / 180` — the exact defining ratio. `Angle` already carried its own
  semantics but `Radian` was its only unit, so degree-facing call sites wrote
  `Angle::from_unit::<Radian>(x.to_radians())` and the unit lived in a method
  name rather than the type. `Angle::from_unit::<Degree>(90.0)` and
  `angle.in_unit::<Degree>()` now express that directly. Angles remain
  non-additive: `Add` is bound on `BaseAdditiveDimension`, which
  `AngleSemantics` does not implement, and that is unchanged.

- Added the `PowDimension<P>` trait: raising a dimension to the type-level
  integer power `P` multiplies every SI base exponent through typenum
  `Prod`. `Quantity::powi::<P>()` applies the scalar power via
  `FloatElement::powi` while raising the dimension itself at the type
  level — `Length::powi::<P2>()` is an `Area`, `Time::powi::<N1>()` is a
  `ReciprocalTime`, and `powi::<Z0>()` is dimensionless. `uom`'s `powi`
  only scales the value at runtime with a hardcoded per-quantity dimension,
  so this is a strict capability extension. Semantics-marked dimensions
  normalize to `BaseSemantics` (matching `MultiplyDimension` /
  `DivideDimension`). 17 value-semantic tests cover squaring / cubing,
  inversion, negative powers, zero-power, round-trips through `sqrt`,
  dimension shapes, display in `m²`, and semantics normalization.

- Added type-level `SqrtDimension` and `CbrtDimension` traits on the SI
  dimension vector: exponents divisible by two (three) map to their exact
  type-level quotient, implemented generically over every typenum exponent
  and bounded by exact division (`PartialDiv`), so a root exists exactly when
  every exponent divides exactly, for any shape rather than a fixed list;
  semantics-marked inputs normalize to `BaseSemantics`. `Quantity::sqrt` and
  `Quantity::cbrt` root the scalar through `FloatElement` (`cbrt`;
  `powf(0.5)` for `sqrt`) while carrying the halved / thirded dimension —
  `sqrt(area)` is a `Length` and `cbrt(volume)` is a `Length`, with no
  runtime dimension checks. This is the capability the `uom` crate cannot
  express generically (its dimensions are integer-exponent only).
  Value-semantic tests cover dimension halving / thirding, shapes outside
  the shipped inventory, unit-aware display, round-trips through quantity
  multiplication, the kinetic-energy composition (`sqrt(2E/m)`), the
  acceleration-squared path, the reciprocal-time / reciprocal-temperature
  paths, and the sign-preserving `cbrt` of negative operands.

- Completed the scalar-arithmetic ergonomics on `Quantity`: scalar-left
  multiplication (`scalar * quantity`) is now commutative with the existing
  quantity-right form, and `MulAssign`/`DivAssign` scale quantities in place.
  The complex-phasor (`Quantity<Complex<T>, D>`) surface gains the same
  commutative scalar product and compound-assignment operators. 9
  value-semantic tests cover commutativity, in-place scaling, dimension and
  unit preservation, composition with quantity arithmetic, value-vs-compound
  parity, and the complex-phasor paths.

- Added `quantity::UnitDisplay`, a unit-aware display wrapper that formats a
  quantity's value in a chosen linear unit together with its
  `LinearUnit::SYMBOL` abbreviation (e.g. `"2.5 m/s"`). The value is
  materialized through `Quantity::in_unit`, so the printed number is expressed
  in the requested unit rather than the canonical SI base unit. `Debug`
  mirrors `Display`. 5 value-semantic tests cover velocity, scaled length
  (kilometres), derived energy, Debug/Display parity, and immutability.

### Fixed

- `pyaequitas` scaling by a bare number keeps the quantity's dimension, as
  `Quantity<T, D> * T` does in Aequitas. `aq.stress(1.0) * 2.0` was a
  pressure and `aq.angle(1.0) * 2.0` a bare dimensionless value, so a scaled
  stress no longer added to a stress.

- `pyaequitas` arithmetic reads the quantity protocol before `__float__`. A
  protocol-conforming quantity that also defines `__float__` was multiplied
  or divided as a bare scalar, so a length times such a time came back a
  length, with no error raised. Bare numbers remain dimensionless scalars.

## [0.2.0] - 2026-08-09

### Changed

- Enabled crates.io publication with repository-owned trusted-publishing
  automation.
- Removed the revision qualifier from the Eunomia manifest dependency.
  Consumer workspaces now resolve one Eunomia source identity while their lock
  files retain the exact reproducibility pin.

### Added

- Added provider-owned `VolumeChargeDensity` (`C/m³`) and
  `FlexuralRigidity` (`J`) quantities for MEMS charge-gradient and plate
  rigidity contracts. Eunomia complex values retain one observable unit for
  real and quadrature components; no imaginary SI dimension is introduced.

- Added the semantically distinct `MechanicalImpedance` quantity with the
  coherent `kg/s` unit for force-per-velocity radiation and mechanical
  impedance phasors. Eunomia `Complex` real and quadrature components retain
  this single observable unit; no imaginary SI dimension is introduced.

- Added the `VolumetricPowerDensityGradient` quantity and coherent `W/m⁴`
  unit for formulas whose spatial power-deposition derivative is explicit.
  This remains a real SI dimension; complex Eunomia values are still confined
  to numerical phasor boundaries and do not create an imaginary unit.

- Added provider-owned temperature derivatives for velocity, mass density,
  and reciprocal length, with coherent `m/(s·K)`, `kg/(m³·K)`, and `1/(m·K)`
  units. These are real SI dimensions; Eunomia complex values remain valid at
  numerical phasor boundaries without introducing an imaginary unit.

- Added the `Acceleration` quantity and coherent `m/s²` unit for dynamic
  state contracts such as therapeutic microbubble wall acceleration. Eunomia
  complex values remain valid for genuine phasor data; acceleration is a real
  physical dimension with no imaginary-unit counterpart.

- Added the `PressureRate` quantity and coherent `Pa/s` unit for acoustic
  pressure-time-derivative contracts. It is a real pressure rate; Eunomia
  complex values remain reserved for genuine complex phasors at numerical
  boundaries.

- Added the semantic `SpecificEnergy` alias and coherent `JoulePerKilogram`
  unit for mechanical specific-energy metrics such as turbulent kinetic
  energy. It shares the `J/kg` dimension with absorbed dose without introducing
  a radiation-specific or imaginary unit.

- Added the `ElectricalConductivity` quantity and coherent `S/m` unit for
  electromagnetic power-deposition consumers. Its dimensional law composes
  with electric-field magnitude and mass density to produce
  `SpecificAbsorptionRate`; complex Eunomia values remain valid at the
  numerical phasor boundary, while SAR itself is a real magnitude metric.
- Added semantic `MolarConcentration` with `mol/m³`, `mol/L`, and `µmol/L`
  units, plus the `Nanometer` length unit for optical contracts. These
  real-valued units
  preserve Eunomia's complex-valued formula and storage boundaries without
  introducing an imaginary physical unit.
- Named `AreaPerTime` quantity and dimension for planar flow rate per unit
  width, sharing one provider-owned SI axis with thermal diffusivity and
  kinematic viscosity.
- Added `ReciprocalTimeSquared` for vorticity-squared and enstrophy metrics.

- Electric polarizability with coherent `F·m²` units, including Eunomia
  `Complex64` phasors, plus a semantically distinct reciprocal-volume quantity
  for geometric coupling coefficients. Reciprocal volume and entity number
  density share SI exponents but remain separate type-level contracts.

- Mechanical and voltage-transducer dimensions for MEMS consumers: spring
  stiffness, damping coefficient, pressure-per-potential, potential-per-pressure,
  length-per-potential, and surface charge density, with coherent SI unit
  markers. These dimensions keep CMUT/PMUT and sensitivity contracts on the
  provider-owned quantity surface.

- Complex phasor unit conversion through Eunomia's provider-owned
  `UnitScalar` seam, plus the electrical-impedance `Ω` dimension and unit.
  Real and imaginary components share one physical unit; no imaginary unit is
  introduced.
- Electrical charge, potential, conductance, and capacitance quantities with
  coherent Coulomb, Volt, Siemens, and Farad units for typed biophysical and
  sonogenetics contracts.
- Number-density quantity with the coherent `m⁻³` unit for typed population and
  concentration contracts.
- Force quantity with the coherent Newton unit for typed force-balance and
  mechanical-result contracts.
- Absorbed-dose-rate dimension with the coherent `Gy/s` and `W/kg` units, plus
  the `SpecificAbsorptionRate` alias. Radiofrequency dosimetry and radiation
  dosimetry name the same coherent SI dimension, so both spellings resolve to
  one axis and convert without a scale factor. Completes the interface
  vocabulary for the Atlas deposition spine, whose remaining quantities
  (`Intensity`, `VolumetricPowerDensity`, `EnergyPerArea`, `AbsorbedDose`, and
  the bioheat coefficient set) were already present.
- Angle quantity with a distinct radian semantic contract for typed rotational
  and plane-wave geometry.
- Pressure-per-electric-current, quadratic hydraulic-resistance, and hydraulic
  conductance dimensions for typed transducer and nonlinear vascular metrics.
- Optional `serde` support serializes quantities as their canonical scalar
  values while retaining compile-time dimensions in Rust APIs.
- Surface-tension quantity with a distinct semantic dimension and coherent
  `N/m` unit for interfacial and cavitation contracts.
- Mass-density-rate quantity with the coherent `kg/(m³·s)` unit for typed
  perfusion and mass-transfer contracts.
- Energy-per-volume and temperature-difference quantities with `J/m³`,
  `J/ml`, and affine temperature arithmetic for consumer metric contracts.
- Dynamic and kinematic viscosity, volumetric flow rate, acoustic impedance,
  intensity, and volumetric power-density dimensions with coherent SI units.
- Reciprocal-length, area-per-mass, and energy-per-area dimensions with
  `m⁻¹`, `cm⁻¹`, `m²/kg`, `cm²/g`, and `J/m²` units for typed photon and
  optical interaction contracts.
- Absorbed-dose, molar-energy, molar-heat-capacity, and reciprocal-time
  dimensions with coherent `Gy`, `J/mol`, `J/(mol·K)`, and `s⁻¹` units for
  biological-response and kinetic-law contracts.
- Reciprocal-temperature and reciprocal-squared-temperature dimensions,
  quantities, and coherent `K⁻¹`/`K⁻²` units for typed constitutive response
  coefficients.
- Generic `Quantity<T, D>` representation over Eunomia scalar types.
- Type-level SI dimensional algebra and linear unit conversion.
- Initial SI quantities and units required by Atlas multiphysics consumers.
- Specific heat capacity with a dimensionally checked J/(kg·K) contract.
- Differential verification against `uom` 0.38.0.
