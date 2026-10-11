# Core requests: cards-shared

Two files are blocked (`mad_science.rs`, `spoils_map.rs`); each carries `// BLOCKED(core): <id>` at the
missing spot. Requests 4-9 block nothing: the behaviour was composed from public engine pieces inside
the package and would be safer as a named engine member.

## 1. `card-dynamic-type` — blocks `MadScience` (card)

C#: `public override CardType Type => TinkerTimeType;` (a `[SavedProperty]` the `TinkerTime` event sets to
Attack, Skill or Power; `CardType.None` on a card the event has not configured).

`CardInst::ty()` reads `def().ty` (Attack for Mad Science) and has no per-class hook, so the engine and
every other class (`CuriousPower`, `CalamityPower`, `NostalgiaPower`, `Clash`, `HiddenGem`, the result
pile of a Power, card-type filters, ...) see an Attack whatever the card was configured as.

Wanted, on `CardBehavior`, with `CardInst::ty()` (or a `card::ty(g, c)` the engine and content use
instead) routed through it:

```rust
/// `Type` when the class overrides it dynamically.
fn card_type(&self, g: &Game, me: CardUid) -> CardType { g.card(me).def().ty }
```

Current behaviour: everything else is live. The type is in `state[mad_science::TINKER_TIME_TYPE]`
(`CardType` discriminant) and the rider in `state[mad_science::TINKER_TIME_RIDER]`
(`TinkerTime.RiderEffect` discriminant, constants `RIDER_*`); `OnPlay`, `TargetType` and `GainsBlock`
follow them. A Skill/Power Mad Science is still an Attack to the rest of the engine (a Power one is
discarded after play instead of leaving combat). The events package must write the two slots when it
ports `TinkerTime`.

## 2. `spoils-act-map` — blocks `SpoilsMap` (card)

C#: `ModifyGeneratedMap` returns `new SpoilsActMap(runState)` (`MegaCrit.Sts2.Core.Map/SpoilsActMap.cs`,
~500 lines: an hourglass map with its own `Rng(seed, "spoils_map")`, a treasure row at `rows - 7`,
its own point-type restrictions, then `MapPathPruning.PruneAndRepair`).

`sts2_core::map` only has `generate_standard`. Wanted:

```rust
// sts2_core::map
/// `new SpoilsActMap(runState)`
pub fn generate_spoils(seed: u32, params: &MapParams) -> ActMap;
```

The card's `modify_generated_map` would then do `cx.run_mut().map = Some(map::generate_spoils(..))`
(it needs whatever `run::generate_map` uses to build `MapParams`; a `run::map_params(g)` would do).

Current behaviour: the standard map is kept. `ModifyGeneratedMapLate`, `AfterMapGenerated` and
`BeforeCardRemoved` are live: the first Treasure point of the map (grid order) is remembered in the
card's state and gets the `SpoilsMap` quest marker (`MapPoint::quests`), which is cleared again when
the card is removed in its act.

## 3. `spoils-quest-complete` — blocks `SpoilsMap` (card)

C#: `OneOffSynchronizer.TryHandleSpoilsMap(player)` (called from `DoTreasureRoomRewards`): if the current
map point has a `SpoilsMap` quest, every `SpoilsMap` in the deck runs `OnQuestComplete()`
(`PlayerCmd.GainGold(600)`, `PlayerCmd.CompleteQuest(this)`, `CardPileCmd.RemoveFromDeck(this)`).

The engine's `run::treasure_extra_gold` is an empty stub and core cannot call into a content crate.
The body is ported as `sts2_content_cards_shared::spoils_map::on_quest_complete(cx, card) -> R<i32>`
(tested directly). Wanted:

```rust
// CardBehavior
/// Quest cards: `OnQuestComplete()`; returns the gold given.
fn on_quest_complete(&self, cx: &mut Cx, me: CardUid) -> R<i32> { Ok(0) }
```

and `run::treasure_extra_gold` implementing `TryHandleSpoilsMap` (current point has
`quests.contains(&CardId::SpoilsMap)` -> snapshot of the deck's `SpoilsMap`s -> `on_quest_complete` each).
`PlayerCmd.CompleteQuest` (map-point history) is dropped.

## 4. `ichoosable-on-chosen` — `KnowledgeDemon.IChoosable.OnChosen()`

Implemented by `Disintegration`, `MindRot`, `Sloth`, `WasteAway` (cards of this package) and called by
the `KnowledgeDemon` monster (another package, another crate). Each is one
`PowerCmd.Apply<XPower>(ctx, Owner.Creature, DynamicVars["XPower"], Owner.Creature, this)`.
Ported as a free `pub fn on_chosen(cx, me) -> R` in each card's file (tested), which the monsters crate
cannot call. Wanted: `fn on_chosen(&self, cx: &mut Cx, me: CardUid) -> R { Ok(()) }` on `CardBehavior`.
Until then the monster has to repeat the one-line apply.

## 5. `static-card-factories` — `Soul.CreateInHand(owner, amount, combatState)` / `Soul.Create(...)`

Static factories on a card class of this package, used only by Necrobinder content. Same situation as
`Shiv.CreateInHand` (`port/core_requests/silent.md`, `shiv-create-in-hand`): nothing in this package
calls them, so they are not ported here. Wanted next to the Shiv helper:

```rust
// sts2_core::shared
/// `Soul.Create(owner, amount, combatState)`
pub fn create_souls(g: &mut Game, amount: i32) -> Vec<CardUid>;
/// `Soul.CreateInHand(owner, amount, combatState)`: `Create` + `AddGeneratedCardsToCombat(souls, Hand, owner)`.
pub fn create_souls_in_hand(cx: &mut Cx, amount: i32) -> R<Vec<CardUid>>;
```

Note that `Soul.CreateInHand` has no `count == 0` / `IsOverOrEnding` guards, unlike the Shiv one.

## 6. `power-decimal-slot` — `ToricToughnessPower.SetBlock(decimal block)`

The `ToricToughness` card stores the block it actually gained (the `decimal` returned by
`CreatureCmd.GainBlock`, e.g. 3.75 under Frail) in the power's `Block` var. `PowerInst` has only `i32`
slots, so the value is kept in `data[0]` in 1/10000ths (`toric_toughness_power::BLOCK_X10000`); values
with more than four decimals would be truncated. Wanted: a `dec: Dec` slot on `PowerInst`, like
`CardInst::dec_state`.

## 7. `transform-to-random` — `CardCmd.TransformToRandom(card, rng)`

Used by `EntropyPower` (and by several events/relics of other packages). Composed there from
`hook::is_ending`, `run::with_rng(.., |g, r| CardFactory::create_random_card_for_transform(g, card, true, r))`
and `CardCmd::transform`. Wanted: `pub fn transform_to_random(cx: &mut Cx, original: CardUid, rng: RngSel) -> R<Option<AddResult>>`
in `cmd::card`.

## 8. `take-random` / `power-type-for-amount` / `attack-context`

- `IEnumerableExtensions.TakeRandom(count, rng)` (`Anointed`): written out as `rng.shuffle(&mut v); v.truncate(count)`.
  A `Rng::take_random` would keep the "shuffle everything, then take" rule in one place.
- `PowerModel.TypeForCurrentAmount` / `GetTypeForAmount(amount)` (`Rend`): written out in `rend.rs`
  from `PowerDef::{stack, allow_negative}` and `PowerBehavior::power_type`. Wanted:
  `pub fn type_for_current_amount(g: &Game, p: PowerRef) -> PowerType` in `cmd::power`, plus an
  `is_temporary` flag (`ITemporaryPower`; today `def().base != PowerBase::None`).
- `AttackCommand.CreateContextAsync` / `AttackContext.AddHit` / disposal (`Omnislice`): composed exactly as
  `EchoingSlash` does; see `port/core_requests/silent.md` (`attack-context`).

## 9. `unlock-state-character-pools` — `Owner.UnlockState.CharacterCardPools`

Used by `Splash`. There is no unlock state, so the card hard-codes `ModelDb.AllCharacters` order
(Ironclad, Silent, Regent, Necrobinder, Defect) and treats every character as unlocked. Wanted:
`CardFactory::character_card_pools(g: &Game) -> Vec<CardPoolId>`.
