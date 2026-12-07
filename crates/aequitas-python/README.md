# pyaequitas

SI physical quantities and dimensional arithmetic for Python, backed by the
Rust [Aequitas](https://github.com/ryancinsight/aequitas) crate.

```bash
pip install aequitas-python
```

```python
import pyaequitas as aq

radius = aq.length(2.5, "mm")
radius.base            # 0.0025 -- always canonical SI base units
radius.in_unit("cm")   # 0.25

area = radius * radius
area.quantity          # 'area'

speed = aq.length(10.0, "m") / aq.time(2.0, "s")
speed.quantity         # 'velocity'
speed.in_unit("m/s")   # 5.0
```

Operations that do not make physical sense raise instead of returning a
plausible number:

```python
aq.length(1.0, "m") + aq.time(1.0, "s")
# ValueError: cannot add `m` and `s`: dimensions differ
```

## What crosses the boundary

Aequitas encodes SI dimensions in Rust types. `Quantity<T, D>` is
`#[repr(transparent)]` over `T` with `D` in `PhantomData`, so dimensional
correctness is discharged by the compiler and erased before the binary exists.
There is nothing left at runtime for Python to hold.

This package therefore carries the dimension as data: a magnitude in canonical
SI base units, the seven SI base exponents, and a semantic discriminant.
Checks that `rustc` performs at compile time happen here when the operation
runs. Every unit symbol and scale factor is read from the Rust `LinearUnit`
associated constants, so a conversion here and a conversion in Rust cannot
disagree.

## Why the semantic discriminant

The exponent vector alone would merge quantities Aequitas deliberately keeps
apart. Stress and pressure are both `m^-1 kg s^-2`; an absolute temperature
and a temperature difference are both `K`; surface tension and energy per area
are both `kg s^-2`. Each pair differs only in its marker, so the marker is part
of the dimension tag:

```python
aq.stress(1.0, "Pa") + aq.pressure(1.0, "Pa")
# ValueError: cannot add `m^-1 kg s^-2 [stress]` and `m^-1 kg s^-2`
```

The same reason makes unit lookup quantity-scoped: `Pa` belongs to both
pressure and stress, `K` to both temperature quantities, and `J` to both energy
and flexural rigidity, so a bare symbol does not identify a unit.

## Interoperating with other extensions

Rust extensions can use the crates.io package for the same quantity protocol
and `Dimensioned<D>` argument types:

```toml
[dependencies]
aequitas_python = { package = "aequitas-python", version = "0.1.0" }
```

Two independently built extension modules do not share Rust types, so this
package publishes a structural contract rather than a class to downcast to. An
object is a quantity when it exposes:

- `__aequitas_base__` -- the magnitude in canonical SI base units, as a float;
- `__aequitas_dimension__` -- `((int x 7), str)`: the SI exponents in length,
  mass, time, current, temperature, amount, luminosity order, then the semantic
  discriminant.

Anything satisfying that participates in arithmetic here, whatever built it:

```python
class Reading:
    __aequitas_base__ = 1500.0
    __aequitas_dimension__ = ((1, 0, -1, 0, 0, 0, 0), "base")

aq.length(3.0, "mm") / aq.time(2.0, "us")   # a velocity
aq.base_value_of(Reading(), "velocity")     # 1500.0, dimension validated
```

A consumer wanting the magnitude without depending on this package at all can
read the two attributes directly. `PROTOCOL_VERSION` changes only when the tag
shape does.

## Typing

The package ships `py.typed` and generated stubs. Each dimension Aequitas names
is a subclass of `Quantity` -- `aq.Length`, `aq.Area`, `aq.AreaPerTime` -- and
every constructor and operation returns an instance of the class for its
dimension, so a checker reads `aq.length(2.0)` as a `Length`. Aliases of one
dimension are one class (`aq.ThermalDiffusivity is aq.AreaPerTime`), and a
dimension no alias names, such as `m^5`, is a plain `Quantity`. `aq.CLASSES`
maps every name to its class.

Arithmetic is typed too. The stubs carry the dimensional algebra as
overloads, so a checker infers `Area` from `length * length` and rejects
`length + time` before the program runs, as the runtime rejects it with
`ValueError`. A value typed as plain `Quantity` -- a dimension no alias names,
or one a checker cannot see -- does not add to a named class on its right;
narrow it with `isinstance` first.

## Free-threaded Python

The module declares itself safe without the GIL, so importing it on a
free-threaded interpreter (3.14t and later; PyO3 supports none earlier)
leaves the GIL off. Quantities are
immutable and may be shared across threads. A free-threaded build needs a
wheel built for its version; the abi3 wheel serves every GIL build from 3.10.

## Units

`aq.quantity_names()` lists every quantity; `aq.unit_symbols(name)` lists the
units one accepts. Both come from the Rust inventory, not a copy of it.

A symbol resolves within the quantity it is given to, and that is what makes
temperature work. `degC` and `degF`, and their symbol spellings `°C` and `°F`,
are affine for `thermodynamic_temperature`, so
`aq.thermodynamic_temperature(0.0, "degC").base` is `273.15`, and linear for
`temperature_difference`, where ten degrees Celsius is ten kelvin. The offset
is the law crate's `AffineUnit::OFFSET`, read at build time, never a copy
maintained here.

Subtracting two absolute temperatures returns a `TemperatureDifference`.
For example, `aq.thermodynamic_temperature(37, "degC") -
aq.thermodynamic_temperature(27, "degC")` is a 10 K interval (also 10 °C
or 18 °F as an interval). Adding an interval to an absolute temperature
returns an absolute temperature; adding two absolute temperatures is invalid.
If a type checker only knows the operands as `Quantity`, narrow them to a
concrete quantity class (for example with `isinstance`) before adding or
subtracting. Runtime operations still check the actual dimension tags.

Metric powers of the metre are accepted for the dimension they measure:
`mm²`, `cm²`, `dm²`, `dam²`, `hm²` and `km²` for `area`, and `mm³`, `cm³`
and `dm³` for `volume`. `dam²` and `hm²` are the are (`a`) and the hectare
(`ha`); `cm³` and `dm³` are the millilitre and the litre. Every spelling is a
unit marker of the law crate, so a Rust caller has the same set. Cubic
decametres, hectometres and kilometres, the Unicode character `℉` (U+2109) and
the Greek letter mu (U+03BC) as a micro prefix are not accepted.

## Licence

MIT OR Apache-2.0.
