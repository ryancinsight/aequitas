"""Python regression tests for boundary validation and comparisons."""

from __future__ import annotations

import pytest

import pyaequitas as aq


def test_pow_rejects_bool_exponents() -> None:
    metre = aq.length(2.0)
    with pytest.raises(ValueError, match="integer power"):
        _ = metre**True
    with pytest.raises(ValueError, match="integer power"):
        _ = metre**False


def test_richcmp_propagates_malformed_protocol_and_getter_errors() -> None:
    class Malformed:
        __aequitas_base__ = 1.0
        __aequitas_dimension__ = ((1, 0, 0), "base")

    class Raising:
        @property
        def __aequitas_base__(self) -> float:
            raise RuntimeError("getter boom")

        __aequitas_dimension__ = ((1, 0, 0, 0, 0, 0, 0), "base")

    metre = aq.length(1.0)
    with pytest.raises(ValueError, match="exactly 7"):
        _ = metre == Malformed()
    with pytest.raises(RuntimeError, match="getter boom"):
        _ = metre == Raising()
    assert (metre == "not a quantity") is False


def test_dishonest_len_and_bool_exponents_rejected() -> None:
    class Dishonest:
        def __len__(self) -> int:
            return 7

        def __iter__(self):
            return iter((1, 0, 0, 0, 0, 0, 0, 1))

    class OverlongForeign:
        __aequitas_base__ = 1.0
        __aequitas_dimension__ = (Dishonest(), "base")

    class BoolForeign:
        __aequitas_base__ = 1.0
        __aequitas_dimension__ = ((True, False, 0, 0, 0, 0, 0), "base")

    with pytest.raises(ValueError, match="more than 7"):
        aq.base_value_of(OverlongForeign(), "length")
    with pytest.raises(ValueError, match="must be"):
        aq.base_value_of(BoolForeign(), "length")
