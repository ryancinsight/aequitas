"""Python-side behaviour of the built wheel.

These exercise the surface as a consumer meets it: the importable package, the
generated constructors, and the operator protocol. The Rust suite covers the
same laws from the other side; what only this suite can reach is whether the
wheel imports, whether the constructors were generated, and whether Python's
operator dispatch lands where it should.
"""

from __future__ import annotations

import math

import pytest

import pyaequitas as aq


def test_every_named_quantity_has_a_constructor() -> None:
    names = aq.quantity_names()
    for name in names:
        assert callable(getattr(aq, name)), name


def test_construction_scales_into_base_units() -> None:
    assert aq.length(2.5, "mm").base == 0.0025
    assert aq.length(1.0, "km").base == 1000.0
    assert aq.mass(250.0, "g").base == 0.25
    assert aq.magnetic_flux_density(3.0, "T").base == 3.0


def test_optical_pulse_fluence_named_unit() -> None:
    for value, expected in [(1.0, 10.0), (20.0, 200.0), (0.62, 6.2)]:
        fluence = aq.energy_per_area(value, "mJ/cm²")
        assert fluence.base == pytest.approx(expected)
        assert fluence.in_unit("J/m²") == pytest.approx(expected)
        assert fluence.in_unit("mJ/cm²") == pytest.approx(value)
    assert "mJ/cm²" in aq.unit_symbols("energy_per_area")
    assert "mJ/cm²" not in aq.unit_symbols("surface_tension")
    assert "mJ/cm²" not in aq.unit_symbols("intensity")


def test_construction_without_a_unit_takes_base_units() -> None:
    assert aq.length(3.0).base == 3.0


def test_in_unit_inverts_construction() -> None:
    value = 12.5
    assert aq.length(value, "mm").in_unit("mm") == value
    assert aq.pressure(value, "kPa").in_unit("kPa") == value


@pytest.mark.parametrize(
    ("left", "right", "expected"),
    [
        ("length", "length", "area"),
        ("velocity", "time", "length"),
        ("pressure", "area", "force"),
    ],
)
def test_multiplication_lands_on_the_derived_quantity(
    left: str, right: str, expected: str
) -> None:
    product = getattr(aq, left)(2.0) * getattr(aq, right)(3.0)
    assert product.quantity == expected
    assert product.base == 6.0


def test_division_lands_on_the_derived_quantity() -> None:
    speed = aq.length(10.0, "m") / aq.time(2.0, "s")
    assert speed.quantity == "velocity"
    assert speed.in_unit("m/s") == 5.0


def test_thermal_diffusivity_derives_from_its_constituents() -> None:
    # The worked example from the Aequitas README, through Python.
    density = aq.mass_density(1000.0)
    heat_capacity = aq.specific_heat_capacity(4000.0)
    conductivity = aq.thermal_conductivity(0.6)

    diffusivity = conductivity / (density * heat_capacity)

    assert diffusivity.dimension == aq.dimension_of("thermal_diffusivity")
    assert diffusivity.base == pytest.approx(1.5e-7)


def test_a_dimension_does_not_identify_a_quantity() -> None:
    # Seven dimensions carry several aliases. `m^2/s` is the widest: a derived
    # value reports the first name, and `quantities` reports all of them, so a
    # caller is never handed one alias as though it were an identity.
    diffusivity = aq.thermal_conductivity(0.6) / (
        aq.mass_density(1000.0) * aq.specific_heat_capacity(4000.0)
    )
    assert diffusivity.quantities == [
        "area_per_time",
        "thermal_diffusivity",
    ]
    assert diffusivity.quantity == "area_per_time"
    assert aq.absorbed_dose(1.0).quantities == ["absorbed_dose", "specific_energy"]


def test_an_unnamed_dimension_reports_no_names() -> None:
    exotic = (
        aq.length(1.0)
        * aq.length(1.0)
        * aq.length(1.0)
        * aq.length(1.0)
        * aq.length(1.0)
    )
    assert exotic.quantities == []
    assert exotic.quantity is None


def test_adding_unlike_dimensions_raises() -> None:
    with pytest.raises(ValueError, match="dimensions differ"):
        aq.length(1.0, "m") + aq.time(1.0, "s")


def test_stress_and_pressure_do_not_add() -> None:
    # Identical exponents; only the semantic marker separates them.
    assert aq.stress(1.0, "Pa").dimension[0] == aq.pressure(1.0, "Pa").dimension[0]
    assert aq.stress(1.0, "Pa").dimension[1] == "stress"
    assert aq.pressure(1.0, "Pa").dimension[1] == "base"
    with pytest.raises(ValueError):
        aq.stress(1.0, "Pa") + aq.pressure(1.0, "Pa")


def test_absolute_temperature_subtraction_returns_an_interval() -> None:
    hot = aq.thermodynamic_temperature(37.0, "degC")
    cool = aq.thermodynamic_temperature(80.6, "degF")  # 27 °C
    for result, expected in ((hot - cool, 10), (cool - hot, -10), (hot - hot, 0)):
        assert isinstance(result, aq.TemperatureDifference)
        assert result.in_unit("degC") == pytest.approx(expected)
        assert result.in_unit("degF") == pytest.approx(expected * 1.8)


def test_absolute_temperature_and_interval_obey_affine_laws() -> None:
    point = aq.thermodynamic_temperature(37.0, "degC")
    interval = aq.temperature_difference(18.0, "degF")
    for result, expected in ((point + interval, 47), (interval + point, 47), (point - interval, 27)):
        assert isinstance(result, aq.ThermodynamicTemperature)
        assert result.in_unit("degC") == pytest.approx(expected)
    assert (interval + interval).in_unit("degC") == pytest.approx(20)
    assert (interval - interval).in_unit("degC") == 0.0
    with pytest.raises(ValueError, match="absolute temperatures"):
        point + point
    with pytest.raises(ValueError, match="absolute temperature"):
        interval - point


def test_position_and_length_obey_affine_laws() -> None:
    start = aq.position(1.0, "m")
    end = aq.position(4.0, "m")
    span = end - start
    assert type(span) is aq.Length
    assert span.in_unit("m") == 3.0
    moved = start + aq.length(2.0, "m")
    assert type(moved) is aq.Position
    assert moved.base == 3.0
    assert type(aq.length(2.0) + start) is aq.Position
    assert (aq.length(2.0) - aq.length(1.0)).base == 1.0
    with pytest.raises(ValueError, match="positions"):
        start + end
    with pytest.raises(ValueError, match="position"):
        aq.length(1.0) - start
    with pytest.raises(ValueError, match="position"):
        start * 2.0
    with pytest.raises(ValueError, match="position"):
        2.0 * start
    with pytest.raises(ValueError, match="position"):
        start / 2.0


def test_absolute_pressure_and_difference_obey_affine_laws() -> None:
    high = aq.absolute_pressure(300_000.0, "Pa")
    low = aq.absolute_pressure(100_000.0, "Pa")
    gap = high - low
    assert type(gap) is aq.PressureDifference
    assert gap.in_unit("kPa") == pytest.approx(200.0)
    restored = low + gap
    assert type(restored) is aq.AbsolutePressure
    assert restored.base == pytest.approx(300_000.0)
    assert type(gap + low) is aq.AbsolutePressure
    assert type(high * 2.0) is aq.AbsolutePressure
    assert (high * 2.0).base == pytest.approx(600_000.0)
    with pytest.raises(ValueError, match="absolute pressures"):
        high + low
    with pytest.raises(ValueError, match="absolute pressure"):
        gap - high


def test_shared_scale_units_construct_named_quantities() -> None:
    assert aq.position(5.0, "mm").base == pytest.approx(0.005)
    assert aq.absolute_pressure(101.3, "kPa").base == pytest.approx(101_300.0)
    assert aq.absolute_pressure(1.0, "bar").base == pytest.approx(1.0e5)
    assert aq.pressure_difference(1.0, "atm").base == pytest.approx(101_325.0)
    assert aq.gauge_pressure(1.0, "mmHg").base == pytest.approx(13_595.1 * 9.80665 / 1000.0)
    assert aq.absolute_pressure(1.0, "psi").base == pytest.approx(
        (0.453_592_37 * 9.806_65) / (0.0254**2)
    )
    assert aq.kinematic_viscosity(1.0e-6, "m²/s").base == pytest.approx(1.0e-6)
    assert aq.shear_rate(3.0, "s⁻¹").base == pytest.approx(3.0)
    assert aq.turbulent_kinetic_energy(2.0, "J/kg").base == pytest.approx(2.0)
    assert aq.kinematic_pressure(2.0, "J/kg").base == pytest.approx(2.0)
    assert aq.energy_density(4.0, "J/m³").base == pytest.approx(4.0)
    assert aq.volume_fraction(25.0, "%").base == pytest.approx(0.25)


def test_an_angle_is_dimensionless_without_being_a_bare_scalar() -> None:
    angle = aq.angle(math.pi, "rad")
    assert angle.is_dimensionless
    assert angle.dimension[1] == "angle"
    with pytest.raises(ValueError):
        angle + aq.dimensionless(1.0)


def test_degrees_convert_through_the_rust_scale() -> None:
    assert aq.angle(180.0, "deg").base == pytest.approx(math.pi)
    assert aq.angle(math.pi, "rad").in_unit("deg") == pytest.approx(180.0)


def test_scalar_multiplication_is_commutative() -> None:
    length = aq.length(3.0)
    assert (2.0 * length).base == (length * 2.0).base == 6.0
    assert (2.0 * length).quantity == "length"


def test_scaling_by_a_number_keeps_the_semantic_marker() -> None:
    # `Quantity<T, D> * T` is `Quantity<T, D>` in Aequitas: a stress scaled by
    # two is still a stress, so it still adds to one.
    stress = aq.stress(1.0)
    assert type(stress * 2.0) is aq.Stress
    assert type(2.0 * stress) is aq.Stress
    assert type(stress / 2.0) is aq.Stress
    assert (stress * 2.0 + stress).base == 3.0
    assert (aq.angle(1.0) * 2.0).dimension[1] == "angle"
    assert type(aq.thermodynamic_temperature(300.0) * 2.0) is aq.ThermodynamicTemperature


def test_a_dimensionless_quantity_is_not_a_bare_number() -> None:
    # A dimensionless quantity combines dimensions like any quantity does.
    assert type(aq.stress(1.0) * aq.dimensionless(2.0)) is aq.Pressure


def test_scalar_over_quantity_inverts_the_dimension() -> None:
    assert (1.0 / aq.time(4.0)).quantity == "frequency"
    assert (1.0 / aq.time(4.0)).base == 0.25


def test_roots_and_powers() -> None:
    assert (aq.length(2.0) ** 3).quantity == "volume"
    assert aq.area(9.0).sqrt().quantity == "length"
    assert aq.volume(-8.0).cbrt().base == -2.0
    with pytest.raises(ValueError, match="not a multiple of 2"):
        aq.length(4.0).sqrt()


def test_a_fractional_power_is_refused() -> None:
    with pytest.raises(ValueError, match="integer power"):
        aq.length(4.0) ** 0.5


def test_ordering_within_a_dimension_and_refusal_across_one() -> None:
    assert aq.length(1.0) < aq.length(2.0)
    assert aq.length(2.0) >= aq.length(2.0)
    with pytest.raises(ValueError):
        _ = aq.length(1.0) < aq.time(1.0)


def test_equality_is_total() -> None:
    assert aq.length(1.0) == aq.length(1.0)
    assert aq.length(1.0) != aq.time(1.0)
    assert aq.length(1.0) != "not a quantity"


def test_equal_quantities_hash_equally() -> None:
    assert hash(aq.length(1.5)) == hash(aq.length(1.5))
    assert len({aq.length(1.0), aq.length(1.0), aq.length(2.0)}) == 2


def test_division_by_zero_raises() -> None:
    with pytest.raises(ZeroDivisionError):
        aq.length(1.0) / aq.time(0.0)


def test_unknown_unit_names_the_known_ones() -> None:
    with pytest.raises(ValueError) as caught:
        aq.length(1.0, "furlong")
    assert "mm" in str(caught.value)


def test_a_unit_of_another_dimension_does_not_resolve() -> None:
    with pytest.raises(ValueError):
        aq.length(1.0, "Pa")


def test_shared_symbols_resolve_per_quantity() -> None:
    # `Pa` is registered for both, and resolves to a different dimension each
    # time -- the reason unit lookup is quantity-scoped.
    assert "Pa" in aq.unit_symbols("pressure")
    assert "Pa" in aq.unit_symbols("stress")
    assert aq.pressure(1.0, "Pa").dimension != aq.stress(1.0, "Pa").dimension


class ForeignQuantity:
    """An object from outside this package that satisfies the protocol."""

    def __init__(self, base: float, dimension: object) -> None:
        self.__aequitas_base__ = base
        self.__aequitas_dimension__ = dimension


def test_affine_temperatures_accept_foreign_protocol_operands() -> None:
    point = aq.thermodynamic_temperature(37.0, "degC")
    interval = aq.temperature_difference(2.0, "degC")
    foreign_point = ForeignQuantity(point.base - 10, point.dimension)
    foreign_interval = ForeignQuantity(interval.base, interval.dimension)
    difference = point - foreign_point
    assert isinstance(difference, aq.TemperatureDifference)
    assert difference.in_unit("degC") == pytest.approx(10)
    assert (point + foreign_interval).in_unit("degC") == pytest.approx(39)
    assert (interval + foreign_point).in_unit("degC") == pytest.approx(29)


class ForeignTimeWithFloat:
    """A protocol time that, like a pint quantity, also defines ``__float__``."""

    __aequitas_base__ = 4.0
    __aequitas_dimension__ = ((0, 0, 1, 0, 0, 0, 0), "base")

    def __float__(self) -> float:
        return 4.0


def test_a_protocol_quantity_with_float_keeps_its_dimension() -> None:
    # Read through ``__float__``, the time kept its magnitude and lost its
    # dimension, so these products came back lengths without an error.
    time = ForeignTimeWithFloat()
    assert (aq.length(2.0) * time).dimension[0] == (1, 0, 1, 0, 0, 0, 0)
    assert (time * aq.length(2.0)).dimension[0] == (1, 0, 1, 0, 0, 0, 0)
    speed = aq.length(2.0) / time
    assert speed.quantity == "velocity"
    assert speed.base == 0.5


def test_bare_numbers_are_still_dimensionless_scalars() -> None:
    radius = aq.length(2.0)
    assert (radius * 3).base == 6.0
    assert (radius * 1.5).quantity == "length"
    assert (3 * radius).base == 6.0
    assert (True * radius).base == 2.0


def test_a_foreign_object_participates_in_arithmetic() -> None:
    foreign = ForeignQuantity(2.0, ((0, 0, 1, 0, 0, 0, 0), "base"))
    speed = aq.length(8.0) / foreign
    assert speed.quantity == "velocity"
    assert speed.base == 4.0


def test_base_value_of_validates_the_dimension() -> None:
    foreign = ForeignQuantity(1500.0, ((1, 0, -1, 0, 0, 0, 0), "base"))
    assert aq.base_value_of(foreign, "velocity") == 1500.0
    with pytest.raises(ValueError, match="expected length"):
        aq.base_value_of(foreign, "length")


def test_base_value_of_accepts_a_native_quantity() -> None:
    assert aq.base_value_of(aq.length(2.5, "mm"), "length") == 0.0025


def test_a_non_conforming_object_is_a_type_error() -> None:
    with pytest.raises(TypeError, match="__aequitas_base__"):
        aq.base_value_of("not a quantity", "length")


def test_a_malformed_tag_is_rejected() -> None:
    with pytest.raises(ValueError):
        aq.base_value_of(ForeignQuantity(1.0, ((1, 0, 0), "base")), "length")
    with pytest.raises(ValueError):
        aq.base_value_of(
            ForeignQuantity(1.0, ((1, 0, 0, 0, 0, 0, 0), "vibes")), "length"
        )


def test_the_protocol_attributes_are_exported_under_their_own_names() -> None:
    assert aq.BASE_ATTR == "__aequitas_base__"
    assert aq.DIMENSION_ATTR == "__aequitas_dimension__"
    assert aq.PROTOCOL_VERSION == 1
    quantity = aq.length(1.0)
    assert getattr(quantity, aq.BASE_ATTR) == 1.0
    assert getattr(quantity, aq.DIMENSION_ATTR) == quantity.dimension


def test_dimension_of_matches_a_constructed_quantity() -> None:
    assert aq.dimension_of("velocity") == aq.velocity(1.0).dimension


def test_repr_and_str_are_informative() -> None:
    assert repr(aq.length(2.0)) == "Quantity(2, 'length')"
    assert str(aq.length(2.0)) == "2 m"
    assert "[stress]" in str(aq.stress(1.0, "Pa"))


def test_the_package_is_typed() -> None:
    import pyaequitas

    root = __import__("pathlib").Path(pyaequitas.__file__).parent
    assert (root / "py.typed").exists()
    assert (root / "__init__.pyi").exists()
    assert (root / "_pyaequitas.pyi").exists()


def test_celsius_is_affine_for_a_temperature_and_linear_for_a_difference() -> None:
    # The ice point is 273.15 K by the definition of the Celsius scale, and a
    # Celsius difference is a kelvin difference. One symbol, resolved per
    # quantity, must not mean one conversion.
    assert aq.thermodynamic_temperature(0.0, "degC").base == 273.15
    assert aq.temperature_difference(10.0, "degC").base == 10.0


def test_celsius_reads_back_through_in_unit() -> None:
    assert aq.thermodynamic_temperature(0.0, "degC").in_unit("degC") == 0.0
    # Near the offset the round trip cancels, so the bound is set by the
    # 273.15 K the terms carry rather than by the reading itself.
    value = aq.thermodynamic_temperature(37.0, "degC").in_unit("degC")
    assert abs(value - 37.0) <= 8 * math.ulp(273.15)


def test_the_celsius_and_fahrenheit_scales_cross_at_minus_forty() -> None:
    # An oracle independent of either offset: the two scales agree at -40.
    celsius = aq.thermodynamic_temperature(-40.0, "degC").base
    fahrenheit = aq.thermodynamic_temperature(-40.0, "degF").base
    assert abs(celsius - fahrenheit) <= 8 * math.ulp(273.15)


def test_power_nan_equality_reflected_ops_and_levels() -> None:
    import itertools

    with pytest.raises(ZeroDivisionError):
        _ = aq.length(0.0) ** -1

    assert (aq.dimensionless(1.0) ** 200).base == 1.0
    with pytest.raises(ValueError, match="out of range"):
        _ = aq.dimensionless(1.0) ** (10**20)

    nan_len = aq.length(math.nan)
    assert not (nan_len == aq.length(1.0))
    assert nan_len != aq.length(1.0)
    with pytest.raises(ValueError, match="NaN"):
        _ = nan_len < aq.length(1.0)

    foreign = ForeignQuantity(2.0, ((1, 0, 0, 0, 0, 0, 0), "base"))
    assert (foreign + aq.length(3.0)).base == 5.0
    assert (foreign - aq.length(0.5)).base == 1.5

    with pytest.raises(ValueError):
        _ = 1.0 / aq.index_position(0.0)

    class InfiniteTag:
        __aequitas_base__ = 1.0
        __aequitas_dimension__ = (itertools.repeat(0), "base")

    with pytest.raises(ValueError, match="more than 7"):
        aq.base_value_of(InfiniteTag(), "dimensionless")

    class BrokenProp:
        @property
        def __aequitas_base__(self) -> float:
            raise RuntimeError("boom")

        __aequitas_dimension__ = ((1, 0, 0, 0, 0, 0, 0), "base")

    with pytest.raises(RuntimeError, match="boom"):
        aq.base_value_of(BrokenProp(), "length")

    a1 = aq.AmplitudeLevel(1.0, "Np")
    a2 = aq.AmplitudeLevel(1.0, "Np")
    assert a1 == a2
    assert hash(a1) == hash(a2)
    assert "Np" in str(a1)
    assert "AmplitudeLevel" in repr(a1)

    p1 = aq.PowerLevel(10.0, "dB")
    p2 = aq.PowerLevel(1.0, "B")
    assert p1 == p2
    assert hash(p1) == hash(p2)
    assert aq.PowerLevel.from_ratio(foreign, aq.length(1.0)) == aq.PowerLevel.from_ratio(
        aq.length(2.0), aq.length(1.0)
    )
    with pytest.raises(ValueError, match="affine"):
        aq.PowerLevel.from_ratio(aq.position(2.0), aq.position(1.0))
    with pytest.raises(ValueError, match="affine"):
        aq.AmplitudeLevel.from_ratio(aq.index_position(2.0), aq.index_position(1.0))


def test_soundness_bounds_for_position_index_space_and_neg() -> None:
    offset = aq.index_offset(4.0)
    spacing = aq.grid_spacing(0.5, "m")
    for op in (
        lambda: offset**-1,
        lambda: offset**2,
        offset.sqrt,
        offset.cbrt,
        lambda: spacing**-1,
        lambda: spacing**2,
        spacing.sqrt,
        spacing.cbrt,
    ):
        with pytest.raises(ValueError):
            op()

    pos = aq.position(2.0, "m")
    for op in (
        lambda: pos * aq.dimensionless(2.0),
        lambda: pos * aq.length(2.0),
        lambda: pos / aq.time(2.0),
        lambda: 1.0 / pos,
        lambda: pos**2,
        pos.reciprocal,
        pos.sqrt,
        pos.cbrt,
    ):
        with pytest.raises(ValueError):
            op()

    for bad in (
        lambda: -aq.position(1.0),
        lambda: -aq.index_position(1.0),
        lambda: -aq.thermodynamic_temperature(300.0),
        lambda: -aq.absolute_pressure(101_325.0),
    ):
        with pytest.raises(ValueError, match="cannot negate"):
            bad()

    assert (-aq.length(1.0)).base == -1.0
    assert (-aq.temperature_difference(5.0)).base == -5.0
    assert (-aq.pressure_difference(5.0)).base == -5.0
    assert (-aq.index_offset(2.0)).base == -2.0


def test_index_algebra_levels_attenuation_and_constants() -> None:
    off = aq.index_offset(6.0)
    sp = aq.grid_spacing(0.5, "m")
    one = aq.dimensionless(2.0)

    ratio_off = off / aq.index_offset(3.0)
    assert type(ratio_off) is aq.Dimensionless and ratio_off.base == 2.0
    ratio_sp = sp / aq.grid_spacing(0.25, "m")
    assert type(ratio_sp) is aq.Dimensionless and ratio_sp.base == 2.0
    assert type(off * one) is aq.IndexOffset and (off * one).base == 12.0
    assert type(one * off) is aq.IndexOffset and (one * off).base == 12.0
    assert type(off / one) is aq.IndexOffset and (off / one).base == 3.0
    assert type(sp * one) is aq.GridSpacing and (sp * one).base == 1.0
    assert type(one * sp) is aq.GridSpacing and (one * sp).base == 1.0
    assert type(sp / one) is aq.GridSpacing and (sp / one).base == 0.25
    pixel_area = sp * sp
    assert type(pixel_area) is aq.Area and pixel_area.base == 0.25

    a1 = aq.AmplitudeLevel(1.0, "Np")
    a2 = aq.AmplitudeLevel(2.0, "Np")
    assert (a1 + a2).in_unit("Np") == pytest.approx(3.0)
    assert (a2 - a1).in_unit("Np") == pytest.approx(1.0)
    assert (-a1).in_unit("Np") == pytest.approx(-1.0)
    assert a1 < a2 and a2 >= a2
    with pytest.raises(ValueError, match="NaN"):
        _ = aq.AmplitudeLevel(math.nan, "Np") < a1

    p1 = aq.PowerLevel(10.0, "dB")
    p2 = aq.PowerLevel(3.0, "dB")
    assert (p1 + p2).in_unit("dB") == pytest.approx(13.0)
    assert (p1 - p2).in_unit("dB") == pytest.approx(7.0)
    assert (-p2).in_unit("dB") == pytest.approx(-3.0)
    assert p2 < p1 and p1 >= p1

    coeff = aq.AttenuationCoefficient.from_reciprocal_length(aq.reciprocal_length(0.5))
    assert coeff.in_unit("Np/m") == pytest.approx(0.5)
    assert (coeff + coeff).in_unit("Np/m") == pytest.approx(1.0)
    assert (-coeff).in_unit("Np/m") == pytest.approx(-0.5)
    assert coeff == aq.AttenuationCoefficient(0.5, "Np/m")
    assert hash(coeff) == hash(aq.AttenuationCoefficient(0.5, "Np/m"))
    with pytest.raises(ValueError):
        aq.AttenuationCoefficient.from_reciprocal_length(aq.length(1.0))

    s1 = aq.AttenuationSlope(0.5, "dB/(cm·MHz)")
    s2 = aq.AttenuationSlope(0.5, "dB/(cm*MHz)")
    assert s1 == s2 and hash(s1) == hash(s2)
    assert (s1 + s2).in_unit("dB/(cm·MHz)") == pytest.approx(1.0)
    assert (s1 - s2).in_unit("dB/(cm·MHz)") == pytest.approx(0.0)
    assert (-s1).in_unit("dB/(cm·MHz)") == pytest.approx(-0.5)
    assert s1 < (s1 + s2)

    assert type(aq.constants.SPEED_OF_LIGHT) is aq.Velocity
    assert aq.constants.SPEED_OF_LIGHT.base == 299_792_458.0
    assert type(aq.constants.BOLTZMANN_CONSTANT) is aq.HeatCapacity
    assert type(aq.constants.FINE_STRUCTURE_CONSTANT) is aq.Dimensionless
