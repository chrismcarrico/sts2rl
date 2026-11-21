"""An optional agent-layer guard against open-then-cancel loops.

On a room screen (shop, rest site, ...) some options open a selection that can be cancelled
(card removal, Smith): open, cancel, open, cancel, ... is a legal and endless sequence that changes
nothing. With the guard on, once a player has opened such a selection and cancelled it, the option
that opened it is masked out for that player until they leave the room screen. The game itself is
unchanged; the guard only narrows what an agent is offered.
"""

from __future__ import annotations

from typing import Optional

import numpy as np

from sts2rl.sim import Skip, Sts2Sim

#: Choice kinds that are room screens (the others are selections opened from them or from effects).
ROOM_SCREENS = frozenset({"Shop", "RestSite", "Rewards", "Treasure", "Event", "CardReward"})


def _kind(sim: Sts2Sim, player: int) -> Optional[str]:
    choice = sim.observation(player).get("choice")
    return choice["kind"] if choice else None


class ReopenGuard:
    def __init__(self) -> None:
        self.reset()

    def reset(self) -> None:
        self._banned: dict[int, set[int]] = {}
        self._room: dict[int, Optional[str]] = {}
        self._opener: dict[int, Optional[int]] = {}

    def step(self, sim: Sts2Sim, player: int, index: int) -> None:
        """Takes `player`'s action `index`, updating the bookkeeping."""
        before = _kind(sim, player)
        is_skip = isinstance(sim.action_of_index(index, player), Skip)
        sim.step_index(index, player)
        now = _kind(sim, player)
        if before in ROOM_SCREENS:
            if now is not None and now not in ROOM_SCREENS:
                # An option of the room screen opened a selection.
                self._room[player] = before
                self._opener[player] = index
            elif now != before:
                self._clear(player)
        elif self._opener.get(player) is not None:
            if now == self._room.get(player):
                # Back on the room screen: the opener is banned if the selection was cancelled.
                if is_skip:
                    self._banned.setdefault(player, set()).add(self._opener[player])
                self._opener[player] = None
            elif now is None or now in ROOM_SCREENS:
                self._clear(player)

    def _clear(self, player: int) -> None:
        self._banned.pop(player, None)
        self._opener[player] = None
        self._room[player] = None

    def mask(self, player: int, mask: np.ndarray) -> np.ndarray:
        """`mask` with the banned options of `player` removed (never all of them)."""
        banned = self._banned.get(player)
        if not banned:
            return mask
        out = mask.copy()
        for i in banned:
            out[i] = 0
        return out if out.any() else mask

    def allowed(self, player: int, index: int) -> bool:
        return index not in self._banned.get(player, ())
