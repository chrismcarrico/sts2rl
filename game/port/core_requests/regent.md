# Core requests: regent

Each blocked file carries `// BLOCKED(core): <id>` at the missing spot.

## 1. `card-result-pile-override` — blocks `ParticleWall` (card)

C#: `protected override PileType GetResultPileTypeForCardPlay()` — `ParticleWall` returns `PileType.Hand`
whenever the base implementation returns `PileType.Discard` (so the card comes back to the hand after
being played, unless it would exhaust or is a dupe).

The engine computes the default in `card::result_pile_type_for_card_play` (private, no per-class hook)
before `Hook.ModifyCardPlayResultPileTypeAndPosition` runs. Implementing it as that hook on the card
itself would run it in listener order instead of first, so it was not used.

Wanted, on `CardBehavior`:

```rust
/// `GetResultPileTypeForCardPlay()` override; `base` is the default (None / Exhaust / Discard).
fn result_pile_type_for_card_play(&self, g: &Game, me: CardUid, base: PileType) -> PileType { base }
```

called at the end of `card::result_pile_type_for_card_play`. `ParticleWall` then returns
`if base != PileType::Discard { base } else { PileType::Hand }`.

Current behaviour: the block is gained; the card is discarded like any other skill.

## 2. `player-cmd-end-turn` — blocks `VoidForm` (card)

C#: `PlayerCmd.EndTurn(Owner, canBackOut: false)` as the last statement of `OnPlay`. It does not end the
turn on the spot: `CombatManager.SetReadyToEndTurn` marks the player ready and the end-of-turn flow
starts once the current card play (including `AfterCardPlayed*` hooks and the move to the result
pile) has finished.

The engine only has `combat::end_player_turn(cx)`, which runs phase one, phase two, the enemy turn and
the next turn start synchronously; calling it from inside `on_play` would run all of that while the
card is still in the Play pile.

Wanted:

```rust
/// `PlayerCmd.EndTurn(player, canBackOut)`: ends the player's turn once the current root (card play,
/// potion use) has finished.
pub fn end_turn(cx: &mut Cx);   // in cmd/player.rs, e.g. sets `combat.end_turn_requested = true`
```

with the play-card / use-potion roots calling `combat::end_player_turn` afterwards when the flag is
set (and still in progress). Other cards use the same call (search the C# for `PlayerCmd.EndTurn`).

Current behaviour: `VoidForm` applies `VoidFormPower` and the turn continues. Because the power marks
itself as "all free plays used" when applied, nothing is free during that turn, so the only difference
is that the player may keep playing cards at full price.

## Not blocking, but worth knowing

- `SovereignBlade` (package `cards-shared`) is still a stub, so `ForgeCmd::forge` creates the blade but
  `on_forged` does nothing. The regent tests therefore assert that a Forge happened (a blade appears)
  and the card's `Forge` var, not the blade's damage. Once the blade is ported the forge amounts
  (`BeatIntoShape`'s computed amount in particular) deserve an end-to-end assertion.
- `card.VisualCardPool.IsColorless` (`HeirloomHammer`): there is no `VisualCardPool` in the tables.
  `helpers_regent::is_visually_colorless` hard-codes the ten cards that override it
  (Rebound, RipAndTear, Entrench, HelloWorld, Outmaneuver, Distraction, Caltrops, DualWield, Clash, Stack)
  and treats the Colorless, Event and Token pools as colorless. A `visual_pool` column on `CardDef`
  plus `CardPoolId::is_colorless()` would be cleaner.
