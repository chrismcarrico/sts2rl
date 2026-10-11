# Notes: defect

124 files ported in this pass (88 cards, 20 powers, 8 relics, 3 potions, 5 orbs): 123 done, 1 blocked
(see `port/core_requests/defect.md`). Tests: `crates/sts2/tests/pkg_defect.rs`.

## Blocked (partial behaviour is live; `ported()` still returns false)

| File | Missing | What it does meanwhile |
|---|---|---|
| `genetic_algorithm.rs` (card) | table base of `BlockVar(CurrentBlock)` is 0, C# is 1 | a never-played copy grants 0 block; growth, deck copy and downgrade are exact |

## Where per-instance state lives

- `DarkOrb._evokeVal` and `GlassOrb._passiveVal`: `OrbInst::value` (`initial_value` 6 / 4).
- `Claw._extraDamageFromClawPlays`: `CardInst::dec_state`. `GeneticAlgorithm.IncreasedBlock`: `state[0]`
  (`CurrentBlock` is always `1 + IncreasedBlock` and is only mirrored in the Block var).
- `FeralPower.Data.zeroCostAttacksPlayed`: `data[0]`. `StormPower` / `SubroutinePower`
  `Data.amountsForPlayedCards`: `PowerInst::cards`.
- `Metronome._orbsChanneled`: `state[0]`.

## Dropped (presentation)

- `EchoFormPower.AfterModifyingCardPlayCount`, `GoldPlatedCables.AfterModifyingOrbPassiveTriggerCount`: only `Flash()`.
- `EmotionChip.AfterDamageReceived` / `AfterCombatEnd`: only `Status = RelicStatus...` and `Flash()`.
- `Metronome._isActivating`, `DoActivateVisuals`, `UpdateDisplay`: flash/status timing. `display_amount` returns the
  counter while the combat is in progress and fewer than `OrbCount` orbs were channeled (the C# also shows it during
  the one-second activation animation).
- `Hyperbeam` / `SweepingBeam` `.BeforeDamage(...)`, `MeteorStrike`'s missile, `Overclock`'s fire: VFX only.
- `OrbModel.Trigger()`, the orb SFX, `OrbEvokeType`, `ShouldGlowGold` (`GoForTheEyes`), `FeralPower`'s
  `InvokeDisplayAmountChanged` (its `DisplayAmount` is ported).

## Decisions and places I was unsure

- **`player == Owner.Player` / `orb.Owner == Owner.Player` in powers** (`FocusPower`, `CreativeAiPower`,
  `LightningRodPower`, `LoopPower`, `MachineLearningPower`, `SpinnerPower`, `StormPower`, `SubroutinePower`,
  `ThunderPower`): ported as `creature(me.owner).is_player`; `card.Owner.Creature == Owner` as
  `player_creature() == me.owner` (same convention as the Ironclad package). `ConsumingShadowPower`, `CoolantPower`
  and `HailstormPower` dereference `Owner.Player` without a check in C# (a monster owning them would throw); the
  port just reads the player's queue.
- **Orb triggers on an orb that is no longer queued.** `OrbQueue.BeforeTurnEnd/AfterTurnStart` iterate a snapshot
  and call `orb.BeforeTurnEndOrbTrigger` on every snapshotted orb, and `OrbCmd.Passive` works on any orb object.
  Here `passive` needs the instance for its value, so it is a no-op when the orb has left the queue. I found no
  way for an orb to leave the queue between the snapshot and its trigger short of the player dying (which ends the
  loop anyway), but it is a structural difference.
- **`GoldPlatedCables`**: `orb != Orbs[0]` throws in C# on an empty queue; the port answers "not the first orb".
- **`Darkness`**: the C# `Where` is lazy over the live queue while the passives run; ported as an index loop over
  the live queue (`// LAZY:`). Dark passives never change the queue, so a snapshot would behave the same.
- **`EmotionChip`** iterates the live `Orbs` list the same way.
- **`Scrape`**: the `Where` over the drawn cards is evaluated inside `CardCmd.Discard`, i.e. immediately; ported
  eagerly (`// LAZY:` comment at the spot).
- **`Uproar`**: the first `StableShuffle` always runs (also on an empty candidate list, which draws nothing); the
  second only when there is no playable Attack. Two `Stream::Shuffle` uses, as in C#.
- **`PowerCell`**: `.StableShuffle(...).Take(n)` ported as shuffle then `truncate`.
- **`AllForOne.Filter`**: `(uint)(type - 1) <= 2u` read as Attack, Skill or Power (`CardType` 1..3).
- **`HelixDrill`**: `card.Pile == null` ported as `pile == PileType::None`; `e.Actor.Player == card.Owner` as
  `actor == player creature`.
- **`Metronome`**: `CreatureCmd.Damage(ctx, targets, DynamicVars.Damage, dealer)` ported with the var's base value and
  `ValueProp.Unpowered` (the var's props), no card source.
- **`EnergySurge`, `Ignition`**: multiplayer-only; ported literally for the single player (cheap) and covered by one
  test through `auto_play`, plus one asserting they are not in the unlocked pool.
- **`Buffer`, `ChargeBattery`, `Scavenge`** apply `BufferPower` / `EnergyNextTurnPower`, which belong to another
  package and are still stubs there; the tests only assert the amount applied.
- **`StormPower` / `SubroutinePower`**: `Dictionary.Add` would throw on a duplicate key; the engine calls
  `BeforeCardPlayed`/`AfterCardPlayed` in pairs per play, so the port just pushes.

## C# behaviour that looks odd and is preserved

- `DarkOrb.EvokeVal` is the stored value: Focus only changes how fast it grows, never the evoke itself.
- `GlassOrb`: the stored passive value floors at 0, but Focus is added on top afterwards, so with positive Focus a
  "spent" Glass orb keeps dealing damage. `Passive` ignores its `target` argument.
- `LightningOrb` with an explicit target (Tesla Coil) still does nothing if no opponent is hittable, and does not
  check that the given target is alive or hittable.
- `BulkUp` removes the last slot together with its orb, without evoking it.
- `Dualcast`, `Quadcast`, `MultiCast`, `Shatter` evoke with `dequeue: false` first: `AfterOrbEvoked` (Thunder) fires
  for every evoke.
- `Voltaic` counts every Lightning channeled this combat, including ones channeled by the Voltaic plays before it.
- `EchoFormPower` counts first-in-series plays this turn, so an Echo Form played as the first card of a turn does
  not double anything that turn. `Ftl` counts *finished* plays, so its own replay counts itself.
- `FeralPower` tests `resources.EnergyValue > 0` of the play (not the card's printed cost); I did not test discounted or X-cost attacks.
- `StormPower` / `SubroutinePower` record their amount at `BeforeCardPlayed`: a second Storm triggers the first
  with its old amount, and the power does not trigger on the card that created it.
- `Chill` channels one Frost per *hittable* enemy. `Hyperbeam` loses 3 Focus even when upgraded.
- `GeneticAlgorithm`'s `IncreasedBlock` is added to both the combat card and its deck copy.

## Engine observations (`sts2-core` vs C#)

- `cmd/creature.rs` (player death): C# calls `OrbQueue.Clear()`, which also sets `Capacity = 0`; the engine only
  clears `orbs` and leaves `orb_capacity`. Harmless unless something reads the capacity of a dead player.
- `gen/cards.rs`: `GeneticAlgorithm`'s Block base (see the core request).
- Otherwise `orbs.rs` matched `OrbCmd`/`OrbQueue` line for line where I compared it: slot cap of 10, `Channel`'s
  auto-slot for characters without orb slots, evoke-first-when-full, `TryEnqueue`, history entry before
  `AfterOrbChanneled`, `Evoke`'s `IsOverOrEnding` and empty-queue guards, `AfterOrbEvoked` only while the player is
  in combat, the per-orb `ModifyOrbPassiveTriggerCount` + `AfterModifying...` pair, and the call sites
  (`DoTurnEnd` before turn-end-in-hand effects; after `Hook.AfterSideTurnStart` on the player side).

## Brief gaps

- No orb section: `OrbCmd::{channel, evoke_next, evoke_last, passive, add_slots, remove_slots, get_random_orb}`,
  `hook::modify_orb_value`, `OrbInst::value` / `initial_value`, `cx.orb(..)` / `cx.orb_mut(..)` and
  `cx.combat().orbs` / `.orb_capacity` had to be read from `orbs.rs` / `registry.rs`.
- `CardEnergyCost.GetWithModifiers(CostModifiers.Local)` -> `card::cost_with_modifiers(g, c, true, false)`,
  `CostsX` -> `cx.card(c).cost.costs_x`, `EnergyCost.SetThisCombat(0)` -> `cost.set_this_combat(0, false)` are not
  in the mapping table.
- `Monster.IntendsToAttack` -> `monster::intends_to_attack(g, c)`; `CardCmd.Discard(ctx, cards)` ->
  `CardCmd::discard_many`; `CardPileCmd.Shuffle` -> `CardPileCmd::shuffle(cx)`; `PlayerCombatState.TurnNumber` ->
  `cx.combat().turn_number`; `HappenedLastPlayerTurn` -> `entry.happened_last_player_turn(g)`.
- `RelicBehavior::display_amount` returning `Option` (ShowCounter + DisplayAmount in one) is not described.
