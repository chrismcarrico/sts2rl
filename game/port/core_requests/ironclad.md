# Core requests: ironclad

Most important first. Each blocked file carries `// BLOCKED(core): <id>` at the missing spot.

## 1. `power-increment-self-damage` — blocks `CrimsonMantle`, `Inferno` (cards)

C#: `(await PowerCmd.Apply<CrimsonMantlePower>(...))?.IncrementSelfDamage();` and the same for `InfernoPower`.
`IncrementSelfDamage()` is `DynamicVars["SelfDamage"].BaseValue++` on the power *instance*.

Two things are missing:
- per-instance power dynamic vars (the engine only has canonical `cx.power_var(id, key)`), and
- a way for a card to call a method of a power class (content crates do not depend on each other).

Both powers are ported and read the instance value from `data[0]` (`SELF_DAMAGE`, canonical base 0 added on top),
so the smallest fix is in `sts2_core::shared`:

```rust
/// `CrimsonMantlePower.IncrementSelfDamage()` / `InfernoPower.IncrementSelfDamage()`
pub const SELF_DAMAGE: usize = 0;
pub fn increment_self_damage(g: &mut Game, p: PowerRef) { g.power_mut(p).data[SELF_DAMAGE] += 1; }
```

The cards then become `if let Some(p) = PowerCmd::apply(..)? { shared::...::increment_self_damage(cx.g, p) }`.
A more general fix is `PowerInst.vars` (like `CardInst.vars`) plus `cx.power_mut(p).add_var(Var::SelfDamage, 1)`.
Until then both cards apply their power with a self-damage of 0.

## 2. `power-keyed-card-map` — blocks `RupturePower`

C#: `Data.playedCards : Dictionary<CardModel, int>`; one entry per card play in flight
(`BeforeCardPlayed` adds `card -> 0`, `AfterDamageReceived` accumulates `Amount` on `cardSource`'s entry,
`AfterCardPlayed` removes the entry and applies the accumulated Strength). Plays nest through auto-play
(Havoc, Cascade, Hellraiser, Stampede), so the map is unbounded; `data: [i32; 4]` + one `card` cannot hold it.

Wanted: a small ordered map on `PowerInst`, e.g. `pub cards: SmallVec<[(CardUid, i32); 2]>`
(cloned with the instance; insertion order preserved so nothing depends on hash order).
Note for whoever finishes it: `Dictionary.Add` throws on a duplicate key, and `AfterCardPlayed` applies
Strength even when the accumulated value is 0.

Current behaviour: Strength is applied immediately on every qualifying HP loss (as if the map were empty).

## 3. `block-gained-entry-card-play` — blocks `UnmovablePower`

C#: `BlockGainedEntry.CardPlay` (the entry stores the `CardPlay`, not the card) and Unmovable filters
`e.CardPlay != cardPlay` by reference. `HistoryKind::BlockGained` only has `card: Option<CardUid>`.

Wanted: `HistoryKind::BlockGained { .., play: Option<CardPlay> }` filled by `CreatureCmd::gain_block`
(it already has `play`). `CardPlay` is `Copy + Eq` and `(card, play_index)` identifies a play within a
card's series, but two separate plays of the same card in one turn compare equal by value, so identity
may need a per-play serial number.

Current behaviour: compares the card only, which is wrong for the second play of a replayed card and
for a second play of the same card instance in one turn.

## 4. `hp-display-is-infinite` — blocks `HellraiserPower`

C#: `Owner.CombatState.HittableEnemies.All(c => c.HpDisplay.IsInfinite())` (caps auto-plays at 9 per turn
against infinite-HP enemies). The engine has no `Creature.HpDisplay`.

Wanted: `g.hp_display_is_infinite(c: CreatureId) -> bool` (`HpDisplay` is 1 or 2), table-driven per monster
if it is a static override. Current behaviour: treated as "never infinite" (also for an empty enemy list,
where C# `All` is true).

## 5. `card-decimal-state` — blocks `Thrash`

C#: `private decimal _extraDamage` accumulates the result of `Hook.ModifyDamage`, which can be fractional
(Weak gives x0.75). `CardInst.state` is `[i32; 4]`.

Wanted: a `Dec` slot on `CardInst` (copied on clone like the other fields), e.g. `state_dec: [Dec; 1]`.
Current behaviour: `OnPlay` is complete except that `ExtraDamage` is not recorded, so `AfterDowngraded`
(re-adds `ExtraDamage` to `Damage`) is not ported.
(`Rampage._extraDamageFromPlays` is also a decimal but only ever holds whole numbers, so it uses an `i32` slot.)

## 6. `potion-on-use-ref` — blocks `Ashwater`

C#: `CardSelectCmd.FromHand(..., source: this)` inside `OnUse`. `PotionBehavior::on_use(cx, id, target)`
gets no handle, and the potion has already left its slot, so `ModelRef::Potion(PotionRef)` cannot be built.

Wanted: `fn on_use(&self, cx: &mut Cx, me: PotionRef, id: PotionId, target: Option<CreatureId>) -> R`.
Current behaviour: uses the placeholder `PotionRef(u16::MAX)` as the choice source (affects only the
request's `source` field / fingerprint).

## Not blocking (worked with public pieces; a named helper would be safer)

- `CardModel.GeneratePlayCount(combatState, target)` — `DrumOfBattle` composes it from
  `card::enchanted_replay_count` + `hook::modify_card_play_count` + `hook::after_modifying_card_play_count`.
  Wanted: `card::generate_play_count(cx, card, target) -> R<i32>` (also used by `on_play_wrapper`).
- `PlayerCombatState.AllCards` — `PerfectedStrike` and `SoldiersStew` iterate `ALL_PILES` by hand.
  Wanted: `g.all_pile_cards() -> Vec<CardUid>`. (`Combat::all_cards` is a different list and an easy mistake.)
- `DamageVar.Props` of a relic/power var — `CharonsAshes`, `CrimsonMantlePower`, `InfernoPower` search
  `X.def().vars` by hand. Wanted: `g.relic_var_def(id, key) -> &VarDef`, `g.power_var_def(id, key)`.
