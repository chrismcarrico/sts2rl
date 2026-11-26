"""An optional agent-layer guard against open-then-back-out loops.

On a room screen (shop, rest site, rewards, ...) some options open a selection that can be backed
out of (card removal, Smith, a card reward, a potion reward with a full belt): open, back out,
open, back out, ... is a legal and endless sequence that changes nothing. With the guard on, once a
player has opened such a selection and come back to the room screen with nothing changed, the
option that opened it is masked out for that player.

A ban lasts only while nothing changes: it is dropped when the player leaves the room screen, or
when anything about the player or the screen changes (gold, HP, deck, relics, potions, the
screen's options). After a change the option may do something new (a freed belt slot lets a
potion reward be taken directly), and a loop that needs a change between opens is bounded anyway.

Options are identified by what they are (kind, card, relic, potion, amount, rest option, key) and,
among identical ones (two unopened card packs), by their order. The game itself is unchanged; the
guard only narrows what an agent is offered.
"""

from __future__ import annotations

import json
from typing import Optional

import numpy as np

from sts2rl.sim import Select, Sts2Sim

#: Choice kinds that are room screens (the others are selections opened from them or from effects).
ROOM_SCREENS = frozenset({"Shop", "RestSite", "Rewards", "Treasure", "Event"})


def _frozen(value) -> str:
    """A hashable, order-stable form of an observation value."""
    return json.dumps(value, sort_keys=True, default=str)


def _option_keys(choice: dict) -> list[tuple]:
    """Each option's identity: what it is, plus its rank among options that look the same."""
    seen: dict[str, int] = {}
    out = []
    for o in choice["options"]:
        card = o.get("card")
        what = _frozen([o.get("kind"), card["uid"] if card else None, o.get("relic"), o.get("potion"), o.get("amount"), o.get("rest"), o.get("key")])
        n = seen.get(what, 0)
        seen[what] = n + 1
        out.append((what, n))
    return out


def _state(obs: dict) -> str:
    """What the player has: a ban lasts only while this and the screen stay the same."""
    g = obs["global"]
    return _frozen([g["gold"], g["hp"], g["max_hp"], g["deck_count"], g["potion_slots"], obs["potions"], obs["relics"], [(c.get("uid"), c.get("upgrade")) for c in obs["cards"]]])


class ReopenGuard:
    def __init__(self) -> None:
        self.reset()

    def reset(self) -> None:
        self._banned: dict[int, set[tuple]] = {}
        # The room screen kind and (player state, option keys) the bans were made against.
        self._room: dict[int, Optional[str]] = {}
        self._basis: dict[int, Optional[tuple]] = {}
        # (the opener's key, the room screen's (state, keys) when it was opened)
        self._opened: dict[int, Optional[tuple]] = {}

    @staticmethod
    def _look(sim: Sts2Sim, player: int):
        obs = sim.observation(player)
        choice = obs.get("choice")
        kind = choice["kind"] if choice else None
        if kind in ROOM_SCREENS:
            keys = _option_keys(choice)
            return kind, keys, (_state(obs), tuple(keys))
        return kind, None, None

    def step(self, sim: Sts2Sim, player: int, index: int) -> None:
        """Takes `player`'s action `index`, updating the bookkeeping."""
        self._track(sim, player, lambda: sim.action_of_index(index, player), lambda: sim.step_index(index, player))

    def step_action(self, sim: Sts2Sim, player: int, action) -> None:
        """Takes `player`'s `action` (one of `sim.legal_actions(player)`), updating the bookkeeping."""
        self._track(sim, player, lambda: action, lambda: sim.step(action, player))

    @staticmethod
    def _idle(sim: Sts2Sim) -> bool:
        """No room screen is up: not a choice, or one in combat (cheap; no observation)."""
        return sim.context != "Choice" or sim.stats()["in_combat"]

    def _track(self, sim: Sts2Sim, player: int, action_of, take) -> None:
        if self._room.get(player) is None and self._idle(sim):
            # Neither on a room screen nor in a selection opened from one: nothing to track.
            take()
            return
        kb, keys_b, basis_b = self._look(sim, player)
        action = action_of()
        take()
        kn, _, basis_n = self._look(sim, player)
        if kb in ROOM_SCREENS:
            if kn is not None and kn not in ROOM_SCREENS:
                # An option of the room screen opened a selection.
                if self._room.get(player) != kb:
                    self._clear(player)
                self._room[player] = kb
                opener = keys_b[action.idx] if isinstance(action, Select) and action.idx < len(keys_b) else None
                self._opened[player] = (opener, basis_b) if opener is not None else None
            elif kn != kb:
                self._clear(player)
        elif self._room.get(player) is not None:
            if kn is not None and kn == self._room.get(player):
                opened = self._opened.get(player)
                self._opened[player] = None
                # Back on the room screen: the opener is banned if nothing changed.
                if opened is not None and basis_n == opened[1]:
                    if self._basis.get(player) != basis_n:
                        self._banned.pop(player, None)
                    self._banned.setdefault(player, set()).add(opened[0])
                    self._basis[player] = basis_n
            elif kn is None or kn in ROOM_SCREENS:
                self._clear(player)

    def _clear(self, player: int) -> None:
        self._banned.pop(player, None)
        self._opened[player] = None
        self._room[player] = None
        self._basis[player] = None

    def _banned_indices(self, sim: Sts2Sim, player: int) -> list[int]:
        if not self._banned.get(player):
            return []
        kind, keys, basis = self._look(sim, player)
        if kind != self._room.get(player) or basis != self._basis.get(player):
            # Something changed since the bans were made: they no longer apply.
            return []
        banned = self._banned[player]
        out = []
        for i, k in enumerate(keys):
            if k in banned:
                a = sim.index_of_action(Select(i), player)
                if a is not None:
                    out.append(a)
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
