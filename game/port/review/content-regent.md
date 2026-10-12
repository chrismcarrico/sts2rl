# Content review: regent

Scope: all 123 files of the `regent` package (88 cards, 24 powers, 8 relics, 3 potions), each compared
statement by statement with the C# header. Static numbers (cost, star cost, X flags, type, rarity,
target, keywords, tags, vars, upgrade deltas, power type/stack/instance, relic and potion vars) were
checked against the generated tables for every class. Engine functions the ports rely on were read
where their behaviour mattered: `cmd/player.rs`, `cmd/forge.rs`, the star-cost and play-wrapper parts
of `card.rs`, `vars.rs`, `factory.rs`, `cmd/card_select.rs`, `run/mod.rs` (extra rewards), and
`sovereign_blade.rs`. No tests were run; everything below is from reading code.

## Findings

### 1. MEDIUM, CERTAIN - `RoyaltiesPower`: gold reward is lost when the combat was started by an event

- File: `crates/sts2-content-powers/src/royalties_power.rs`
- C# lines: `AfterCombatEnd(CombatRoom room)` -> `room.AddExtraReward(Owner.Player, new GoldReward(Amount, Owner.Player))`
- Rust lines: `after_combat_end`, `cx.run_mut().extra_rewards.push(Reward::gold(amount))` (line 30 of the file)

The port pushes straight onto `run.extra_rewards`. The engine keeps the extra rewards of an
event-started combat somewhere else: `AfterCombat::Event { extra_rewards, .. }`. `run::pump`
(`crates/sts2-core/src/run/mod.rs` 601-621) offers `run.extra_rewards` only in the
`AfterCombat::RoomRewards` branch; the `Event` branch offers the list stored in the enum and never
looks at `run.extra_rewards`, which is then cleared by `exit_current_rooms` (line 476).
`run::add_extra_reward` (line 709) exists for exactly this and routes to the right list; the hook runs
at `combat.rs` 798, while `after_combat` is still set, so calling it here would work.

Situation: Regent plays Royalties (30 gold, 40 upgraded) during a combat entered from an event
(`event::enter_combat` is used by BattlewornDummy, DenseVegetation, TheLanternKey, FakeMerchant,
PunchOff) and wins.
- C#: the event's `CombatRoom` holds the reward and `RewardsSet` offers the extra gold.
- Rust: the reward is pushed to a list the event branch never reads; no gold is offered, and the entry
  is dropped when the room is left.

Normal map combats are unaffected (covered by `royalties_power_adds_a_gold_reward_in_a_run`).
Outside this package, `heist_power.rs` line 42 pushes to `run.extra_rewards` the same way;
`the_hunt.rs` and `swipe_power.rs` handle the event case.

No other behavioural difference was found.

## Files reviewed with no finding

Cards (`crates/sts2-content-cards-regent/src/`): alignment, arsenal, astral_pulse, beat_into_shape,
begone, big_bang, black_hole, bombardment, bulwark, bundle_of_joy, celestial_might, charge,
child_of_the_stars, cloak_of_stars, collision_course, comet, conqueror, convergence,
cosmic_indifference, crash_landing, crescent_spear, crush_under, decisions_decisions, defend_regent,
devastate, dying_star, falling_star, foregone_conclusion, furnace, gamma_blast, gather_light, genesis,
glimmer, glitterstream, glow, guards, guiding_star, hammer_time, heavenly_drill, hegemony,
heirloom_hammer, hidden_cache, i_am_invincible, kingly_kick, kingly_punch, knockout_blow,
know_thy_place, largesse, lunar_blast, make_it_so, manifest_authority, meteor_shower, monarchs_gaze,
monologue, neutron_aegis, orbit, pale_blue_dot, parry, particle_wall, patter, photon_cut,
pillar_of_creation, prophesize, quasar, radiate, refine_blade, reflect, resonance, royal_gamble,
royalties, seeking_edge, seven_stars, shining_strike, solar_strike, spectrum_shift, spoils_of_battle,
stardust, strike_regent, summon_forth, supermassive, sword_sage, terraforming, the_sealed_throne,
the_smith, tyranny, venerate, void_form, wrought_in_war.

Powers (`crates/sts2-content-powers/src/`): arsenal_power, black_hole_power, child_of_the_stars_power,
conqueror_power, crush_under_power, dying_star_power, foregone_conclusion_power, furnace_power,
genesis_power, hammer_time_power, monarchs_gaze_power, monarchs_gaze_strength_down_power,
monologue_power, orbit_power, pale_blue_dot_power, pillar_of_creation_power, reflect_power,
spectrum_shift_power, star_next_turn_power, sword_sage_power, the_sealed_throne_power, tyranny_power,
void_form_power.

Relics (`crates/sts2-content-relics/src/`): divine_right, fencing_manual, galactic_dust, lunar_pastry,
mini_regent, orange_dough, regalite, vitruvian_minion.

Potions (`crates/sts2-content-misc/src/potions/`): cosmic_concoction, kings_courage, star_potion.

Helpers: `helpers_regent.rs` in the cards-regent crate (`colorless_cards`, `is_visually_colorless`,
`attack_target`, `weak_then_vulnerable`, `apply_self`, `forge_var`).

### Package-specific checks (all matched)

- **Star costs**: all 21 `CanonicalStarCost` values and `Stardust`'s `HasStarCostX` match the table;
  cards without a star cost have `star_cost: -1`, which is what `CrescentSpear`'s
  `CanonicalStarCost >= 0 || HasStarCostX` count relies on. `star_cost_with_modifiers`,
  `spend_resources`, `resolve_star_x_value`, `PlayerCmd::gain_stars/lose_stars/set_stars` match
  `CardModel` / `PlayerCmd` (guards, `(int)amount` passed to `AfterStarsGained`, `AfterStarsSpent` only
  when > 0, X star cost bypasses `TryModifyStarCost`).
- **Forge**: `ForgeCmd::forge` matches `ForgeCmd.Forge` (early return on `IsOverOrEnding`, blade created
  only when no non-exhausted non-dupe blade exists, damage added to all non-dupe blades including
  exhausted ones, `AfterForge` afterwards). Every forging card passes `Forge.IntValue` and the right
  source; `BeatIntoShape`'s amount (`Calculate(target) - Results.Count() * CalculationExtra`) is ported
  literally and `results` is one list per hit as in C#. `ConquerorPower` and `SwordSagePower` test the
  card class (dupes included), as C# does.
- **End turn / return to hand**: `VoidForm` applies the power then calls `PlayerCmd::end_turn`;
  `ParticleWall` overrides `result_pile_type_for_card_play` exactly as the C# override (Discard -> Hand,
  anything else unchanged). `ShiningStrike` reads `ExhaustOnNextPlay` after the engine has cleared it,
  as in C#.
- **Calculated vars**: `CrescentSpear`, `Supermassive` (CalculatedDamage, `ExtraDamage`), `LunarBlast`,
  `Radiate`, `BeatIntoShape` (Calculated, `CalculationExtra`) use the right base/extra vars, multiplier
  bodies and truncation point (`(int)` only for the hit counts).
- **Colorless generation**: `BundleOfJoy`, `ManifestAuthority`, `Quasar`, `Largesse`,
  `SpectrumShiftPower`, `OrangeDough`, `CosmicConcoction` all use `ColorlessCardPool`, the
  `CombatCardGeneration` stream and one shuffle followed by take-N; the generated pool member order is
  identical to `ColorlessCardPool.GenerateAllCards` (64 cards, same sequence).

## Verdicts on the porter's unsure items (`port/notes/regent.md`)

| Item | Verdict |
|---|---|
| `particle_wall.rs` / `void_form.rs` listed as blocked | Stale. Both are `PORT-STATUS: done`, have no `ported() -> false`, and use the engine additions (`result_pile_type_for_card_play`, `PlayerCmd::end_turn`) correctly. |
| "SovereignBlade is a stub" (notes and core requests) | Stale. `sovereign_blade.rs` is ported (`on_forged` adds damage and records `_currentDamage`). |
| `player == Owner.Player` as `creature(me.owner).is_player`, `card.Owner.Creature == Owner` as `player_creature() == me.owner` | Correct in every power of the package. |
| `MonologuePower` instance vars as a delta in `data[0]`, `StrengthApplied` in `data[1]`, dictionary in `cards` | Correct. Reading `data` after `PowerCmd::remove` is safe (the instance stays in the arena) and matches C#, where `Owner` and the vars survive `RemoveInternal`. The duplicate-key `assert!` mirrors `Dictionary.Add` throwing. |
| `MonologuePower.StackType` dropped | Correct. The only gameplay read of `StackType` in the C# is the `Counter && AllowNegative` type check, and this power does not allow negatives. |
| `MonologuePower.AfterSideTurnEnd` removes first, then applies `-StrengthApplied` | Correct order. |
| Lazy `GetDistinctForCombat` in `BundleOfJoy` / `CosmicConcoction` | Acceptable. `TakeRandom` is not an iterator, so the shuffle already happens at the call in C#; only `CreateCard` (`ToMutable`, `AddCard`, `AfterCreated`) is deferred. No RNG or hook is involved in creation, so I could not construct a differing game. |
| `SummonForth` enumerable collected up front, dupes included | Correct. `CardPileCmd.Add` enumerates the whole sequence into its result list before moving any card; `AllCards` pile order equals `ALL_PILES` (Hand, Draw, Discard, Exhaust, Play). |
| `HeirloomHammer` `VisualCardPool.IsColorless` override list | Correct. Exactly ten C# cards override `VisualCardPool` (Rebound, RipAndTear, Entrench, HelloWorld, Outmaneuver, Distraction, Caltrops, DualWield, Clash, Stack), all to character pools; `IsColorless` is true for Colorless, Event, Token and Deprecated. |
| `GalacticDust` `Mathf.FloorToInt` with `f32` | Correct. |
| `Regalite` `GainBlock(creature, BlockVar, null, fast)` as `gain_block` with `UNPOWERED` | Correct (the var is `BlockVar(2, Unpowered)`). |
| `RoyaltiesPower` `AddExtraReward` as a direct push | Wrong for event-started combats: see finding 1. |
| `HammerTimePower` / `HammerTime` / `Largesse` multiplayer only | Correct; both cards are `MultiplayerOnly` in the table and filtered from pools. |
| `KinglyPunch` / `KinglyKick` trigger on the opening hand | Correct. `CardPileCmd.Draw` raises `AfterCardDrawn` for every drawn card, hand draw included. |
| `ShiningStrike` `ExhaustOnNextPlay` already cleared | Correct. `GetResultPileTypeForCardPlay` clears it before `OnPlay`; the wrapper then leaves the card alone because it is no longer in the Play pile. |
| `FencingManual` / `OrangeDough` `TurnNumber <= 1` | Correct (`turn_number` starts at 1 and increments like `IncrementTurnNumber`). |
| `VoidFormPower.HideTemporaryZeroCostVisual` kept as gameplay state | Correct and necessary: it is what `ShouldSkip` reads. |
| C# oddities kept (`MeteorShower` re-reading `HittableEnemies`, `Radiate` passing a null target, `Resonance` fixed -1, `VoidForm+` only losing Ethereal) | All match the C#. |

## Not reviewed

Nothing in the package was skipped. Engine behaviour outside the functions listed at the top (hook
dispatch order, `PowerCmd::apply`, `CardCmd::transform`, auto-play, end-of-turn flow after
`PlayerCmd::end_turn`) was taken as given; those belong to the core reviews.
