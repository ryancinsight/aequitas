# ADR 0025: Count a quantity in a unit stated at run time

- Status: Accepted
- Date: 2026-12-26
- Class: [arch] [minor]

## Context

A quantity stores the coherent SI unit of its dimension. That works when the
unit is known where the number enters. The coordinates of a mesh, a drawing or
an image volume are different: 3MF and DXF name their unit in the file, one
Boolean takes operands in millimetres and in metres, and the unit is a value
that the mesh carries.

Such numbers have a dimension and no type for it. Kept as `f64`, an area has
been compared with a length, and a coordinate in millimetres has been declared
to be metres. Both compiled.

## Decision

**A marker.** `Local<D>` is a zero-sized dimension: `D`, counted in the unit
that the owner of the number states. `Quantity<T, Local<Length>>` stores the
number as it was read.

**The storage rule** becomes: a quantity stores the base unit of its dimension.
For a `Dimension` that is the coherent SI unit, as before. For `Local<D>` it is
the unit that the owner states. `from_base` and `into_base` mean that unit.

**Algebra.** The laws are those of `D`. Local quantities multiply, divide, take
powers and roots to local ones, and like ones add, subtract and compare. The
result is plain when no exponent is left. For counts of one unit and its powers,
as in a mesh, the unit has then cancelled too. All seven exponents count: a
local velocity over a local length still counts the unit of time. The other
operand of a product may also be a pure number or a dimensionless quantity,
which is the same in every unit. No other SI quantity mixes with a local one,
since pascals times square millimetres are neither.

**The unit is a value here, not in each consumer.** `LocalUnit<B>` is a linear
unit of dimension `B`, made from a named aequitas unit type and from nothing
else. `to_si` and `count` convert with one multiplication or division and one
rounding, to the bit as `from_unit` and `in_unit` do. It is generic, so a time
step in microseconds and a pressure in kilopascals use the same type. It has no
default, since a default unit is a decision of the owner.

**Powers.** A unit of length also converts areas and volumes. It holds the
scales of its square and cube, which are `Power<U, P2>::SCALE` and
`Power<U, P3>::SCALE`. For every unit of length in the catalog, and for the metre
with any prefix, they are the nearest binary64 to the exact value. That needed
`Power` to round once for units that are not powers of ten, and for powers of ten past
10^±22 (ADR 0018): `Power<Foot, P3>` was one binary64 step high. `PowerOf<B>`
lists what a unit of `B` converts. Another power is one more line and one more
scale. The scale of the unit itself is stored inline and the rest behind a
static reference, so a unit takes two words beside the coordinates that it
belongs to.

**Positions.** `Local<Position>` is a point and `Local<Length>` its interval,
with the affine laws of ADR 0024. The zero of a position is the same point in
every unit, so a scale converts it. Local temperatures and pressures have no
affine laws yet, because nothing asks for them.

**Angles have no local unit.** Their exponents are all zero, so the marker
cannot follow them: square degrees would come out as a plain number.

**What a local quantity does not implement.** The rule is that no output may
claim a unit that the type does not know.

- `Unit<Local<D>>` has no implementation and is sealed, so `from_unit`,
  `in_unit` and `display(Meter)` do not compile.
- `WireDimension` has none either, so a `CoordinateDescriptor` cannot record a
  local coordinate as SI. `RuntimeQuantity`, which reflects SI units, refuses a
  local quantity as well.
- `Debug` prints the number alone and stays.
- `serde` writes the number alone, as it does for every quantity, and stays. The
  number is not wrong but incomplete, and its owner must write the unit too.
  Refusing it needs a bound on the implementation, which would break every
  caller that is generic over the dimension.

**The name.** Aequitas says *position* for a point against an interval,
*coordinate descriptor* for a record of exponents and scale, and *semantics* for
what a number means. Leto says *frame* for where an origin is and how axes
point. This marker is about none of these. It says how long one step is, and
that the answer is nearby: local to the owner. `LocalUnit` names the answer.

## Alternatives

- **Convert to metres on entry.** Whole millimetres are exact in binary, and
  metres are not. For 22.5% of pairs of whole millimetres up to 1000, the sum
  of the converted values is not the converted sum. A geometry kernel decides on
  such equalities, so every stored bit and some results would change.
- **`Length` that holds the count.** The type would say metres and be wrong.
- **The unit as a type parameter.** Kernels compiled once would be compiled per
  unit in every consumer, and the unit of a file is still only a value.
- **A marker in the semantic slot of `Dimension`.** It would displace the
  semantic marker, so a local position could not be both. Products normalize
  that slot, which would turn millimetres silently into metres.
- **Only the exponent of length decides whether the marker stays.** This is
  enough for a mesh and wrong for a runtime unit of time or pressure.
- **A second parameter that names the owner.** It would separate meshes from
  images, but not two meshes, which is the mix that occurs. A defaulted
  parameter can be added later.
- **`Calibration<T, D>`.** It maps bare stored counts with a scale and an offset
  from a file. The counts have no dimension, and it has no scale for powers.

## Consequences

- Two owners with different units share one type. Combining them stays a check
  in the running program. The same holds for one owner with a unit of length and
  an unrelated `LocalUnit<Area>`: a product of its lengths belongs to the former.
- Exponents can cancel where units do not. Take 1 m/s counted in km/h, times 1 s,
  over 1 m counted in mm. That compiles to a plain `Dimensionless` of 0.0036, and
  the ratio is 1. An owner that states units of several dimensions has to choose
  them coherent, here mm/s for mm and s, or convert each factor before combining
  them. Units of independent dimensions, such as one length and one time, always
  are.
- `from_base`, `into_base` and `cast` pass through the marker as they do for
  every dimension.
- Type errors name `Local<..>`, but still print long exponent types.
- Consumers that match on `Quantity<T, Dimension<..>>` do not accept a local
  quantity. Leto's metric methods need implementations for `Local<D>`.

## Verification

Compile-fail documentation tests on `Local` and `LocalUnit` cover each mix that
must be refused. Conversions of a length, an area and a volume in metres,
centimetres, millimetres, micrometres, inches and feet are compared with exact
fractions, in binary64 and binary32. A unit as a value is compared bit for bit
with the unit as a type. Size, alignment and slice views show that the marker
occupies nothing.
