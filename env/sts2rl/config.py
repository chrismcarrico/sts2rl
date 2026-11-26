"""Validation of the environments' config values."""

from __future__ import annotations

import numbers

import numpy as np

from sts2rl.sim import CHARACTERS


def _int(value) -> bool:
    """An integer (numpy integers included), not a bool."""
    return isinstance(value, numbers.Integral) and not isinstance(value, bool)


def character_names(value, what: str) -> tuple:
    """A non-empty list or tuple of known character names."""
    if not isinstance(value, (list, tuple)):
        raise ValueError(f"{what}: a list of character names, not {value!r}")
    names = tuple(value)
    if not names:
        raise ValueError(f"{what}: give at least one character name")
    unknown = [c for c in names if c not in CHARACTERS]
    if unknown:
        raise ValueError(f"{what}: unknown characters {unknown}; known: {list(CHARACTERS)}")
    return names


def ascension_range(value) -> tuple[int, int]:
    """An int or `(low, high)` within 0..=10."""
    if _int(value):
        low = high = value
    elif isinstance(value, (list, tuple)) and len(value) == 2 and all(_int(v) for v in value):
        low, high = value
    else:
        raise ValueError(f"ascension: an int or (low, high) of ints, not {value!r}")
    low, high = int(low), int(high)
    if not 0 <= low <= high <= 10:
        raise ValueError(f"ascension: 0 <= low <= high <= 10, not {value!r}")
    return low, high


def positive_int(value, what: str) -> int:
    if not _int(value) or value < 1:
        raise ValueError(f"{what}: a positive int, not {value!r}")
    return int(value)


def flag(value, what: str) -> bool:
    if not isinstance(value, (bool, np.bool_)):
        raise ValueError(f"{what}: True or False, not {value!r}")
    return bool(value)


def known_keys(config: dict, allowed, what: str) -> None:
    """Rejects keys the environment does not read (a misspelled key would be silently ignored)."""
    unknown = sorted(str(k) for k in config if k not in allowed)
    if unknown:
        raise ValueError(f"{what}: unknown config keys {unknown}; known: {sorted(allowed)}")


def reward_function(value):
    if not callable(value):
        raise ValueError(f"reward_fn: a function of a `rewards.StepInfo`, not {value!r}")
    return value


def scenario_spec(value):
    """A dict, or a function of a numpy generator returning one (or None)."""
    if value is not None and not isinstance(value, dict) and not callable(value):
        raise ValueError(f"scenario: a dict or a function returning one, not {value!r}")
    return value
