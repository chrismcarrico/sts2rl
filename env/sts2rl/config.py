"""Validation of the environments' config values."""

from __future__ import annotations

from sts2rl.sim import CHARACTERS


def character_names(value, what: str, allow_empty: bool = False) -> tuple:
    """A list of character names (a single name is not a list)."""
    if isinstance(value, str) or not hasattr(value, "__iter__"):
        raise ValueError(f"{what}: a list of character names, not {value!r}")
    names = tuple(value)
    if not names and not allow_empty:
        raise ValueError(f"{what}: give at least one character name")
    unknown = [c for c in names if c not in CHARACTERS]
    if unknown:
        raise ValueError(f"{what}: unknown characters {unknown}; known: {list(CHARACTERS)}")
    return names


def ascension_range(value) -> tuple[int, int]:
    """An int or `(low, high)` within 0..=10."""
    low, high = (value, value) if isinstance(value, int) else tuple(value)
    if not (isinstance(low, int) and isinstance(high, int) and 0 <= low <= high <= 10):
        raise ValueError(f"ascension: an int or (low, high) with 0 <= low <= high <= 10, not {value!r}")
    return low, high
