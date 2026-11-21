"""Python environments for the Slay the Spire 2 simulator.

- `Sts2Sim`: the simulator itself, with typed actions and dict observations (no gym needed).
- `Sts2Env`: a Gymnasium environment on top of it, with tensor observations and one masked
  `Discrete` action; importing it needs `gymnasium`.
- `Sts2MultiAgentEnv`: co-op play as an RLlib `MultiAgentEnv`, one agent per player; importing
  it needs `ray[rllib]`.
"""

from sts2rl import rewards, scenarios
from sts2rl.sim import (
    CHARACTERS,
    Action,
    Confirm,
    Deselect,
    DiscardPotion,
    EndTurn,
    PlayCard,
    Select,
    Skip,
    Sts2Sim,
    Travel,
    UsePotion,
    layout,
    names,
)

__all__ = [
    "CHARACTERS",
    "Action",
    "Confirm",
    "Deselect",
    "DiscardPotion",
    "EndTurn",
    "PlayCard",
    "Select",
    "Skip",
    "Sts2Env",
    "Sts2MultiAgentEnv",
    "Sts2Sim",
    "Travel",
    "UsePotion",
    "layout",
    "names",
    "rewards",
    "scenarios",
]


def __getattr__(name):
    # Lazy so that the simulator is usable without gymnasium installed.
    if name == "Sts2Env":
        from sts2rl.gym_env import Sts2Env

        return Sts2Env
    if name == "Sts2MultiAgentEnv":
        from sts2rl.ma_env import Sts2MultiAgentEnv

        return Sts2MultiAgentEnv
    raise AttributeError(name)
