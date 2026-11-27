"""The simulator with typed actions: the surface for scripted agents, search and debugging."""

from __future__ import annotations

import secrets
from dataclasses import dataclass
from typing import Any, Mapping, Optional, Sequence, Union

from sts2rl import _native

#: The playable characters.
CHARACTERS = ("Ironclad", "Silent", "Defect", "Necrobinder", "Regent")


@dataclass(frozen=True)
class PlayCard:
    """Play the card at position `hand` of the hand, at creature `target` if it needs one."""

    hand: int
    target: Optional[int] = None


@dataclass(frozen=True)
class UsePotion:
    slot: int
    target: Optional[int] = None


@dataclass(frozen=True)
class DiscardPotion:
    slot: int


@dataclass(frozen=True)
class EndTurn:
    pass


@dataclass(frozen=True)
class Select:
    """Pick option `idx` of the pending choice."""

    idx: int


@dataclass(frozen=True)
class Deselect:
    """Take back pick `idx` of a multi-pick choice that is not confirmed yet."""

    idx: int


@dataclass(frozen=True)
class Confirm:
    """Finish a choice that allows a variable number of picks."""


@dataclass(frozen=True)
class Skip:
    """Decline a skippable choice (also: leave the shop, proceed from rewards)."""


@dataclass(frozen=True)
class Travel:
    col: int
    row: int


Action = Union[PlayCard, UsePotion, DiscardPotion, EndTurn, Select, Deselect, Confirm, Skip, Travel]

_TO_NATIVE = {
    PlayCard: lambda a: ("play_card", a.hand, a.target),
    UsePotion: lambda a: ("use_potion", a.slot, a.target),
    DiscardPotion: lambda a: ("discard_potion", a.slot, None),
    EndTurn: lambda a: ("end_turn", None, None),
    Select: lambda a: ("select", a.idx, None),
    Deselect: lambda a: ("deselect", a.idx, None),
    Confirm: lambda a: ("confirm", None, None),
    Skip: lambda a: ("skip", None, None),
    Travel: lambda a: ("travel", a.col, a.row),
}
_FROM_NATIVE = {
    "play_card": lambda a, b: PlayCard(a, b),
    "use_potion": lambda a, b: UsePotion(a, b),
    "discard_potion": lambda a, b: DiscardPotion(a),
    "end_turn": lambda a, b: EndTurn(),
    "select": lambda a, b: Select(a),
    "deselect": lambda a, b: Deselect(a),
    "confirm": lambda a, b: Confirm(),
    "skip": lambda a, b: Skip(),
    "travel": lambda a, b: Travel(a, b),
}


def _action(t) -> Action:
    return _FROM_NATIVE[t[0]](t[1], t[2])


def layout() -> dict:
    """The tensor groups and the action numbering (see `Sts2Sim.encode`)."""
    return _native.layout()


def names(kind: str) -> list[str]:
    """Class names of one kind of content in id order: tensor id `i + 1` is `names(kind)[i]`."""
    return _native.names(kind)


def random_seed() -> str:
    return secrets.token_hex(8).upper()


class Sts2Sim:
    """One game: a full run (`mode="run"`) or a single fight (`mode="combat"`), for one player or
    a co-op party of 2 to 4 (`reset(characters=[...])`).

    The game is deterministic: the same seed and actions give the same game. State is cheap to
    copy (`clone`), so this is also the object to search over.

    Co-op: `acting_players()` are the players the game waits on (the chooser of a pending choice;
    on the map and in a combat's play phase, every living player who can still act). Methods that
    concern one player take `player=` (a slot, 0-based); it defaults to the first acting player,
    which is the only player in single player.
    """

    def __init__(self, native: Optional[_native.Sim] = None, mode: str = "run"):
        self._sim = native
        self.mode = mode

    # ---- starting a game

    def reset(
        self,
        seed: Optional[str] = None,
        character: str = "Ironclad",
        ascension: int = 0,
        mode: str = "run",
        scenario: Optional[Mapping[str, Any]] = None,
        characters: Optional[Sequence[str]] = None,
    ) -> "Sts2Sim":
        """Starts a new game and returns `self`.

        `characters` (2 to 4 names) starts a co-op game with one player per character, in slot
        order; `character` is then ignored.

        In combat mode, `scenario` describes the fight: `encounter` (a name) or `monsters`
        (names, optionally with `layout` and `slots`), plus any of `character`, `ascension`,
        `deck` (`[(card, upgrade)]`), `relics`, `potions`, `hp`, `max_hp`, `gold`, `act`, `floor`.
        A co-op fight takes the characters' own decks, relics and potions (`act` and `floor` apply).
        """
        seed = seed or random_seed()
        if characters is not None and not 1 <= len(characters) <= 4:
            raise ValueError(f"characters: 1 to 4 names, got {len(characters)}")
        if characters is not None and len(characters) > 1:
            if mode == "run":
                if scenario is not None:
                    raise ValueError("a scenario is for mode='combat'")
                self._sim = _native.Sim.new_coop_run(seed, list(characters), ascension)
            elif mode == "combat":
                if scenario is None:
                    raise ValueError("mode='combat' needs a scenario")
                s = dict(scenario)
                fight = {k: s.pop(k) for k in ("encounter", "monsters", "layout", "slots") if k in s}
                unsupported = set(s) - {"ascension", "act", "floor"}
                if unsupported:
                    raise ValueError(f"a co-op scenario takes the characters' own setup; not supported: {sorted(unsupported)}")
                self._sim = _native.Sim.sandbox_coop(seed, list(characters), s.get("ascension", ascension), s.get("act", 0), s.get("floor", 1))
                self._sim.start_combat(**fight)
            else:
                raise ValueError(f"mode is 'run' or 'combat', not {mode!r}")
            self.mode = mode
            return self
        if characters is not None:
            character = characters[0]
        if mode == "run":
            if scenario is not None:
                raise ValueError("a scenario is for mode='combat'")
            self._sim = _native.Sim.new_run(seed, character, ascension)
        elif mode == "combat":
            if scenario is None:
                raise ValueError("mode='combat' needs a scenario")
            s = dict(scenario)
            fight = {k: s.pop(k) for k in ("encounter", "monsters", "layout", "slots") if k in s}
            s.setdefault("character", character)
            s.setdefault("ascension", ascension)
            if "deck" in s and s["deck"] is not None:
                s["deck"] = [(c, 0) if isinstance(c, str) else tuple(c) for c in s["deck"]]
            self._sim = _native.Sim.sandbox(seed, **s)
            self._sim.start_combat(**fight)
        else:
            raise ValueError(f"mode is 'run' or 'combat', not {mode!r}")
        self.mode = mode
        return self

    @property
    def native(self) -> _native.Sim:
        if self._sim is None:
            raise RuntimeError("call reset() first")
        return self._sim

    # ---- playing

    @property
    def players(self) -> int:
        """The number of players."""
        return self.native.players()

    def acting_players(self) -> list[int]:
        """The players the game waits on, in slot order (empty once nothing can be done)."""
        return self.native.acting_players()

    def _player(self, player: Optional[int]) -> Optional[int]:
        if player is not None and not 0 <= player < self.native.players():
            raise ValueError(f"no player {player} (the game has {self.native.players()})")
        return player

    def legal_actions(self, player: Optional[int] = None) -> list[Action]:
        return [_action(t) for t in self.native.legal_actions(self._player(player))]

    def step(self, action: Action, player: Optional[int] = None) -> None:
        """Takes `player`'s `action`, which must be one of `legal_actions(player)`."""
        self.native.step(_TO_NATIVE[type(action)](action), self._player(player))

    @property
    def context(self) -> str:
        """What the game waits for: `CombatPlay`, `Choice`, `Map`, or one of the finished
        states `CombatOver`, `GameOver`, `RunOver`."""
        return self.native.context()

    @property
    def done(self) -> bool:
        return self.native.done()

    @property
    def victory(self) -> Optional[bool]:
        """Whether the finished game was won; `None` while it is going on."""
        return self.native.victory()

    def observation(self, player: Optional[int] = None) -> dict:
        """The game as `player` sees it, as nested dicts (hidden information left out; a
        teammate's pending choice is not shown)."""
        return self.native.observe(self._player(player))

    def stats(self, player: Optional[int] = None) -> dict:
        """A few numbers (floor, `player`'s hp, gold, ..., the party's `team_hp`) without
        building a whole observation."""
        return self.native.stats(self._player(player))

    def raw_state(self) -> dict:
        """The complete state, including what a player cannot see (draw order, RNG, ...)."""
        return self.native.raw_state()

    # ---- events

    @property
    def log_enabled(self) -> bool:
        return self.native.log_enabled

    @log_enabled.setter
    def log_enabled(self, on: bool) -> None:
        self.native.log_enabled = on

    def events(self) -> list:
        """What happened since the last call (set `log_enabled` first)."""
        return self.native.drain_events()

    # ---- numbered actions and tensors (what `Sts2Env` uses)

    def legal_action_indices(self, player: Optional[int] = None) -> list[int]:
        return self.native.legal_action_indices(self._player(player))

    def action_mask(self, player: Optional[int] = None):
        return self.native.action_mask(self._player(player))

    def step_index(self, index: int, player: Optional[int] = None) -> None:
        self.native.step_index(index, self._player(player))

    def action_of_index(self, index: int, player: Optional[int] = None) -> Optional[Action]:
        t = self.native.action_of_index(index, self._player(player))
        return None if t is None else _action(t)

    def index_of_action(self, action: Action, player: Optional[int] = None) -> Optional[int]:
        return self.native.index_of_action(_TO_NATIVE[type(action)](action), self._player(player))

    def encode(self, player: Optional[int] = None) -> tuple[dict, int]:
        """`player`'s observation as arrays (see `layout()`), and how many entities did not fit."""
        return self.native.encode(self._player(player))

    # ---- copies

    def clone(self) -> "Sts2Sim":
        return Sts2Sim(self.native.clone(), self.mode)

    def state_hash(self) -> int:
        return self.native.state_hash()

    def to_bytes(self) -> bytes:
        return self.native.to_bytes()

    @classmethod
    def from_bytes(cls, data: bytes, mode: str = "run") -> "Sts2Sim":
        return cls(_native.Sim.from_bytes(data), mode)

    def save(self, path) -> None:
        with open(path, "wb") as f:
            f.write(self.to_bytes())

    @classmethod
    def load(cls, path, mode: str = "run") -> "Sts2Sim":
        with open(path, "rb") as f:
            return cls.from_bytes(f.read(), mode)

    def __getstate__(self):
        return {"mode": self.mode, "data": None if self._sim is None else self._sim.to_bytes()}

    def __setstate__(self, state):
        self.mode = state["mode"]
        self._sim = None if state["data"] is None else _native.Sim.from_bytes(state["data"])
