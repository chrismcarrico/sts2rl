# Review: package `defect`

Scope: all 127 files returned by `portlib.package_files('defect')` (88 cards, 23 powers, 8 relics, 5 orbs,
3 potions) plus the four empty `helpers_defect.rs`. Each Rust body was compared statement by statement with the C#
header above it. Static numbers (cost, type, rarity, target, keywords, tags, vars, upgrade deltas, relic / potion /
power vars) were compared with `gen/cards.rs`, `gen/` relic / potion / power rows for every class.
Engine code read for this review: `sts2-core/src/orbs.rs` (against `OrbCmd.cs`, `OrbQueue.cs`, `OrbModel.cs`),
`shared/temporary.rs` (against `TemporaryFocusPower.cs`), `card.rs` cost functions and upgrade/downgrade/clone,
`vars.rs::calculate` (against `CalculatedVar.Calculate`), `cmd/card_select.rs::from_combat_pile`,
`cmd/card_pile.rs::{add_many, stable_shuffle_cards}`, `cmd/power.rs` (BeforeApplied/AfterApplied call sites),
`query.rs` history predicates, and the orb call sites in `combat.rs` (against `CombatManager`).
No test was run (nothing needed a behavioural confirmation).

## Findings

No HIGH or MEDIUM finding. I found no class in this package whose port differs from the C# in a reachable
situation.

### LOW-1 (CERTAIN, structural, unreachable today) — orb passives are a no-op once the orb has left the queue

- Files: `crates/sts2-core/src/orbs.rs` `passive()` (`if let Some(id) = cx.orb(orb)...`) and every orb's
  `passive` (`let Some(orb) = cx.orb(me).cloned() else { return Ok(()) }`) in
  `crates/sts2-content-misc/src/orbs/{dark,frost,glass,lightning,plasma}_orb.rs`.
- C#: `OrbQueue.BeforeTurnEnd/AfterTurnStart` iterate `Orbs.ToList()` and call
  `orb.BeforeTurnEndOrbTrigger` on every snapshotted orb; `OrbCmd.Passive(ctx, orb, target)` and
  `TeslaCoil`'s `Orbs.OfType<LightningOrb>().ToList()` likewise act on the orb object whether or not it is still
  queued.
- Rust: the trigger does nothing if the orb uid is no longer in `combat.orbs`.
- Situation needed: an orb is evoked / removed between the snapshot and its own trigger (e.g. a passive's damage
  causing a channel-into-full-queue or a `RemoveSlots`). I checked every C# caller of `OrbCmd.Channel`,
  `EvokeNext/EvokeLast` and `RemoveSlots` (cards' `OnPlay`, `CrackedCore`, `SymbioticVirus`, `InfusedCore`,
  `LightningRodPower`, `SpinnerPower`, `StormPower`, `TrashToTreasurePower`, `ConsumingShadowPower`): none can run
  inside an orb passive, so C# would fire the passive of a de-queued orb only in a situation that cannot occur
  with the current content. No behavioural difference today.

### LOW-2 (CERTAIN, engine, harmless) — player death does not zero the orb capacity

- C#: `OrbQueue.Clear()` (called on player death) sets `Capacity = 0` as well as clearing the orbs.
- Rust (`cmd/creature.rs`, noted by the porter): only `orbs` is cleared, `orb_capacity` is kept.
- Only observable if something channels for / reads the capacity of a dead player; combat is over at that point
  in single player. Listed for completeness.

### Documentation only — stale porter note

`port/notes/defect.md` and `port/core_requests/defect.md` still list `GeneticAlgorithm` as blocked (table Block
base 0). The table row now has `Var::Block` base `1` and the file is `PORT-STATUS: done` with no `fn ported`
override; the port matches the C# (`_currentBlock = 1`, `CurrentBlock = 1 + IncreasedBlock`, deck-version
write-through, `AfterDowngraded` -> `UpdateBlock`). Nothing to fix in code.

## Files reviewed with no finding

Cards (`crates/sts2-content-cards-defect/src/`): adaptive_strike, all_for_one, ball_lightning, barrage, beam_cell,
biased_cognition, boost_away, boot_sequence, buffer, bulk_up, capacitor, chaos, charge_battery, chill, claw,
cold_snap, compact, compile_driver, consuming_shadow, coolant, coolheaded, creative_ai, darkness, defend_defect,
defragment, double_energy, dualcast, echo_form, energy_surge (multiplayer only), feral, fight_through,
flak_cannon, focused_strike, ftl, fusion, genetic_algorithm, glacier, glasswork, go_for_the_eyes, gunk_up,
hailstorm, helix_drill, hologram, hotfix, hyperbeam, ice_lance, ignition (multiplayer only), iteration, leap,
lightning_rod, loop_, machine_learning, meteor_strike, modded, momentum_strike, multi_cast, null, overclock,
quadcast, rainbow, reboot, refract, rocket_punch, scavenge, scrape, shadow_shield, shatter, signal_boost, skim,
smokestack, spinner, storm, strike_defect, subroutine, sunder, supercritical, sweeping_beam, synchronize,
synthesis, tempest, tesla_coil, thunder, trash_to_treasure, turbo, uproar, voltaic, white_noise, zap.

Powers (`crates/sts2-content-powers/src/`): biased_cognition_power, consuming_shadow_power, coolant_power,
creative_ai_power, echo_form_power, feral_power, focus_power, focused_strike_power, free_power_power,
hailstorm_power, hotfix_power, iteration_power, lightning_rod_power, loop_power, machine_learning_power,
signal_boost_power, smokestack_power, spinner_power, storm_power, subroutine_power, synchronize_power,
thunder_power, trash_to_treasure_power.

Relics (`crates/sts2-content-relics/src/`): cracked_core, data_disk, emotion_chip, gold_plated_cables, metronome,
power_cell, runic_capacitor, symbiotic_virus.

Orbs / potions (`crates/sts2-content-misc/src/`): orbs/dark_orb, orbs/frost_orb, orbs/glass_orb,
orbs/lightning_orb, orbs/plasma_orb (LOW-1 applies structurally to all five), potions/essence_of_darkness,
potions/focus_potion, potions/potion_of_capacity.

Things specifically checked and found correct:

- All hooks sit inside `hooks! { }`; `after_applied` / `display_amount` are (correctly) behaviour-trait methods.
  The only C# hook overrides without a Rust counterpart are flash/status-only
  (`EchoFormPower.AfterModifyingCardPlayCount`, `GoldPlatedCables.AfterModifyingOrbPassiveTriggerCount`,
  `EmotionChip.AfterDamageReceived/AfterCombatEnd`, `ShouldGlowGoldInternal`).
- RNG: `Chaos` / `TrashToTreasurePower` use `CombatOrbs` with one `NextItem` over the 5 valid orbs per channel,
  drawn before the channel; `LightningOrb` draws from `CombatTargets` only when no explicit target and only when
  at least one opponent is hittable; `Uproar` uses `Shuffle` (second shuffle only when the first list is empty);
  `PowerCell` uses `CombatCardSelection` (shuffle then take; `StableShuffle` is eager in C#, so the `Take` being
  lazy does not matter); `WhiteNoise` / `CreativeAiPower` use `CombatCardGeneration` with the Power filter applied
  to the character pool before `GetDistinctForCombat(…, 1, …)`.
- Orb values: Lightning 3/8, Frost 2/5, Dark passive 6 (Focus applied) / evoke = stored value (starts 6, no
  Focus), Glass stored 4, passive = Focus(stored), evoke = 2 x passive, stored value decremented (floor 0)
  before the damage, Plasma 1/2 without Focus. `FocusPower`: `max(value + amount, 0)`.
- Evoke order / dequeue flags: `Dualcast` (false, true), `Quadcast` and `MultiCast` (dequeue only on the last),
  `Shatter` (count snapshot after the attack; false then true per orb), `ConsumingShadowPower` (`EvokeLast`,
  `Amount` re-read each iteration, only if the queue was non-empty at entry).
- Loop bounds that the C# re-evaluates every iteration (`DynamicVars.Repeat.IntValue`, `Amount`) are re-read in
  the port; fixed counts (`for i < 2`, `for i < 3`, `WithHitCount(2)` in `Refract` / `Uproar`) are literals.
- Per-instance state: `Claw` (`dec_state`, added to every Claw in all five piles including the one in Play, and
  re-added in `after_downgraded`), `GeneticAlgorithm` (`state[0]`, deck-version write-through guarded by card id),
  `FeralPower` (`data[0]`, recomputed from history in `after_applied`, reset on the owner's side turn start),
  `StormPower` / `SubroutinePower` (amount captured at `BeforeCardPlayed`, removed at `AfterCardPlayed`),
  `Metronome` (`state[0]`, reset on combat-room entry and combat end, exact `==` comparison with `OrbCount`).
- Cost queries: `AllForOne` uses `CostModifiers.All`, `Scrape` / `PowerCell` use `CostModifiers.Local`, each with
  the C#'s `CostsX` clause; `HelixDrill` subtracts the `All` cost only while in the Play pile.
- Tables: every card's cost / X-cost / type / rarity / target / keywords / tags / vars / upgrade deltas matches
  its constructor, `CanonicalVars`, `CanonicalKeywords` and `OnUpgrade` (including upgrade-only behaviour kept in
  code: `Darkness` trigger count, `Spinner` extra Glass, `MultiCast` / `Tempest` +1, `Compact` upgraded Fuel,
  `TeslaCoil` second passive). Relic vars (CrackedCore Lightning 1, DataDisk Focus 1, Metronome 30 Unpowered /
  OrbCount 7, PowerCell Cards 2, RunicCapacitor Repeat 3, SymbioticVirus Dark 1), potion vars (FocusPotion 2,
  PotionOfCapacity Repeat 2) and `HailstormPower` FrostOrbs 1 match.
- `orbs.rs` vs `OrbCmd` / `OrbQueue`: cap 10, auto-slot for characters with 0 base slots, evoke-next when full,
  `TryEnqueue` capacity-0 early out, history entry before `AfterOrbChanneled`, `Evoke` guards, `AfterOrbEvoked`
  only while the player is in combat, `RemoveSlots` drops trailing orbs without evoking, per-orb
  `ModifyOrbPassiveTriggerCount` + `AfterModifying…`, call sites (start of `DoTurnEnd`; after
  `Hook.AfterSideTurnStart` on the player side).

## Verdicts on the porter's "unsure" items (`port/notes/defect.md`)

| Item | Verdict |
|---|---|
| `player == Owner.Player` / `orb.Owner == Owner.Player` as `creature(me.owner).is_player`; `card.Owner.Creature == Owner` as `player_creature() == me.owner` | Correct for single player. `ConsumingShadowPower` / `CoolantPower` / `HailstormPower` reading the player's queue unguarded is fine (a non-player owner throws in C#). |
| Orb triggers on an orb no longer queued | Structural difference, unreachable with current content (LOW-1). Port is right in practice. |
| `GoldPlatedCables` on an empty queue | Correct: the hook is only dispatched from the per-orb trigger loop, so the queue is never empty there. |
| `Darkness` lazy `Where` over the live queue | Correct; Dark passives never change the queue, index loop over the live queue is equivalent. |
| `EmotionChip` iterating the live list | Correct (a C# `foreach` over the live list would throw if it changed; passives do not change it). |
| `Scrape` lazy `Where` evaluated inside `CardCmd.Discard` | Correct; evaluated immediately after the draw in both. |
| `Uproar` two `StableShuffle`s on `Rng.Shuffle` | Correct: first always runs (no draws for 0 or 1 candidates), second only when the first found nothing. |
| `PowerCell` shuffle then truncate | Correct: `StableShuffle` is eager and returns the list; `Take(n)` over it equals truncate. |
| `AllForOne.Filter` `(uint)(type - 1) <= 2u` | Correct: `CardType` is None=0, Attack=1, Skill=2, Power=3. |
| `HelixDrill` `card.Pile == null` / `e.Actor.Player == card.Owner` | Correct (and `CalculatedVar.Calculate` already yields multiplier 0 outside combat piles in both). |
| `Metronome` damage via the `DamageVar` overload | Correct: `Damage(ctx, targets, damageVar, dealer)` forwards `BaseValue`, `Props` (Unpowered), dealer, `cardSource: null`. |
| `EnergySurge`, `Ignition` | Multiplayer only; not reviewed for multiplayer behaviour. Table marks both `MultiplayerOnly`. |
| `Buffer`, `ChargeBattery`, `Scavenge` applying other packages' powers | Card side correct (power id, amount, applier, card source). The powers themselves are outside this package. |
| `StormPower` / `SubroutinePower` push instead of `Dictionary.Add` | Correct; a duplicate key cannot occur because before/after hooks pair per play. |
| "Blocked: `GeneticAlgorithm`" | Stale: the table base is now 1 and the file is done; port is correct. |
| Engine observation: `OrbQueue.Clear()` also zeroes capacity | True, harmless (LOW-2). |

## Not reviewed

- Multiplayer behaviour of `EnergySurge` / `Ignition` (out of scope).
- Engine internals beyond the functions listed at the top (hook dispatch order, `DamageCmd`, `CardFactory`,
  `auto_play`, draw / discard / exhaust commands) were taken as correct ports of their C# counterparts; they are
  covered by the core reviews.
- The package's tests (`crates/sts2/tests/pkg_defect.rs`) were neither read nor run.
