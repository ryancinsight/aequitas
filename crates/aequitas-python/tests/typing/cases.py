"""Fixture for the stub check in ``test_typing.py``.

Lines above the marker must type-check cleanly; every line below it must
produce the error code named in its trailing comment. Running mypy over this
file turns "the package ships usable stubs" from a claim into a test.
"""

from typing import List, Optional

import pyaequitas as aq

# --- must type-check clean ---

radius = aq.length(2.5, "mm")
base: float = radius.base
in_cm: float = radius.in_unit("cm")
area: aq.Quantity = radius * radius
scaled: aq.Quantity = 2.0 * radius
names: List[str] = area.quantities
label: Optional[str] = area.quantity
flat: bool = area.is_dimensionless
root: aq.Quantity = area.sqrt()
cubed: aq.Quantity = radius**3
ordered: bool = radius < aq.length(3.0)
no_unit: aq.Quantity = aq.length(1.0)
raw: float = aq.base_value_of(radius, "length")
symbols: List[str] = aq.unit_symbols("pressure")
typed_length: aq.Length = aq.length(1.0)
diffusivity: aq.ThermalDiffusivity = aq.thermal_diffusivity(1.0)
viscosity: aq.KinematicViscosity = aq.kinematic_viscosity(1.0)
widened: aq.Quantity = aq.length(1.0)
product: aq.Area = aq.length(1.0) * aq.length(2.0)
speed: aq.Velocity = aq.length(1.0) / aq.time(1.0)
side: aq.Length = aq.area(4.0).sqrt()
squared: aq.Area = aq.length(2.0) ** 2
scaled_stress: aq.Stress = aq.stress(1.0) * 2.0
frequency: aq.Frequency = 1.0 / aq.time(2.0)
summed: aq.Length = aq.length(1.0) + aq.length(2.0)
fifth: aq.Quantity = aq.length(1.0) ** 5

absolute = aq.thermodynamic_temperature(37.0, "degC")
interval = aq.temperature_difference(10.0, "K")
elapsed: aq.TemperatureDifference = absolute - absolute
warmer: aq.ThermodynamicTemperature = absolute + interval
other_order: aq.ThermodynamicTemperature = interval + absolute
cooler: aq.ThermodynamicTemperature = absolute - interval
intervals: tuple[aq.TemperatureDifference, aq.TemperatureDifference] = (interval + interval, interval - interval)
dynamic: aq.Quantity = aq.Quantity.from_base_of(300.0, "thermodynamic_temperature")
if isinstance(dynamic, aq.ThermodynamicTemperature):
    narrowed_interval: aq.TemperatureDifference = dynamic - absolute

origin = aq.position(1.0, "mm")
moved: aq.Position = origin + aq.length(2.0, "mm")
span: aq.Length = aq.position(3.0) - aq.position(1.0)
also_moved: aq.Position = aq.length(1.0) + origin
reading = aq.absolute_pressure(200_000.0, "Pa")
reference = aq.absolute_pressure(101_325.0, "Pa")
gauge: aq.PressureDifference = reading - reference
back: aq.AbsolutePressure = reference + gauge
neg_radius: aq.Length = -radius
pixel_area: aq.Area = aq.grid_spacing(0.5) * aq.grid_spacing(0.5)
speed_of_light: aq.Velocity = aq.constants.SPEED_OF_LIGHT
atten: aq.AttenuationCoefficient = aq.AttenuationCoefficient.from_reciprocal_length(aq.reciprocal_length(0.5))
slope: aq.AttenuationSlope = aq.AttenuationSlope(0.5) + aq.AttenuationSlope(0.25)

# --- MUST FAIL BELOW ---

aq.length("two", "mm")  # arg-type
radius.nonexistent  # attr-defined
wrong: str = radius.base  # assignment
radius.in_unit(5)  # arg-type
aq.length(1.0) ** 0.5  # operator
mistyped: aq.Time = aq.length(1.0)  # assignment
aq.length(1.0) + aq.time(1.0)  # operator
aq.length(1.0) < aq.time(1.0)  # operator
aq.stress(1.0) + aq.pressure(1.0)  # operator
wrong_product: aq.Length = aq.length(1.0) * aq.length(1.0)  # assignment
absolute + absolute  # operator
interval - absolute  # operator
wrong_interval: aq.ThermodynamicTemperature = absolute - absolute  # assignment
dynamic + dynamic  # operator
origin + origin  # operator
aq.length(1.0) - origin  # operator
reading + reference  # operator
aq.pressure_difference(1.0) - reading  # operator
-absolute  # operator
-origin  # operator
-reading  # operator
