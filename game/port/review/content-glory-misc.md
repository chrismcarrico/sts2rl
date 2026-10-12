# Content review: `monsters-glory` and `misc`

Reviewer pass over all 143 files (56 `monsters-glory`, 87 `misc`): Rust body compared with the C# header statement by
statement; engine functions and C# base classes read where behaviour mattered (`monster.rs`, `potion.rs`,
`cmd/card.rs` enchant/afflict, `cmd/attack.rs`, `cmd/creature.rs` add/heal, `cmd/card_pile.rs` shuffle/add,
`cmd/power.rs` new_instance/apply_instance; C# `MonsterModel`, `MonsterMoveStateMachine`, `EncounterModel.GetNextSlot`,
`CombatManager.AddCreature/AfterCreatureAdded`, `CreatureCmd.Add/Heal/Kill`, `PotionModel.OnUseWrapper`,
`EnchantmentModel`, `AfflictionModel`, `CardCmd.Enchant/Afflict/Upgrade/Downgrade`, `CardPileCmd.Add/Shuffle`,
`AttackCommand.Execute`, `PlayerCombatState.AllCards`, `CardModel.GetKeywordsWithSources`).

No test was run (nothing needed confirming by execution).

## Findings

**None of severity HIGH, MEDIUM or LOW.** I found no class in either package whose port behaves differently from
the C# in a way I could make concrete.

Things checked specifically and found equal:

- Monster HP (min/max, ascension level and values) for all 25 monsters against `gen/tables.rs`.
- Every move's damage, hit count, block, power amounts and appliers (including the deliberate `null` appliers:
  `DevotedSculptor` Ritual, `Axebot` Stock, `SlimedBerserker` Weak, `TheLost`/`TheForgotten` Possess powers).
- Move graphs: initial state, follow-ups, conditional branches, `MustPerformOnceBeforeTransitioning` (`TestSubject`
  `RESPAWN_MOVE`), random branches. All `AddBranch(state, int)` uses in this act are the max-repeats overload
  (`FlailKnight` 2/2, `ScrollOfBiting` 2, `SpectralKnight` 2) and are ported with `branch_times`; the
  `CannotRepeat` / `CanRepeatForever` ones with weight 1. No cooldown overload occurs.
- Instance-dependent graphs: `Axebot` (override -> starts at `BOOT_UP_MOVE`), `ScrollOfBiting` (`StarterMoveIdx % 3`),
  `Aeonglass` / `TestSubject` (two graphs only to carry the ascension status count).
- `Spawn::with` slots: `ScrollOfBiting::STARTER_MOVE_IDX` = slot 0 on both sides; `StockPower` writes
  `Axebot` slots 0/1 with the same meaning the monster reads, before `add_created` (so the graph choice and
  `AfterAddedToRoom` see them, as in C# where the fields are set before `CreatureCmd.Add`).
- `Fabricator`: spawn order defensive then aggro, `HashSet` insertion order (Guardbot, Noisebot / Zapbot, Stabbot),
  shared `_lastSpawned`, one `MonsterAi.NextItem` per spawn (a one-element list still draws), `GetNextSlot`,
  Minion applied by the Fabricator. `CanFabricate` counts alive teammates including itself (`GetTeammatesOf` is the
  whole side in both).
- `TestSubject` / `AdaptablePower` / `PainfulStabsPower` / `NemesisPower`: revive flow, `DoRevive`, form HP, the
  powers added/removed per respawn, `ShouldAllowHitting`, removal-after-death rules, forced `SetMoveImmediate`.
- `Queen.AfterDeath` (no `wasRemovalPrevented` check, only replaces `BURN_BRIGHT_FOR_ME_MOVE`), `Aeonglass`
  (`WitheringPresencePower` instance per opponent with `Target`, Artifact 3, Wither fake upgrades and the
  `AfterCardGeneratedForCombat` catch-up), `MagiKnight`/`DampenPower` (caster set, downgrade/re-upgrade lists).
- Encounters: monster lists, order, slots, RNG draw (`Rng.NextInt(3)` once in both Scroll encounters), table
  entries (room type, weak flag, tags, slots).
- Potions: rarity / usage / target type / `CanBeGeneratedInCombat` / vars for all 48 against `gen/tables.rs`;
  RNG streams (`CombatCardGeneration` for the card potions and Orobic Acid, in Attack/Skill/Power order;
  `CombatEnergyCosts.NextInt(4)` per eligible card for Snecko Oil; `CombatPotionGeneration` for Entropic Brew);
  selection bounds (Gambler's Brew 0..999999999, Droplet / Liquid Memories / Touch of Insanity exactly 1,
  choose-a-card screens skippable); `FoulPotion`'s dynamic target type and three branches; `FairyInABottle`'s
  `ShouldDie` / `AfterPreventingDeath` -> `OnUseWrapper`.
- Enchantments: `CanEnchantCardType` / extra `CanEnchant` conditions (the base conditions are in
  `CardCmd::can_enchant` and match `EnchantmentModel.CanEnchant`), additive vs multiplicative damage/block hooks,
  play count, `OnEnchant` keyword/cost changes, per-instance state (`Glam`, `Momentum`) and `Status`
  (`Sown`, `Swift`, `Vigorous`, `Glam`), `ShouldStartAtBottomOfDrawPile`.
- Afflictions: stackable flags (Galvanized, Tainted), `Tainted.CanAfflictCardType`, `Hexed.AfterCardEnteredCombat`;
  no affliction overrides `CanAfflictUnplayableCards`.
- Misc powers: `GigantificationPower`'s command tracking (hooks are strictly paired in `AttackCommand::execute`,
  so the depth counter identifies the recorded command), `DuplicationPower`, `ClarityPower`, `RadiancePower`,
  `RegenPower`, `DemisePower`, `TaintedPower`, the three `temporary_power!` subclasses (sign flag matches
  `IsPositive`).

## Files reviewed with no finding

### monsters-glory (56)

Monsters (25): `aeonglass`, `axebot`, `devoted_sculptor`, `fabricator`, `flail_knight`, `frog_knight`, `globe_head`,
`guardbot`, `living_shield`, `magi_knight`, `mecha_knight`, `noisebot`, `owl_magistrate`, `queen`, `scroll_of_biting`,
`slimed_berserker`, `soul_nexus`, `spectral_knight`, `stabbot`, `test_subject`, `the_forgotten`, `the_lost`,
`torch_head_amalgam`, `turret_operator`, `zapbot`.

Encounters (18): `aeonglass_boss`, `axebots_normal`, `construct_menagerie_normal`, `devoted_sculptor_weak`,
`fabricator_normal`, `frog_knight_normal`, `globe_head_normal`, `knights_elite`, `mecha_knight_elite`,
`owl_magistrate_normal`, `queen_boss`, `scrolls_of_biting_normal`, `scrolls_of_biting_weak`,
`slimed_berserker_normal`, `soul_nexus_elite`, `test_subject_boss`, `the_lost_and_forgotten_normal`,
`turret_operator_weak`.

Powers (13): `adaptable_power`, `dampen_power`, `enrage_power`, `high_voltage_power`, `nemesis_power`,
`painful_stabs_power`, `paper_cuts_power`, `possess_speed_power`, `possess_strength_power`, `rampart_power`,
`soar_power`, `stock_power`, `withering_presence_power`.

### misc (87)

Potions (48): `attack_potion`, `beetle_juice`, `blessing_of_the_forge`, `block_potion`, `bottled_potential`,
`clarity`, `colorless_potion`, `cure_all`, `dexterity_potion`, `distilled_chaos`, `droplet_of_precognition`,
`duplicator`, `energy_potion`, `entropic_brew`, `explosive_ampoule`, `fairy_in_a_bottle`, `fire_potion`,
`flex_potion`, `fortifier`, `foul_potion`, `fruit_juice`, `fysh_oil`, `gamblers_brew`, `gigantification_potion`,
`glowwater_potion`, `heart_of_iron`, `liquid_bronze`, `liquid_memories`, `lucky_tonic`, `mazaleths_gift`,
`orobic_acid`, `potion_of_binding`, `potion_shaped_rock`, `powdered_demise`, `power_potion`, `radiant_tincture`,
`regen_potion`, `shackling_potion`, `ship_in_a_bottle`, `skill_potion`, `snecko_oil`, `speed_potion`,
`stable_serum`, `strength_potion`, `swift_potion`, `touch_of_insanity`, `vulnerable_potion`, `weak_potion`.

Enchantments (22): `adroit`, `clone`, `corrupted`, `glam`, `goopy`, `imbued`, `inky`, `instinct`, `momentum`,
`nimble` (current version, calling `card_b(id).gains_block(g, card)`), `perfect_fit`, `royally_approved`, `sharp`,
`slither`, `slumbering_essence`, `souls_power`, `sown`, `spiral`, `steady`, `swift`, `tezcataras_ember`, `vigorous`.

Afflictions (7): `bound`, `entangled`, `galvanized`, `hexed`, `ringing`, `smog`, `tainted`.

Powers (10): `clarity_power`, `demise_power`, `duplication_power`, `flex_potion_power`, `gigantification_power`,
`radiance_power`, `regen_power`, `shackling_potion_power`, `speed_potion_power`, `tainted_power`.

## Verdicts on the porter's unsure items

### monsters-glory

| Item | Verdict |
|---|---|
| `AddBranch` overloads | Correct. Every int overload here is max-repeats; no cooldown overload is used. |
| `StatusIntent(<ascension value>)` via two graphs | Correct; the two graphs differ only in the displayed count. |
| `Fabricator` `HashSet` order and shared `_lastSpawned` | Correct (insertion order; only the very last bot built is excluded, across both categories). |
| `Fabricator.SpawnBot` without an encounter | Unreachable in the game; port returns the empty slot instead of a null dereference. Fine. |
| `Queen.AfterAddedToRoom` throwing without an amalgam | Matches C# (`First` throws). |
| `Queen.AfterDeath` | Correct as described: no removal-prevented check, only Burn Bright is replaced, `SetMoveImmediate` not forced. |
| `DampenPower.casters` as a bit set | Correct. The creature arena is truncated per combat, so handles stay far below 128. |
| `DampenPower.AfterRemoved` when combat is ending | Matches C# (`CardCmd.Upgrade` returns on `IsEnding`). |
| `PossessStrength/SpeedPower` dictionary as flag + `i32` | Correct for one player and whole-number amounts; the truncation caveat is real but unreachable today. |
| `WitheringPresencePower` owner check | Correct: a pet's `Player` is null, so only the instance targeting the player creature counts card plays. |
| `Wither.FakeUpgrade()` in the helper | Correct, and identical to the now-ported `wither::fake_upgrade` (same slot 0, +3 Damage). The note calling `Wither` a stub is stale. |
| `StockPower` creating the Axebot before adding it | Correct; needed so the override is set before `SetUpForCombat` / `AfterAddedToRoom`. |
| `AdaptablePower` / `PainfulStabsPower` keeping the body in combat | Matches C#. |
| `NemesisPower` toggling the same enemy turn it is applied | Matches C# (the hook has no "applied this turn" guard). |
| `TheForgotten` dynamic Dread damage | Correct (intent and move both read base + own Dexterity). |
| `SlimedBerserker` Weak with a null applier | Matches C#. |
| `KnightsElite` slot names without declared `Slots` | Matches C#; the table has no slots for this encounter. |
| Dropped `TestSubject.ShouldDisappearFromDoom`, `TestSubjectKills` | Presentation / title only; agreed. |

### misc

| Item | Verdict |
|---|---|
| "Blocked" `FairyInABottle` and `FoulPotion` | Stale. Both files are `PORT-STATUS: done` now: the fairy calls `PotionCmd::on_use_wrapper`, the Foul Potion calls `event::foul_potion_thrown`. Both match the C#. |
| Afflictions and `Clone` being empty classes | Correct; the C# classes are empty too. |
| `GigantificationPower.commandToModify` as flag + card + depth | Equivalent: `BeforeAttack`/`AfterAttack` are strictly paired and nested. Applied mid-attack the counter is offset by one but comparisons stay relative, as the note says. |
| `GigantificationPower` tripling powered damage of a non-Attack card without being consumed | Matches C# literally. |
| `Inky.OnPlay` with a null target | Matches C# (throws unless combat is ending). |
| `Goopy` deck-version increment panicking without a deck enchantment | Matches C# (null dereference). |
| `PerfectFit` editing `shuffle_scratch` | Correct for the non-initial shuffle, which is the only case the class handles. |
| `Imbued` using `combat().turn_number` | Per the brief's mapping; correct. |
| `FoulPotion` room checks | Reasonable reading. The C# additionally requires the merchant inventory screen to be closed (UI state with no engine counterpart); not a concrete difference in what the player can do. |
| `EntropicBrew` using the out-of-combat factory and panicking on a null pick | Matches C#. |
| `BottledPotential` hand snapshot | Correct: `CardPileCmd.Add` copies the cards into its results list before moving any. |
| `PotionOfBinding` crossed vars, `FoulPotion` hitting the player, `Glam` never reset | Preserved C# behaviour; agreed. |
| `Adroit.RecalculateValues` folded into `on_play` | Equivalent (no enchantment is stackable, so `Amount` never changes after enchanting). |
| Engine observation: `CardCmd::afflict` not recalculating on first application | True but without effect: only `Adroit` overrides `RecalculateValues` and it does not depend on afflictions. |
| Engine observation: `CardCmd::enchant` skipping `FinalizeUpgradeInternal` and run history | Preview state and run history only; agreed. |

## Not reviewed

Nothing was skipped. Engine behaviour outside the functions listed at the top (for example the hook dispatch order
for powers of dead creatures, or `temporary_power!` internals) was taken as given rather than re-audited.
