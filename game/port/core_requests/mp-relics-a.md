# Core requests: mp-relics-a (multiplayer pass of `relics-combat` and `relics-run`)

## 1. Card pools honouring `RunState.CardMultiplayerConstraint`

`factory::unlocked_cards(pool)` (and so `factory::character_cards(g, p)` and
`CardCreationOptions::possible_cards()`) always drops `MpConstraint::MultiplayerOnly` cards, which is
`GetUnlockedCards(unlockState, CardMultiplayerConstraint)` for a single-player run only. In a
multiplayer run the C# keeps the MultiplayerOnly cards (and drops SingleplayerOnly ones, if any).

Needed: a game-aware variant, e.g. `factory::unlocked_cards_for(g, pool)`, applying the run's
constraint (`g.is_multiplayer()`), used by `character_cards` and `possible_cards` as well.

Users in these packages: `Toolbox` (`// MP-APPROX:` on the colorless pool), `VexingPuzzlebox`
(through `character_cards`), `LastingCandy` (through `possible_cards`). Single-player results do not
change.
