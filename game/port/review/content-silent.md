# Review: package `silent` (content)

Reviewer pass over all 128 files of the package (88 cards, 29 powers, 8 relics, 3 potions) plus the
four `helpers_silent.rs` files. Each Rust body was compared statement by statement with the C# header
above it. Static data (cost, X-cost, type, rarity, target, keywords, tags, multiplayer constraint,
`CanBeGeneratedInCombat`, vars with base values and `ValueProp`, upgrade deltas, upgrade cost and
keyword changes) was compared mechanically against `gen/cards.rs` for all 88 cards, and by eye against
`gen/tables.rs` for the 29 powers (type / stack / instance type), 8 relics and 3 potions.

Engine functions the ports depend on were read in `sts2-core` and compared with the decompiled C#:
`AttackCommand.Execute` / `AttackContext`, `CreatureCmd.Damage` (all overloads) / `GainBlock` / `LoseBlock`,
`PowerCmd.Apply` / `ModifyAmount` / `Remove` / `FindExistingInstanceForStacking`, `CardCmd.AutoPlay` /
`DiscardAndDraw` / `Upgrade` / `Enchant` / `ApplyKeyword` / `ApplySingleTurnSly`, `CardSelectCmd.FromHand` /
`FromHandForDiscard` + `CardSelectorPrefs`, `CardEnergyCost` (all `Set*`/`Add*`), `CardModel.CreateClone` /
`SetToFreeThisTurn` / `IsSlyThisTurn` / `ShouldRetainThisTurn` / `OnPlayWrapper`, `CalculatedVar.Calculate`,
`Shiv.CreateInHand`, `CardPileCmd.AddGeneratedCardsToCombat`, `PlayerCombatState.EndOfTurnCleanup`,
`CombatHistoryEntry.HappenedThisTurn`, `Hook.ModifyCardPlayCount`, `CombatState.IterateHookListeners`,
`TemporaryDexterityPower`, `PaperKrane.ModifyWeakMultiplier`, `EventModel.EnterCombatWithoutExitingEvent`.

No test was run (read-only review, no build).

## Findings

**No HIGH or MEDIUM finding.** I found no class in this package whose port behaves differently from the
C# in a reachable game situation. The two items below are the only concrete differences, both unreachable.

### LOW-1 `ShadowmeldPower.ModifyBlockMultiplicative` for very large amounts — CERTAIN, unreachable

- File: `crates/sts2-content-powers/src/shadowmeld_power.rs`
- C#: `return (decimal)Math.Pow(2.0, Amount);`
- Rust: `Dec::from_i64(1i64 << g.power(me).amount.clamp(0, 62))`
- Difference: for `Amount >= 50` the .NET double-to-decimal conversion rounds to 15 significant digits
  (2^50 -> 1125899906842620, Rust gives 1125899906842624); for `Amount >= 63` Rust saturates at 2^62 while C#
  keeps doubling (and throws `OverflowException` past 2^96). Exact and identical for 0..=49.
- Situation: 50+ stacks of Shadowmeld in one turn. Each play is a 1-cost (0 upgraded) Skill and block is
  capped anyway, so this cannot be observed. Already disclosed by the porter (core request 4).

### LOW-2 `Nightmare` when `PowerCmd.Apply` returns null — CERTAIN, unreachable

- File: `crates/sts2-content-cards-silent/src/nightmare.rs`
- C#: `(await PowerCmd.Apply<NightmarePower>(ctx, Owner.Creature, 3m, Owner.Creature, this)).SetSelectedCard(selectedCard);`
- Rust: `if let Some(power) = PowerCmd::apply(..)? { ..store clone.. }`
- Difference: `Apply<T>` returns null only when `CombatManager.IsEnding` or `!target.CanReceivePowers`;
  C# then throws `NullReferenceException`, Rust silently does nothing. Nightmare deals no damage and the
  selection returns empty when the combat is over/ending, so neither condition can hold at that line.
  (For an instanced power the non-null path always returns the new instance in both, including when a
  modifier reduces the amount to 0; then `SetSelectedCard` writes to an unattached instance in both.)

## Things checked specifically and found correct

- **Numbers / upgrades**: all 88 cards match the constructor, `CanonicalVars`, `CanonicalKeywords`,
  `CanonicalTags` and `OnUpgrade` (including `Scare` removing Exhaust, `Afterimage`/`InfiniteBlades`/`Speedster`
  gaining Innate, `CalculatedGamble` gaining Retain, the six `EnergyCost.UpgradeBy(-1)` cards, and
  `HiddenDaggers`/`KnifeTrap`/`Malaise`/`StormOfSteel` having no `OnUpgrade` but `max_upgrade = 1` so that
  `IsUpgraded` works). Hard-coded literals in bodies (Pounce 1, Predator 2, Flanking 2, Nightmare 3, Scare 1,
  Tracking 2/1, FanOfKnives 1, BulletTime NoDraw 1, DaggerSpray 2 hits) match.
- **Order of effects**: Dash (block then attack), LegSweep, Abrasive (Dexterity then Thorns), WraithForm
  (Intangible then WraithForm), Expose (read amount, lose block, remove Artifact, apply Vulnerable),
  FanOfKnives (power then Shivs one at a time), Adrenaline (energy then draw), DaggerThrow (attack, draw,
  select, discard), HiddenDaggers (discard incl. Sly auto-plays, then Shivs, then upgrade), StormOfSteel,
  UpMySleeve (Shivs, counter, `AddThisCombat(-1)`), TheHunt (fatal check evaluated *before* the attack).
- **Hit counts**: Finisher / Flechettes / Skewer with 0 hits still run `BeforeAttack`, record an empty
  `CreatureAttacked` and run `AfterAttack` in both (`AttackCommand.Execute` vs `attack.rs`). Ricochet uses
  random targeting with duplicates allowed (C# default `allowDuplicates = true`), one `CombatTargets` draw per hit.
- **RNG**: BouncingFlask (one `CombatTargets.NextItem(HittableEnemies)` per repeat, list re-read each
  iteration, `continue` on null), SerpentFormPower and Tingsha (`NextItem` only inside the guard, damage only
  if non-null). No other class in the package draws directly.
- **Selection prompts**: Acrobatics / DaggerThrow / Survivor `discard(1)`; Prepared and HiddenDaggers
  `discard(Cards)`; ToolsOfTheTradePower `discard(Amount)`; HandTrick `source(1)` with filter
  `Skill && !IsSlyThisTurn`; Nightmare `source(1)` no filter; WellLaidPlansPower `range(Source, 0, Amount)`
  with `!ShouldRetainThisTurn` (manual confirmation implied by min != max, as in `CardSelectorPrefs`).
  None is cancelable in C# or Rust.
- **Hooks**: every C# hook override has a counterpart inside a `hooks! { }` block, except the two
  `Flash()`-only ones (`BlurPower.AfterPreventingBlockClear`, `SneckoSkull.AfterModifyingPowerAmountGiven`).
  `PhantomBladesPower.AfterApplied`, `OutbreakPower.DisplayAmount`, `GrandFinale.IsPlayable` and the
  `WithMultiplier` lambdas are on the behaviour traits, where the engine calls them. Argument order of
  `modify_damage_*` (target, amount, props, dealer, card) and `after_damage_given` (dealer, result, props,
  target, card) was checked against the dispatch call sites, since target/dealer have the same type.
- **Guards**: all owner / side / participants / `IsPoweredAttack` / null-card checks present with the right
  polarity (AccuracyPower, PhantomBladesPower, DoubleDamagePower, TrackingPower, FlankingPower, EnvenomPower,
  SpeedsterPower `!fromHandDraw && side == CurrentSide`, Tingsha / ToughBandages side check, TwistedFunnel /
  NinjaScroll / RingOfTheSnake turn-number checks, FreeSkillPower Hand|Play pile check in both hooks).
- **Per-instance state**: AfterimagePower / SerpentFormPower dictionary (add in Before, remove in After,
  amount captured at play start), OutbreakPower `timesPoisoned` (`>= 3`, damage, then `%= 3`), NightmarePower
  stored clone (clone + affliction cleared; re-cloned per copy; `Amount` re-read each iteration),
  UpMySleeve counter (copied on clone like the C# field), Pinpoint cost modifiers (`AddThisTurn`, skipped
  when 0 in both).
- **Poison**: `TriggerCount = min(Amount, 1 + sum of Accelerant on living opponents)` computed once before
  the loop; each iteration deals current `Amount` as `Unblockable | Unpowered` with no dealer and decrements
  only while the owner is alive.

## Files reviewed with no finding

Cards (`crates/sts2-content-cards-silent/src/`): abrasive, accelerant, accuracy, acrobatics, adrenaline,
afterimage, anticipate, assassinate, backflip, backstab, blade_dance, blade_of_ink, blur, bouncing_flask,
bubble_bubble, bullet_time, burst, calculated_gamble, cloak_and_dagger, corrosive_wave, dagger_spray,
dagger_throw, dash, deadly_poison, defend_silent, deflect, dodge_and_roll, echoing_slash, envenom,
escape_plan, expertise, expose, fan_of_knives, finisher, flanking, flechettes, flick_flack, footwork,
grand_finale, hand_trick, haze, hidden_daggers, infinite_blades, knife_trap, leading_strike, leg_sweep,
malaise, master_planner, memento_mori, mirage, murder, neutralize, nightmare (see LOW-2), noxious_fumes,
outbreak, phantom_blades, piercing_wail, pinpoint, poisoned_stab, pounce, precise_cut, predator, prepared,
reflex, ricochet, scare, serpent_form, shadow_step, shadowmeld, skewer, slice, snakebite, sneaky, speedster,
storm_of_steel, strangle, strike_silent, sucker_punch, suppress, survivor, tactician, the_hunt,
tools_of_the_trade, tracking, untouchable, up_my_sleeve, well_laid_plans, wraith_form, helpers_silent.

Powers (`crates/sts2-content-powers/src/`): accelerant_power, accuracy_power, afterimage_power,
anticipate_power, blur_power, burst_power, corrosive_wave_power, double_damage_power, envenom_power,
flanking_power, free_skill_power, helical_dart_power, infinite_blades_power, master_planner_power,
nightmare_power, noxious_fumes_power, outbreak_power, phantom_blades_power, poison_power,
serpent_form_power, shadow_step_power, shadowmeld_power (see LOW-1), sneaky_power, speedster_power,
the_hunt_power, tools_of_the_trade_power, tracking_power, well_laid_plans_power, wraith_form_power,
helpers_silent.

Relics (`crates/sts2-content-relics/src/`): helical_dart, ninja_scroll, paper_krane, ring_of_the_snake,
snecko_skull, tingsha, tough_bandages, twisted_funnel, helpers_silent.

Potions (`crates/sts2-content-misc/src/potions/`): cunning_potion, ghost_in_a_jar, poison_potion;
`crates/sts2-content-misc/src/helpers_silent.rs`.

## Verdicts on the porter's "unsure" items (`port/notes/silent.md`)

| Item | Verdict |
|---|---|
| `Shiv.CreateInHand` copied into four `helpers_silent.rs` | **Right, and the note is stale.** The helpers now delegate to `sts2_core::shared::shiv::create_in_hand`, which matches the C# (`count == 0` and `IsOverOrEnding` guards, create `count` Shivs, one `AddGeneratedCardsToCombat(.., Hand, owner)`, returns the created cards even when the add is refused). `Shiv` itself is no longer a stub. |
| Player identity in powers (`card.Owner.Creature != Owner` -> `player_creature() != me.owner`; `player == Owner.Player` -> `creature(me.owner).is_player`) | **Right** in single player; the creature comparison is kept everywhere a monster could own the power. |
| `AfterimagePower` / `SerpentFormPower` `Dictionary.Add` as `assert!` | **Right.** `OnPlayWrapper` calls `BeforeCardPlayed` / `AfterCardPlayed` once per play index (also under Burst), so the key is always removed before it is added again; C# would throw exactly where the assert fires. |
| `Nightmare` skips `SetSelectedCard` when `apply` returns `None` | **Acceptable**: differs only where C# throws (LOW-2). `SetSelectedCard` (clone, clear affliction, store) is ported correctly; the stored clone is pile-less, so like in C# it is not touched by `EndOfTurnCleanup` and keeps "this turn" cost modifiers and single-turn flags for the copies. |
| `TheHunt`: `CurrentRoom is CombatRoom` always true; reward queue | **Right.** An event combat pushes a `CombatRoom` on the room stack (`EnterRoomWithoutExitingCurrentRoom`) and `CurrentRoom` is the last entry, so the check holds in every combat. The hand-written queueing is identical to `run::add_extra_reward` (event combat -> `AfterCombat::Event.extra_rewards`, otherwise `Run::extra_rewards`, both consumed by `offer_for_combat_room_end`). Skipping the reward in a sandbox has no C# counterpart; `TheHuntPower` is still applied. |
| `EchoingSlash` hand-composed `AttackContext` | **Right.** Matches `AttackContext`: `new AttackCommand(0).FromCard(this).TargetingAllOpponents`, `BeforeAttack`, per hit `IncrementHitsInternal` + `AddResultsInternal`, `AfterAttack` on dispose, no `CreatureAttacked` history entry. Damage goes through `CreatureCmd.Damage(targets, DamageVar, dealer, card)` with the var's `Move` props; the loop re-reads `HittableEnemies` and adds one iteration per `WasTargetKilled`. |
| `ShadowmeldPower` integer shift | **Right** for every reachable amount (LOW-1 beyond 2^49). |
| `DoubleDamagePower` / `TrackingPower` `Owner.Pets` | **Right.** `Creature.Pets => Player?.PlayerCombatState?.Pets ?? empty`; a null dealer gives multiplier 1 in both. |
| `OutbreakPower` threshold literal 3; `HittableEnemies` is the enemy side | **Right.** |
| `UpMySleeve._timesPlayedThisCombat` | **Right** (write-only field, copied with the card). |
| `Pinpoint.AfterCardEnteredCombat` relies on dispatch to the entering card | **Right.** Card listeners are collected from all combat piles and the card-hook mask is extended when a card is allocated; `IsClone` is `clone_of.is_some()`, set by `create_clone` as in `CreateClone`. |
| `Flanking` / `Sneaky` / `FlankingPower` / `SneakyPower` ported literally | **Right**; unreachable in single player (table has `MultiplayerOnly`). |
| `PaperKrane` via `shared::multipliers::paper_krane_weak` | **Right** (target is the owner, powered attack, minus 0.15). |
| Relic `DamageVar` / `BlockVar` props read from the table (`Tingsha`, `ToughBandages`) | **Right**: both are `Unpowered` in C# and in the table. |
| Potions: `AssertValidForTargetedPotion` -> `expect` | **Right.** |
| "Odd C# behaviour preserved" list (Tracking 2 then 1, BubbleBubble no-op without Poison, PhantomBlades first-Shiv bonus, Murder counts all draws, MementoMori counts `CardDiscarded` entries, Finisher/Flechettes 0 hits, PreciseCut hand count, Envenom per hit, CorrosiveWave on every draw, Poison trigger count, KnifeTrap from exhaust, Expose removes Artifact entirely) | **All verified against the C#; the ports preserve each one.** |

## Not reviewed

- No test was built or run.
- Engine internals beyond the functions listed at the top (turn-number increment timing, draw / shuffle,
  flush, win-condition timing) were taken as correct; they belong to `sts2-core`, not this package.
