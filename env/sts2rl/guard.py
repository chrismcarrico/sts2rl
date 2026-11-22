"""An optional agent-layer guard against open-then-cancel loops.

On a room screen (shop, rest site, rewards, ...) some options open a selection that can be backed
out of (card removal, Smith, a card reward, a potion reward with a full belt): open, back out,
open, back out, ... is a legal and endless sequence that changes nothing. With the guard on, once a
player has opened such a selection and come back to the room screen with nothing changed, the
option that opened it is masked out for that player until they leave the room screen.

Options are tracked by what they are (kind, card, relic, potion, amount, ...), not by their
position, so the ban follows its option when the list changes (an item bought, a reward claimed).
An opener whose selection did change something (a card removed, a relic taken without its card) is
not banned. The game itself is unchanged; the guard only narrows what an agent is offered.
"""

from __future__ import annotations

from typing import Optional

import numpy as np

from sts2rl.sim import Select, Sts2Sim

#: Choice kinds that are room screens (the others are selections opened from them or from effects).
ROOM_SCREENS = frozenset({"Shop", "RestSite", "Rewards", "Treasure", "Event"})


def _choice(sim: Sts2Sim, player: int) -> Optional[dict]:
    return sim.observation(player).get("choice")


def _key(option: dict) -> tuple:
    """What an option is, independent of its position."""
    card = option.get("card")
    return (
        option.get("kind"),
        card["uid"] if card else None,
        option.get("relic"),
        option.get("potion"),
        option.get("amount"),
        option.get("rest"),
        option.get("key"),
    )


def _keys(choice: Optional[dict]) -> Optional[list]:
    return [_key(o) for o in choice["options"]] if choice else None


class ReopenGuard:
    def __init__(self) -> None:
        self.reset()

    def reset(self) -> None:
        self._banned: dict[int, set[tuple]] = {}
        self._room: dict[int, Optional[str]] = {}
        # (the opener's key, the room screen's option keys when it was opened)
        self._opened: dict[int, Optional[tuple[tuple, list]]] = {}

    def step(self, sim: Sts2Sim, player: int, index: int) -> None:
        """Takes `player`'s action `index`, updating the bookkeeping."""
        before = _choice(sim, player)
        action = sim.action_of_index(index, player)
        sim.step_index(index, player)
        now = _choice(sim, player)
        kb, kn = (before or {}).get("kind"), (now or {}).get("kind")
        if kb in ROOM_SCREENS:
            if kn is not None and kn not in ROOM_SCREENS:
                # An option of the room screen opened a selection.
                if self._room.get(player) != kb:
                    self._clear(player)
                self._room[player] = kb
                opener = _key(before["options"][action.idx]) if isinstance(action, Select) and action.idx < len(before["options"]) else None
                self._opened[player] = (opener, _keys(before)) if opener is not None else None
            elif kn != kb:
                self._clear(player)
        elif self._opened.get(player) is not None or self._room.get(player) is not None:
            if kn is not None and kn == self._room.get(player):
                opened = self._opened.get(player)
                # Back on the room screen: the opener is banned if nothing changed.
                if opened is not None and _keys(now) == opened[1]:
                    self._banned.setdefault(player, set()).add(opened[0])
                self._opened[player] = None
            elif kn is None or kn in ROOM_SCREENS:
                self._clear(player)

    def _clear(self, player: int) -> None:
        self._banned.pop(player, None)
        self._opened[player] = None
        self._room[player] = None

    def _banned_indices(self, sim: Sts2Sim, player: int) -> list[int]:
        banned = self._banned.get(player)
        if not banned:
            return []
        choice = _choice(sim, player)
        if not choice or choice["kind"] != self._room.get(player):
            return []
        out = []
        for i, o in enumerate(choice["options"]):
            if _key(o) in banned:
                k = sim.index_of_action(Select(i), player)
                if k is not None:
                    out.append(k)
        return out

    def mask(self, sim: Sts2Sim, player: int, mask: np.ndarray) -> np.ndarray:
        """`mask` with the banned options of `player` removed (never all of them)."""
        idx = self._banned_indices(sim, player)
        if not idx:
            return mask
        out = mask.copy()
        out[idx] = 0
        return out if out.any() else mask

    def legal(self, sim: Sts2Sim, player: int) -> list[int]:
        """`player`'s legal action indices, without the banned ones (never none of them)."""
        legal = sim.legal_action_indices(player)
        idx = set(self._banned_indices(sim, player))
        out = [i for i in legal if i not in idx]
        return out if out else legal

    def allowed(self, sim: Sts2Sim, player: int, index: int) -> bool:
        return index in self.legal(sim, player) or index not in sim.legal_action_indices(player)
