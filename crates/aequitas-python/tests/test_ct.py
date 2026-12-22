"""Non-SI coordinates delegate arithmetic and validity to the Rust provider."""

import math

import pyaequitas as aq
import pytest


def test_coordinates_and_intervals() -> None:
    air = aq.StandardHu(-1000.0)
    water = aq.StandardHu(0.0)
    interval = water.difference(air)
    assert type(interval) is aq.HuDifference
    assert interval.hu == 1000.0
    assert air.translate(interval).hu == 0.0
    assert air.to_shifted().number == 0.0
    assert water.to_shifted().number == 1000.0
    assert aq.ShiftedCtNumber(2500.0).to_standard().hu == 1500.0
    ratio = interval.ratio(aq.HuDifference(2000.0))
    assert type(ratio) is aq.Dimensionless
    assert ratio.base == 0.5


@pytest.mark.parametrize("value", [math.nan, math.inf, -math.inf])
def test_nonfinite_coordinates_rejected(value: float) -> None:
    for constructor in (aq.StandardHu, aq.HuDifference, aq.ShiftedCtNumber):
        with pytest.raises(ValueError):
            constructor(value)


def test_invalid_arithmetic_rejected() -> None:
    with pytest.raises(ValueError):
        aq.HuDifference(1.0).ratio(aq.HuDifference(0.0))
    with pytest.raises(ValueError):
        aq.StandardHu(1e308).translate(aq.HuDifference(1e308))
    with pytest.raises(TypeError):
        aq.StandardHu(1.0).difference(aq.ShiftedCtNumber(1.0))  # type: ignore[arg-type]


def test_ct_dunders_and_interval_arithmetic() -> None:
    a = aq.StandardHu(100.0)
    b = aq.StandardHu(100.0)
    c = aq.StandardHu(200.0)
    assert a == b
    assert a != c
    assert a < c
    assert hash(a) == hash(b)
    assert "100" in repr(a)
    assert "HU" in str(a)

    d1 = aq.HuDifference(50.0)
    d2 = aq.HuDifference(25.0)
    assert (d1 + d2) == aq.HuDifference(75.0)
    assert (d1 - d2) == aq.HuDifference(25.0)
    assert (-d2) == aq.HuDifference(-25.0)
    assert (d2 * 2.0) == d1
    assert (2.0 * d2) == d1
    assert aq.ShiftedCtNumber(1000.0) == aq.ShiftedCtNumber(1000.0)
    assert aq.ShiftedCtNumber(1000.0) < aq.ShiftedCtNumber(1200.0)
    assert hash(aq.ShiftedCtNumber(1000.0)) == hash(aq.ShiftedCtNumber(1000.0))
