# Content review: monsters-underdocks + monsters-hive

Scope: 52 files (`monsters-underdocks`) + 61 files (`monsters-hive`), plus the four package helpers
(`sts2-content-{monsters,powers}/src/helpers_monsters_{underdocks,hive}.rs`, which hold the abstract
`DecimillipedeSegment` port and the registered stun moves).

Method: every file's Rust body compared with the C# header statement by statement. The C# was read
with pure presentation lines (SFX/VFX/animator/skin/hover tip) filtered out; every filtered line that
contained control flow, a loop, `TestMode` or an RNG use was then read unfiltered. HP ranges, encounter
room/weak/tags/slots and power type/stack/instance/vars were checked against `gen/tables.rs` for all
48 monsters, 40 encounters and 25 powers. Engine functions read rather than assumed:
`monster.rs` (whole file) against `MonsterMoveStateMachine`, `RandomBranchState`,
`ConditionalBranchState`, `MoveState`, `MonsterModel.{RollMove,SetMoveImmediate,PerformMove}`,
`Creature.StunInternal`; `CreatureCmd.Stun`/`Kill` flow; `PowerCmd.Apply(PowerModel…)`;
`CardPileCmd.AddToCombatAndPreview`; `EncounterModel.GetNextSlot`; `CombatManager.AddCreature` /
`SortEnemiesBySlotName`; `shared::{reattach,swipe}`.

No test was run (nothing needed confirming by execution).

## Findings

No HIGH or MEDIUM finding: I found no class in either package whose port behaves differently from the
C# in single-player play.

### LOW

**L1. `SuckPower.AfterAttack` prunes a copy of the attack results (CERTAIN that the code differs; NEEDS-CHECK whether anything observes it)**
- File: `crates/sts2-content-powers/src/suck_power.rs`, C# lines 19-27, Rust lines 51-63.
- C#: `command.Results.ToList()` copies only the outer list; `item.RemoveAll(r => r.Receiver == petHit.Receiver.PetOwner?.Creature)` removes the pet owner's `DamageResult` from the command's own per-hit lists. Rust: clones `command.results` and prunes the clone (the hook receives `&AttackCommand`).
- Situation: Necrobinder with Osty alive is hit by a Fossil Stalker attack in which one hit produced a result for Osty and one for the player. SuckPower's own Strength gain is identical on both sides. In C# every `AfterAttack` listener that runs after SuckPower sees the hit without the player's result; in Rust it still sees it. I did not find a concrete later listener whose outcome changes, hence LOW. Already filed by the porter as core request `after-attack-mutable-results`.

### Observations that are not content findings

- `combat::manager_add_creature` sorts enemies only when the new creature's slot index is `>= 0`; C# sorts whenever `SlotName != null`, including names that are not in `Encounter.Slots` (index -1). No encounter of these two packages mixes named-but-unlisted slots with listed ones (GremlinMercNormal, BowlbugsNormal/Weak, SlumberingBeetleNormal have empty `Slots`, so every index is -1 and the C# sort is a no-op), so there is no difference here. Engine-side note only.
- Several ports compare a slot *index* where the C# compares `Creature.SlotName` (`PhantasmalGardener`, `Exoskeleton`, `Myte`, `TwoTailedRat.CallForBackup`, `Ovicopter.LayEggsMove`, `LivingFog.BloatMove`). All of these monsters are only spawned by encounters whose `Slots` list contains the names used (verified by grep over the C# encounters), so the two are equivalent.
- Cross-package slot agreement checked: `TunnelerNormal` (`Chomper.ScreamFirst`, slot 0) and `PunchOffEventEncounter` (`PunchConstruct.StartsWithFastPunch` slot 0, `StartingHpReduction` slot 1) repeat the same slot numbers as the monster files. `TwoTailedRat` uses `StarterMoveIndex + 1` on both sides, so an un-set slot is the C# default -1 (summoned rats start on the random branch).

## Files reviewed with no finding

### monsters-underdocks (52)

Monsters: `calcified_cultist`, `corpse_slug`, `damp_cultist`, `fat_gremlin`, `fossil_stalker`, `gas_bomb`,
`gremlin_merc` (incl. inlined `ThieveryPower.Steal`), `haunted_ship`, `lagavulin_matriarch`, `living_fog`,
`phantasmal_gardener`, `punch_construct`, `seapunk`, `sewer_clam`, `skulking_colony`, `sludge_spinner`,
`sneaky_gremlin`, `soul_fysh`, `terror_eel`, `toadpole`, `two_tailed_rat`, `waterfall_giant`.

Powers: `asleep_power`, `hardened_shell_power`, `heist_power`, `ravenous_power`, `shriek_power`,
`skittish_power`, `steam_eruption_power` (incl. inlined `TriggerAboutToBlowState`), `surprise_power`,
`thievery_power`. (`suck_power`: L1 only.)

Encounters: `corpse_slugs_normal`, `corpse_slugs_weak`, `cultists_normal`, `fossil_stalker_normal`,
`gremlin_merc_normal`, `haunted_ship_normal`, `lagavulin_matriarch_boss`, `living_fog_normal`,
`phantasmal_gardeners_elite`, `punch_construct_normal`, `seapunk_normal`, `seapunk_weak`,
`sewer_clam_normal`, `skulking_colony_elite`, `sludge_spinner_weak`, `soul_fysh_boss`, `terror_eel_elite`,
`toadpoles_weak`, `two_tailed_rats_normal`, `waterfall_giant_boss`.

### monsters-hive (61)

Monsters: `bowlbug_egg`, `bowlbug_nectar`, `bowlbug_rock`, `bowlbug_silk`, `chomper`, `crusher`,
`decimillipede_segment_{back,front,middle}` (+ base in `helpers_monsters_hive.rs`), `entomancer`,
`exoskeleton`, `hunter_killer`, `infested_prism`, `knowledge_demon`, `louse_progenitor`, `myte`,
`ovicopter`, `parafright`, `rocket`, `slumbering_beetle`, `spiny_toad`, `the_insatiable`, `the_obscura`,
`thieving_hopper`, `tough_egg`, `tunneler`.

Powers: `back_attack_left_power`, `back_attack_right_power`, `burrowed_power`, `crab_rage_power`,
`curl_up_power`, `escape_artist_power`, `flutter_power`, `hard_to_kill_power`, `hatch_power`,
`imbalanced_power`, `personal_hive_power`, `slumber_power`, `surrounded_power`, `tender_power`,
`vital_spark_power`.

Encounters: `bowlbugs_normal`, `bowlbugs_weak`, `chompers_normal`, `decimillipede_elite`,
`entomancer_elite`, `exoskeletons_normal`, `exoskeletons_weak`, `hunter_killer_normal`,
`infested_prisms_elite`, `kaiser_crab_boss`, `knowledge_demon_boss`, `louse_progenitor_normal`,
`mytes_normal`, `ovicopter_normal`, `slumbering_beetle_normal`, `spiny_toad_normal`,
`the_insatiable_boss`, `the_obscura_normal`, `thieving_hopper_weak`, `tunneler_weak`.

Points specifically verified (all match):
- Move graphs: initial state, every follow-up, branch order and weights, `AddBranch` overloads
  (`FossilStalker` x3 and `HunterKiller` puncture are max-repeats 2; `TwoTailedRat` screech is cooldown 3 +
  `CannotRepeat`; `UseOnlyOnce` call-for-backup with `CanSummon`-dependent weights), conditional branch
  order, `MustPerformOnceBeforeTransitioning` (`WaterfallGiant` about-to-blow, segment reattach), intents.
- All move damage / hit counts / block / power amounts and their ascension level (`GremlinMerc` really keys
  damage on `ToughEnemies`; `LagavulinMatriarch` Slash2 block and `InfestedPrism` Pulsate block on
  `ToughEnemies`, Radiate block on `DeadlyEnemies`).
- Stun moves: `LagavulinMatriarch.WakeUpMove`, `RavenousPower.StunnedMove`, `BowlbugRock.DizzyMove`,
  `Tunneler.StillDizzyMove`, `SlumberingBeetle.WakeUpMove` are registered and installed with the same
  follow-up ids as the C# (`SLASH_MOVE`, last logged, last logged, `BITE_MOVE`, `ROLL_OUT_MOVE`);
  `ShriekPower` -> `TERROR_MOVE`; `FlutterPower` -> follow-up of the last logged move (no RNG draw is
  possible there because logged states are always moves).
- RNG: encounter `Rng.NextInt(3)` in CorpseSlugs*/TwoTailedRatsNormal/DecimillipedeElite,
  `Rng.NextItem` in Bowlbugs* (dictionary enumerated in insertion order Egg, Silk, Nectar; `Bugs` = Egg,
  Nectar), `RunRng.Niche.NextInt` in `ToughEgg.Hatch`, `RunRng.CombatCardGeneration.NextItem` in
  `ThievingHopper.ThieveryMove` (draw pile then discard pile, priorities in order).
- Death / revive: `SteamEruptionPower` (no removal, power kept, forced move), `SurprisePower` (sneaky then
  fat, one `HeistPower` per `ThieveryPower`, amount 0 not applied on both sides), segment `DEAD_MOVE` ->
  `REATTACH_MOVE` -> `RAND`, `GasBomb`/`WaterfallGiant` self-kill inside a move.

## Verdicts on the porter's unsure items

### monsters-underdocks
- `SuckPower` prunes a copy: confirmed, see L1. Own behaviour exact.
- `LivingFog._bloatAmount` constant 1: correct; the private setter has no caller.
- `HeistPower.BeforeDeath` reward skipped in a sandbox: acceptable (`CurrentRoom is CombatRoom` has no counterpart without a run); in a run it matches.
- `HardenedShellPower.damageReceivedThisTurn` as `i32`: correct, only int `UnblockedDamage` is added.
- `GasBomb` without follow-up state: matches the C# (it would throw there too).
- `TwoTailedRat.CallForBackup` `expect`s an encounter: fine, `CanSummon` is false without one so the move is never rolled.
- `PhantasmalGardener` slot-name lookup: equivalent for its only encounter.
- RNG-driven sequences not compared against a C# run: I could not either; the graph structure and weights match the C# exactly.
- Listed C# oddities (Merc ascension key, Gardener `x, x` values, last-vs-first free slot, HardenedShell reset on both sides' turn start, Toadpole `-2` Thorns before the attack): all present in the C# and kept.

### monsters-hive
1. `SurroundedPower` owner check as `is_player`: correct in single player.
2. `PersonalHivePower` always creates Dazed for the player: correct in single player (the only powered-attack dealers against the Entomancer are the player and Osty).
3. Segment HP loop in integers: correct, values are integral and `ScaleHpForMultiplayer` is the identity for one player.
4. `SwipePower.Steal` freeing the deck card: STALE. The file now calls `shared::swipe::steal`, which uses `remove_from_deck_keeping`; target/card fields match the C# `Target`/`StolenCard`.
5. `KnowledgeDemon.ChooseCurse` option cards never enter a pile: same as the C#. The inlined `OnChosen` table matches all four cards (`Disintegration` passes `BaseValue`, the others `IntValue`; values 6/7/8 written to `DisintegrationPower`).
6. `VitalSparkPower.AfterRemoved` early return when the owner left combat: literal and correct; `KillWithoutCheckingWinCondition` removes the creature from the combat state before `AfterRemoved`, and the engine follows the same order.
7. `TenderPower` `silent: true`: presentation only (`PowerModel.SetAmount` passes it to `InvokePowerModified`).
8. `Ovicopter.LayEggsMove` without an encounter lays nothing: matches `Encounter?.Slots` being null.
9. `ToughEgg.AfterAddedToRoom` `IsHatched` branch unreachable: agreed; the port of the branch is literal.
- Listed C# oddities (`SAIL_MOVE`, Rock self-stun making the graph's `DIZZY_MOVE` unreachable, `CrabRagePower` ignoring `wasRemovalPrevented`, `EscapeArtistPower` never reaching 0, display-only `HatchPower`, `Myte` `INIT_MOVE` not in the list): all confirmed in the C#.

## Not reviewed

Nothing in the two packages was skipped. Out of scope and only spot-read: the engine's turn sequencing
(when `RollMove` and `AfterSideTurnEnd` run relative to each other), `DamageCmd` targeting, and the powers
owned by other packages that these monsters apply (Ritual, Plating, Minion, Artifact, Intangible, Thorns,
Vigor, Smoggy, Sandpit, Reattach, Swipe, Illusion, Tainted).
