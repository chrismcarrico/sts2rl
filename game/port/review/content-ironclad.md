# Review: package `ironclad` (content)

Scope: all 126 files returned by `portlib.package_files('ironclad')`
(87 cards, 28 powers, 8 relics, 3 potions). Each Rust body was compared statement by statement with
the C# header above it. Static numbers were checked against `gen/cards.rs` / `gen/tables.rs`.
`cargo test -p sts2 --test pkg_ironclad` passes (120 tests).

## Findings

**None.** I found no class in this package whose Rust port behaves differently from the C# in a
situation I could make concrete. No HIGH, MEDIUM or LOW finding.

What was checked for every file:

- **Tables**: cost, X-cost, type, rarity, target, keywords, tags, every `CanonicalVars` base value and
  `ValueProp`, every `OnUpgrade` delta (vars, cost, keyword add/remove), `CanBeGeneratedInCombat`,
  `MultiplayerConstraint`, `GainsBlock` for all 87 cards; `Type` / `StackType` / `InstanceType` and vars
  for all 28 powers; rarity and vars for the 8 relics; rarity / usage / target / vars for the 3 potions.
  All match the C#.
- **Hooks**: every C# hook override is either inside a `hooks! { }` block under the matching hook name,
  or is a `PowerBehavior` / `CardBehavior` method where the brief says so (`after_applied`,
  `before_applied`, `after_downgraded`, `calc_multiplier`). The only dropped overrides are
  presentation-only: `HellraiserPower.BeforeAttack`, `NoEnergyGainPower.AfterModifyingEnergyGain`,
  `BarricadePower.AfterApplied`, `GuardedPower.AfterApplied`, `OnEnqueuePlayVfx`, `ShouldGlowGoldInternal`.
- **RNG**: stream, method and draw count match in `Cinder`, `TrueGrit`, `Thrash` (`CombatCardSelection`,
  `NextItem`, no draw on an empty list), `AggressionPower` (`CombatCardSelection`, full `UnstableShuffle`
  then `Take`), `JuggernautPower` (`CombatTargets`, guarded by the empty check), `StampedePower`
  (`Shuffle` stream, one `NextItem` per loop over a re-evaluated list), `InfernalBlade`
  (`GetDistinctForCombat`), `Stoke` (`GetForCombat`), `SwordBoomerang` (`allowDuplicates` default true).
- **Order and guards**: statement order, `.ToList()` snapshots (`FiendFire`, `Stoke`, `SecondWind`,
  `PrimalForce`, `SoldiersStew`), early returns, owner/side/target checks, null checks.
- **Per-instance state**: `Rampage` / `Thrash` extra damage and `AfterDowngraded`, `CrimsonMantlePower` /
  `InfernoPower` `SelfDamage`, `DarkEmbracePower`, `JugglingPower`, `HellraiserPower`, `RupturePower`
  dictionary, `DemonTongue`, `RedSkull`, `RuinedHelmet` flags and their reset points.

Engine functions I read rather than assumed, because a port's correctness depends on them — all agree
with the C# for the way this package uses them:
`PowerCmd::apply` / `apply_instance` / `modify_amount` (return value on stacking, `AfterApplied` only on
first application), `card::create_clone` + `combat::clone_card` (whole instance copied, including
`state`, `dec_state` and cost modifiers), `card::upgrade_internal` / `downgrade_internal`,
`EnergyCost::add_this_turn`, the play loop in `card.rs` (`CardPlay` is a class in C#; the per-play
`serial` reproduces reference identity), `CreatureCmd::gain_block` history entry, `vars::calculate`,
`CardPileCmd::draw` / `draw_one` / `auto_play_from_draw_pile`, `CardSelectCmd::from_hand` /
`from_combat_pile` / `Prefs`, `CardFactory::get_for_combat` / `get_distinct_for_combat`,
`hooks::combat_listeners` (cards in all five piles listen, so `HowlFromBeyond` and `DrumOfBattle` in the
exhaust pile are reached), `dispatch::modify_block` / `modify_card_play_count` / `after_card_drawn`,
`shared::temporary` (`ManglePower`, `SetupStrikePower`), `shared::multipliers` (`CrueltyPower`,
`PaperPhrog`), `Rng::shuffle` / `next_item`, `PlayerCmd::gain_energy`.

## Observations (not findings)

- `port/notes/ironclad.md` is stale. Its "Blocked" table lists 7 files (`crimson_mantle.rs`,
  `inferno.rs`, `rupture_power.rs`, `unmovable_power.rs`, `hellraiser_power.rs`, `thrash.rs`,
  `ashwater.rs`) with degraded behaviour. In the current tree all 126 files are `PORT-STATUS: done`, none
  overrides `ported()`, none carries a `BLOCKED` marker, and each of those 7 implements the full C#
  behaviour (`data[0]` self-damage, `PowerInst::cards` map, play serial, `hp_display.is_infinite()`,
  `dec_state`, real `PotionRef` source). `port/core_requests/ironclad.md` is stale in the same way.
- `RupturePower.before_card_played` turns the C# `Dictionary.Add` duplicate-key exception into an
  `assert!`. I could not construct a sequence that reaches it: `AfterCardPlayed` removes the key after
  every play index, and both hooks are skipped together once combat is over.

## Files reviewed with no finding

All 126.

Cards (`crates/sts2-content-cards-ironclad/src/`):
aggression, anger, armaments, ashen_strike, barricade, bash, battle_trance, blood_wall, bloodletting,
bludgeon, body_slam, brand, break_, breakthrough, bully, burning_pact, cascade, cinder, colossus,
conflagration, corruption, crimson_mantle, cruelty, dark_embrace, defend_ironclad, demon_form,
demonic_shield, dismantle, dominate, drum_of_battle, evil_eye, expect_a_fight, feed, feel_no_pain,
fiend_fire, fight_me, flame_barrier, forgotten_ritual, havoc, headbutt, hellraiser, hemokinesis,
howl_from_beyond, impervious, infernal_blade, inferno, inflame, iron_wave, juggernaut, juggling, mangle,
molten_fist, not_yet, offering, one_two_punch, pacts_end, perfected_strike, pillage, pommel_strike,
primal_force, pyre, rage, rampage, rupture, second_wind, setup_strike, shrug_it_off, spite, stampede,
stoke, stomp, stone_armor, strike_ironclad, sword_boomerang, tank, taunt, tear_asunder, thrash,
thunderclap, tremble, true_grit, twin_strike, unmovable, unrelenting, uppercut, vicious, whirlwind.

Powers (`crates/sts2-content-powers/src/`):
aggression_power, barricade_power, colossus_power, corruption_power, crimson_mantle_power,
cruelty_power, dark_embrace_power, demon_form_power, feel_no_pain_power, flame_barrier_power,
free_attack_power, guarded_power, hellraiser_power, inferno_power, juggernaut_power, juggling_power,
mangle_power, no_energy_gain_power, one_two_punch_power, pyre_power, rage_power, rupture_power,
self_forming_clay_power, setup_strike_power, stampede_power, tank_power, unmovable_power, vicious_power.

Relics (`crates/sts2-content-relics/src/`):
brimstone, burning_blood, charons_ashes, demon_tongue, paper_phrog, red_skull, ruined_helmet,
self_forming_clay.

Potions (`crates/sts2-content-misc/src/potions/`):
ashwater, blood_potion, soldiers_stew.

## Verdicts on the porter's "unsure" items (`port/notes/ironclad.md`)

| Item | Verdict |
|---|---|
| `player == Owner.Player` in powers ported as `creature(me.owner).is_player`; `card.Owner.Creature == Owner` as `player_creature() == me.owner` (`CrimsonMantlePower`, `InfernoPower`, `JugglingPower`, `NoEnergyGainPower`, `PyrePower`, `RagePower`, `StampedePower`) | Right. On a monster `Owner.Player` is null so the C# test is false; on the player it is true. |
| `CrimsonMantlePower` / `InfernoPower` `SelfDamage` kept in `data[0]` on top of the canonical 0 | Right. Both powers are `InstanceType.None`, so stacking returns the existing instance (`PowerCmd::apply` does the same) and the cards increment it once per play; a re-applied power starts at 0 in both. Props `Unblockable | Unpowered` come from the table. |
| `Rampage._extraDamageFromPlays` decimal in an `i32` slot | Right. `Increase` is 5 or 9; the slot is copied on clone like the C# field. |
| `DrumOfBattle`: `CombatState != null` as `cx.in_combat()`; `GeneratePlayCount` composed from engine pieces | Right. It is `enchanted_replay_count + 1` -> `modify_card_play_count(.., target None)` -> `after_modifying_card_play_count`, exactly `CardModel.GeneratePlayCount(combatState, null)`. |
| `Stomp.AfterCardEnteredCombat` relies on the hook reaching the entering card; clones skip it but inherit cost modifiers | Right. `CardPileCmd::add` fires the hook after the card is in its pile (same as C#), and `clone_card` copies the cost modifiers. `AddThisTurn(0)` is a no-op in both. |
| `Thrash`: `ContainsKey` as `var_index(..).is_some()`; `Log.Warn` branch leaves 0 | Right. `Hook.ModifyDamage` arguments (null target, owner as dealer, `ValueProp.Move`, absorbed card as source, `All`, `None`) match. |
| `Feed`: `MaxHp.IntValue` passed as a decimal; `ShouldOwnerDeathTriggerFatal` through `power_b(..)` | Right. Evaluated before the attack, as in C#. |
| `GuardedPower`, `TankPower.AfterApplied` ported literally; `DemonicShield`, `Tank` cards empty | Right. Both cards are `MultiplayerOnly` in the table and filtered out of every generation path. |
| `CrueltyPower`, `PaperPhrog`: no hooks, logic in `sts2_core::shared::multipliers` | Right. Both functions and their call order in `vulnerable_multiplier` match `VulnerablePower.ModifyDamageMultiplicative`. |
| `BloodPotion` / `SoldiersStew`: `AssertValidForTargetedPotion` as `expect` | Right. |

The "C# behaviour that looks odd and is preserved" list in the notes was also checked against the C#;
every entry describes what the C# really does and the port reproduces it.

## Not reviewed

Nothing in the package was skipped. Engine behaviour beyond the functions listed above (turn flow,
attack execution, auto-play, damage pipeline) was taken as given; it belongs to the `core-*` reviews.
