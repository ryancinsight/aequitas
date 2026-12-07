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
one_class: aq.ThermalDiffusivity = aq.kinematic_viscosity(1.0)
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
sum_of_intervals: aq.TemperatureDifference = interval + interval
difference_of_intervals: aq.TemperatureDifference = interval - interval
dynamic: aq.Quantity = aq.Quantity.from_base_of(300.0, "thermodynamic_temperature")
if isinstance(dynamic, aq.ThermodynamicTemperature):
    narrowed_interval: aq.TemperatureDifference = dynamic - absolute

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
interval + radius  # operator
dynamic + dynamic  # misc
