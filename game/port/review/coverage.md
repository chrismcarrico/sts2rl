# Class coverage

Every content class is exercised by the fuzz batch or by a directed scenario, except a fixed list of
exceptions. `crates/sts2/tests/coverage_sweep.rs` checks this:
`cargo test -p sts2 --features coverage --test coverage_sweep`.

## What counts as exercised

Card played, power applied, relic obtained, potion used, orb channelled, enchantment/affliction
applied, monster move performed, encounter started, event visited (`crates/sts2-core/src/coverage.rs`,
feature `coverage`; the default build has none of it). In addition:

- A card that cannot be played by definition (`Unplayable` keyword, or no energy cost: curses,
  statuses, quest cards, the Knowledge Demon's four choices) counts when it is drawn in combat, when
  one of its own hooks runs, or when it is picked on a choose-a-card screen. A playable card still
  counts only when it is played.
- A pet (`Osty`, `Byrdpip`, `PaelsLegion`) counts when `PlayerCmd.AddPet` adds it to a combat.
- An encounter also counts when a combat-layout event generates it on entering the room
  (`EventModel.GenerateInternalCombatState`); this is how `TheArchitectEventEncounter` is reached.

## 3,000-run fuzz batch

`cargo run --release -p sts2 --example fuzz --features coverage -- 3000`

```
coverage cards         553/ 577 exercised; never: BeaconOfHope BelieveInYou Coordinate Corruption DemonicShield EnergySurge Flanking GangUp GlimpseBeyond HammerTime HandOfGreed HuddleUp Ignition Intercept Knockdown Largesse LegionOfBone Lift Mimic Rally RipAndTear Sneaky TagTeam Tank
coverage powers        242/ 257 exercised; never: BeaconOfHopePower CoordinatePower CorruptionPower CoveredPower FlankingPower GravityPower GuardedPower HammerTimePower InterceptPower KnockdownPower LeadershipPower MagicBombPower SneakyPower TagTeamPower TankPower
coverage relics        283/ 296 exercised; never: BigHat Circlet FakeMerchantsRug IvoryTile MassiveScroll MiniatureTent NinjaScroll PrismaticGem TheAbacus UndyingSigil VelvetChoker VitruvianMinion WongoCustomerAppreciationBadge
coverage potions        59/  63 exercised; never: Ashwater EssenceOfDarkness FairyInABottle GlowwaterPotion
coverage orbs            5/   5 exercised; never: 
coverage enchantments   21/  22 exercised; never: SlumberingEssence
coverage afflictions     7/   7 exercised; never: 
coverage monsters      109/ 119 exercised; never: Architect BigDummy FakeMerchantMonster MultiAttackMoveMonster OneHpMonster SingleAttackMoveMonster TenHpMonster TheAdversaryMkOne TheAdversaryMkThree TheAdversaryMkTwo
coverage encounters     85/  87 exercised; never: FakeMerchantEventEncounter TunnelerNormal
coverage events         65/  66 exercised; never: TheFutureOfPotions
fingerprint e3ca1c8fb10ad64c
coverage baseline: 1429 recorded, 0 of them not exercised by this batch, 0 exercised but not recorded
3000 runs, 1039519 steps, 207 wins, 3 truncated, max floor 50, avg floor 9.2, 65 runs/s, 44.21 us/step
```

The classes this batch exercised are recorded in `crates/sts2/tests/data/coverage_fuzz_baseline.txt`
(1,429 lines; rewrite with `COVERAGE_WRITE_BASELINE=1`). Every coverage run of the fuzz example
compares its batch with that file (the `coverage baseline:` line) and names recorded classes it no
longer reaches: those need a directed scenario or a re-recorded baseline. The set a random batch
reaches moves with any engine change (the previous batch missed `PunchDagger`, `HelicalDart`,
eight character potions and others that this one reaches, and reached `HandOfGreed`, `RipAndTear`,
`IvoryTile` and others that this one misses), so the sweep covers the union of both lists.

## Directed sweep

56 scenarios, run by one test (the counters are process-global). Each must move the counter of
every class it lists and asserts effects taken from the C#. With the batch above: 1,429 classes by
the fuzz batch, 29 only by the sweep, 41 exceptions, 1,499 in all.

| Scenario | Classes |
|---|---|
| **playable cards (and the powers only they apply)** | |
| `corruption` | Card Corruption, Power CorruptionPower |
| `clash` | Card Clash |
| `alchemize` | Card Alchemize |
| `feeding_frenzy` | Card FeedingFrenzy, Power FeedingFrenzyPower |
| `hand_of_greed` | Card HandOfGreed |
| `rip_and_tear` | Card RipAndTear |
| **cards that cannot be played: drawn, and their effect checked** | |
| `keyword_only_curses_and_statuses` | Card AscendersBane, Card Clumsy, Card Dazed, Card Folly, Card CurseOfTheBell, Card Greed, Card Injury, Card Soot, Card Wound, Card PoorSleep, Card Writhe |
| `turn_end_curses_and_statuses` | Card BadLuck, Card Burn, Card Decay, Card Infection, Card Wither, Card Debt, Card Doubt, Card Shame, Card Regret |
| `normality` | Card Normality |
| `void_card` | Card Void |
| `guilty` | Card Guilty |
| `byrdonis_egg` | Card ByrdonisEgg |
| `lantern_key` | Card LanternKey |
| `spoils_map` | Card SpoilsMap |
| `knowledge_demon_choices` | Card Disintegration, Card MindRot, Card Sloth, Card WasteAway |
| **relics** | |
| `big_hat` | Relic BigHat |
| `emotion_chip` | Relic EmotionChip |
| `helical_dart` | Relic HelicalDart, Power HelicalDartPower |
| `mini_regent` | Relic MiniRegent |
| `miniature_tent` | Relic MiniatureTent |
| `orange_dough` | Relic OrangeDough |
| `philosophers_stone` | Relic PhilosophersStone |
| `power_cell` | Relic PowerCell |
| `punch_dagger` | Relic PunchDagger, Enchantment Momentum |
| `regalite` | Relic Regalite |
| `ring_of_the_drake` | Relic RingOfTheDrake |
| `ruined_helmet` | Relic RuinedHelmet |
| `undying_sigil` | Relic UndyingSigil |
| `vitruvian_minion` | Relic VitruvianMinion |
| `ivory_tile` | Relic IvoryTile |
| `ninja_scroll` | Relic NinjaScroll |
| `prismatic_gem` | Relic PrismaticGem |
| `the_abacus` | Relic TheAbacus |
| `velvet_choker` | Relic VelvetChoker |
| `circlet` | Relic Circlet |
| `byrdpip` | Relic Byrdpip, Monster Byrdpip |
| `paels_legion` | Relic PaelsLegion, Monster PaelsLegion |
| **potions** | |
| `bone_brew` | Potion BoneBrew, Monster Osty |
| `pot_of_ghouls` | Potion PotOfGhouls |
| `cosmic_concoction` | Potion CosmicConcoction |
| `kings_courage` | Potion KingsCourage |
| `essence_of_darkness` | Potion EssenceOfDarkness |
| `potion_of_capacity` | Potion PotionOfCapacity |
| `ghost_in_a_jar` | Potion GhostInAJar |
| `soldiers_stew` | Potion SoldiersStew |
| `fairy_in_a_bottle` | Potion FairyInABottle |
| `ashwater` | Potion Ashwater |
| `glowwater_potion` | Potion GlowwaterPotion |
| **enchantments** | |
| `momentum` | Enchantment Momentum |
| `vigorous` | Enchantment Vigorous |
| **monsters, encounters, events** | |
| `test_monsters` | Monster BigDummy, Monster OneHpMonster, Monster TenHpMonster, Monster SingleAttackMoveMonster, Monster MultiAttackMoveMonster |
| `tunneler_normal` | Encounter TunnelerNormal |
| `architect_encounter` | Monster Architect, Encounter TheArchitectEventEncounter |
| `the_architect_event` | Encounter TheArchitectEventEncounter, Event TheArchitect |
| `fake_merchant_fight` | Event FakeMerchant, Encounter FakeMerchantEventEncounter, Monster FakeMerchantMonster, Relic FakeMerchantsRug |
| `the_future_of_potions` | Event TheFutureOfPotions |

Notes:
- `TunnelerNormal` is in no act's encounter list in the C# (`Hive` only has `TunnelerWeak`); it is run directly.
- `Architect` never fights in the game: the `TheArchitect` event only generates its encounter as a
  backdrop. `the_architect_event` covers the encounter that way; `architect_encounter` runs it as a fight.
- The test monsters (`BigDummy`, `OneHpMonster`, `TenHpMonster`, `SingleAttackMoveMonster`,
  `MultiAttackMoveMonster`) are in no encounter; they are the sweep's own fixtures and are asserted too.
- `Circlet` is reached through a treasure room with an empty relic bag (the `RelicFactory` fallback).

## Exceptions

| Kind | Classes | Reason and check |
|---|---|---|
| card | BeaconOfHope, BelieveInYou, Coordinate, DemonicShield, EnergySurge, Flanking, GangUp, GlimpseBeyond, HammerTime, HuddleUp, Ignition, Intercept, Knockdown, Largesse, LegionOfBone, Lift, Mimic, Rally, Sneaky, TagTeam, Tank | `MultiplayerConstraint` is `MultiplayerOnly`; never in a pool or reward of a one-player run. Test asserts `CardDef::mp` for each. |
| power | BeaconOfHopePower (from BeaconOfHope), CoordinatePower (from Coordinate), CoveredPower (from Intercept), InterceptPower (from Intercept, CoveredPower), FlankingPower (from Flanking), HammerTimePower (from HammerTime), KnockdownPower (from Knockdown), SneakyPower (from Sneaky), TagTeamPower (from TagTeam), TankPower (from Tank), GuardedPower (from Tank, TankPower) | Only applied by the named multiplayer-only cards (or the named intermediate power). C#: `grep -rlw <Power> .reference/src` finds only those files plus the model registry. Test asserts the cards are `MultiplayerOnly` and that no other ported source mentions the power (`view.rs` display text aside). |
| power | GravityPower, LeadershipPower, MagicBombPower | Nothing in the game creates it: in the C# only `AbstractModelSubtypes.cs` (the model registry) names it (`SlumberingEssence` also appears in a doc comment of `CardEnergyCost.cs`; the dev console can apply any enchantment). Test asserts no ported source outside the class's own file mentions it. |
| enchantment | SlumberingEssence | Nothing in the game creates it: in the C# only `AbstractModelSubtypes.cs` (the model registry) names it (`SlumberingEssence` also appears in a doc comment of `CardEnergyCost.cs`; the dev console can apply any enchantment). Test asserts no ported source outside the class's own file mentions it. |
| monster | TheAdversaryMkOne, TheAdversaryMkTwo, TheAdversaryMkThree | Nothing in the game creates it: in the C# only `AbstractModelSubtypes.cs` (the model registry) names it (`SlumberingEssence` also appears in a doc comment of `CardEnergyCost.cs`; the dev console can apply any enchantment). Test asserts no ported source outside the class's own file mentions it. |
| relic | MassiveScroll | `IsAllowed(runState) => runState.Players.Count > 1`. Test asserts the ported `is_allowed` is false. |
| relic | WongoCustomerAppreciationBadge | `WelcomeToWongos.CheckObtainWongoBadge` gives it when `Progress.WongoPoints % 2000` plus this purchase (at most 32) reaches 2000; progress is profile data, which the scoped game does not have (always 0). Read in the C# and the port; not machine-checked. |

The test fails if an exception's check does not hold, or if an excepted class is exercised by the
sweep or appears in the recorded batch.
