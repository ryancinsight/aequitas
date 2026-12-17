# ADR 0024: Affine length position, and the horae time-point boundary

- Status: Accepted
- Date: 2026-12-17
- Class: [arch] [minor]

## Context

Image geometry needs an absolute length coordinate that is not a displacement.
Temperature already splits a point from its interval. Length did not, so an
origin could be added to an origin and passed where a spacing was required.

Time has the same affine shape, but horae already owns `horae::time::Instant`.
A second instant type in aequitas would compete with that owner. File formats
still need calendar-aware conversion of a count ("days since an epoch") into
a duration, and a runtime scale and offset from stored counts onto a quantity.

## Decision

`Position` is a length with `PositionSemantics`. It is not additive and it is
not scaled by a bare scalar. The affine laws are `Position + Length = Position`,
`Length + Position = Position`, `Position − Position = Length` and
`Position − Length = Position`. Metre and millimetre convert by scale alone.
A frame origin is consumer policy.

A physical point of dimension `D` is `[Position<T>; D]`, or a Leto vector whose
component is `Position<T>`. A displacement is the same shape of `Length`.
Leto owns the array. Aequitas owns the component.

`horae::time::Instant` remains the only time point. Aequitas does not define
`Instant` or `TimeInstant`. Horae keeps these laws on its own type: an instant
plus an instant does not exist, an instant minus an instant is `Time`, and an
instant plus a `Time` is an instant. Aequitas supplies the pieces that instant
needs:

- `Time`, including the day of 86400 seconds.
- `calendar::elapsed_seconds` and `elapsed_time`, which convert a CF count of
  seconds, minutes, hours, days, months or years into a `Time`. A day and
  smaller units are the same on every supported calendar. A month is one
  twelfth of the calendar's mean year: 365.2425 days for `standard` and
  `proleptic_gregorian`, 365 for `noleap`/`365_day`, 366 for `all_leap`/`366_day`,
  360 for `360_day`, and 365.25 for `julian`. Turning a year-month-day into
  that count, including the 1582 cutover, stays in horae.
- `Calibration<D>`, the map `physical = stored * scale + offset` used by NWB,
  CF `scale_factor`/`add_offset` and FITS `BSCALE`/`BZERO`.
- `SampleRate`, a reciprocal-time marker distinct from `Frequency`.

Absolute and gauge pressure use the same affine split as temperature.
Untagged `Pressure` remains for callers that do not make the distinction.

## Rejected alternative

A `TimeInstant<Epoch, Calendar>` in aequitas would make instant arithmetic a
compile error without horae, and it would duplicate the type horae already
exports. Leaving calendar year lengths to every consumer reintroduces the
86400-second assumption for hours, 360-day years and no-leap years.

## Verification

Position and pressure affine laws, calendar second counts, calibration
round-trips and the sample-rate marker are tested against the SI and CF
definitions. Coordinate records for a position and an absolute pressure are
points with a zero offset; their intervals are linear.
