"""Reward functions for `Sts2Env`.

A reward function takes a `StepInfo` and returns a float. Set `needs_events = True` on it to
get the simulator's event log for the step (slower: the log is off otherwise).
"""

from __future__ import annotations

from dataclasses import dataclass
from typing import Callable, Optional


@dataclass
class StepInfo:
    #: `Sts2Sim.stats()` before and after the step: floor, act, hp, max_hp, gold, deck, relics,
    #: in_combat, enemy_hp, victory.
    before: dict
    after: dict
    terminated: bool
    truncated: bool
    #: Whether the finished game was won (`None` until it is over).
    victory: Optional[bool]
    #: The event log of the step, if the reward function asked for it.
    events: Optional[list] = None


RewardFn = Callable[[StepInfo], float]


def sparse(info: StepInfo) -> float:
    """+1 for a win, -1 for a loss, at the end; 0 otherwise (also when cut off by `max_steps`)."""
    if not info.terminated:
        return 0.0
    return 1.0 if info.victory else -1.0


def floor_progress(per_floor: float = 0.02, win: float = 1.0) -> RewardFn:
    """`per_floor` for every floor climbed, plus `win` for winning the run."""

    def reward(info: StepInfo) -> float:
        r = per_floor * (info.after["floor"] - info.before["floor"])
        if info.terminated and info.victory:
            r += win
        return r

    return reward


def hp_delta(scale: float = 0.01, win: float = 1.0, loss: float = -1.0) -> RewardFn:
    """Combat shaping: damage dealt minus damage taken (times `scale`), plus the outcome."""

    def reward(info: StepInfo) -> float:
        r = 0.0
        if info.before["in_combat"] and info.after["in_combat"]:
            dealt = info.before["enemy_hp"] - info.after["enemy_hp"]
            taken = info.before["hp"] - info.after["hp"]
            r += scale * (dealt - taken)
        if info.terminated:
            r += win if info.victory else loss
        return r

    return reward
