"""Fights for combat mode. A scenario sampler is called with a `numpy.random.Generator` and
returns the keyword arguments of one fight (see `Sts2Sim.reset`)."""

from __future__ import annotations

from typing import Any, Callable, Mapping, Sequence

from sts2rl import _native
from sts2rl.sim import CHARACTERS

Scenario = Mapping[str, Any]
ScenarioFn = Callable[[Any], Scenario]


def fixed(**scenario) -> ScenarioFn:
    """Always the same fight (the seed still varies)."""
    return lambda rng: dict(scenario)


def starter_vs_act_encounters(act: int = 0, rooms: Sequence[str] = ("Monster",), characters: Sequence[str] = CHARACTERS, ascension: int = 0) -> ScenarioFn:
    """A random character with its starting deck and relics against a random encounter of `act`
    (0-based, in the game's act order) from the given room types (`Monster`, `Elite`, `Boss`)."""
    encounters = [e for room in rooms for e in _native.act_encounters(act, room)]
    if not encounters:
        raise ValueError(f"act {act} has no encounters of {rooms}")

    def sample(rng) -> Scenario:
        return {
            "character": characters[int(rng.integers(len(characters)))],
            "ascension": ascension,
            "encounter": encounters[int(rng.integers(len(encounters)))],
            "act": act,
        }

    return sample
