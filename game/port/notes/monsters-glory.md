# Notes: monsters-glory

56 files: 56 done, 0 blocked (25 monsters, 18 encounters, 13 powers).
Tests: `crates/sts2/tests/pkg_monsters_glory.rs` (45 tests; every monster at ascension 0 and 10, every encounter started,
every power exercised).

## Slots other classes use

| Class | Slot | Meaning | Written by |
|---|---|---|---|
| `Axebot` | `state[0]` `HAS_STOCK_OVERRIDE` | `_stockOverrideAmount.HasValue` | `StockPower` (1 on the respawned Axebot) |
| `Axebot` | `state[1]` `STOCK_OVERRIDE_AMOUNT` | `_stockOverrideAmount` | `StockPower` (`Amount - 1`) |
| `ScrollOfBiting` | `state[0]` `STARTER_MOVE_IDX` | `StarterMoveIdx` | `ScrollsOfBitingWeak`, `ScrollsOfBitingNormal` |
| `TestSubject` | `state[0]` `RESPAWNS` | `_respawns` | itself |
| `TestSubject` | move id `RESPAWN_MOVE` | `DeadState` | `AdaptablePower` (`TriggerDeadState()` -> `SetMoveImmediate(DeadState, true)`) |
| `Aeonglass` | `state[1]` `WITHER_UPGRADE_COUNT` | `WitherUpgradeCount` | itself |
| `Fabricator` | `state[0]` | `_lastSpawned` as `MonsterId as i32 + 1` (0 = null) | itself |
| `Queen` / `FrogKnight` | `state[0]` | `_hasAmalgamDied` / `_hasBeetleCharged` | themselves |
| `AdaptablePower` | `data[0]` `IS_REVIVING` | `Data.isReviving` | `TestSubject.RespawnMove` clears it (`DoRevive()`) |
| `DampenPower` | `data[0..4]` | `Data.casters` as a bit set over creature handles (bit `id % 32` of `data[id / 32]`) | `MagiKnight.DampenMove` (`AddCaster`) |
| `DampenPower` | `cards` | `Data.downgradedCardsToOldUpgradeLevels` | itself |
| `NemesisPower` | `data[0]` | `_shouldApplyIntangible` | itself |
| `PossessStrengthPower` / `PossessSpeedPower` | `data[0]`, `data[1]` | whether the dictionary has the player's entry, and its value | themselves |
| `WitheringPresencePower` | `data[0]` | `DynamicVars["CardsLeft"]` as a delta from 6; `target` is `Target` | itself; `Aeonglass` sets `target` |
| `Wither` (card, package cards-shared, still a stub) | `state[0]` | `_fakeUpgradeLevel` | `helpers_monsters_glory::wither_fake_upgrade` |

`FlailKnight` is a plain exported graph (`MysteriousKnight` delegates to it).

## Dropped (presentation)

- Every `GenerateAnimator`, `SetupSkins`, SFX/VFX/camera/music call, `ShouldShowMoveInBestiary`, `TakeDamageSfxType`, `HurtSfx`,
  `DeathSfx`, `HasDeathSfx`, `ShouldFadeAfterDeath`, `AssetPaths`, `Title`, banter lines, encounter camera/background members,
  `FabricatorNormal.SetBotFallPosition` (and with it the whole `AfterAddedToRoom` of `Guardbot`, `Noisebot`, `Stabbot`).
- `Aeonglass.AfterDeath` (`// DROPPED(AfterDeath)`): music parameter.
- `TestSubject.AfterDeath` (`// DROPPED(AfterDeath)`): sprite colour and music; the `Creature.PowerApplied/PowerRemoved`
  handlers (colour while Intangible); `TriggerDeadState`'s animation and music.
- `TestSubject.TriggerDeadState`: `RunState.ExtraFields.TestSubjectKills++`. It only feeds the monster's title
  ("Test Subject #N") through the saved progress; the engine has no such field.
- `TestSubject.ShouldDisappearFromDoom` (`Respawns >= 2`): only read by `DoomPower.PlayVfx`. The trait method
  `should_disappear_from_doom(&self)` has no instance access and the engine never calls it, so the default stays.
- `Queen.Amalgam` (assigned, never read by gameplay), the `creature == Creature` branch of `Queen.AfterDeath`,
  `Queen.BeforeRemovedFromRoom`, `SoulNexus.AfterAddedToRoom/AfterDeath/BeforeRemovedFromRoom` (animation track),
  `TorchHeadAmalgam.OnDieToDoom` (hides light nodes).
- Fields that only feed animations or sounds: `Axebot.ShouldPlaySpawnAnimation`, `MechaKnight.IsWoundUp`,
  `OwlMagistrate.IsFlying`.
- `TestMode.IsOff` blocks (`MagiKnight.MagicBombMove`, `TorchHeadAmalgam.SoulBeamMove`, the bots, `Zapbot`) only position nodes.
- `RampartPower.ShouldScaleInMultiplayer`; `TestSubject.Revive`'s `ScaleHpForMultiplayer` (identity for one player).

## Decisions and places I was unsure

- **`AddBranch` overloads.** `FlailKnight`: `(WarChant, CannotRepeat)`, `(Flail, 2)`, `(Ram, 2)` are weight 1 with
  "cannot repeat" / maxRepeats 2. `ScrollOfBiting`: `(Chomp, CannotRepeat)`, `(Chew, 2)`. `SpectralKnight`:
  `(SoulSlash, 2)`, `(SoulFlame, CannotRepeat)`. `SoulNexus`: three `(state, CannotRepeat, 1f)`. `Fabricator`:
  `(state, CanRepeatForever, () => 1f)` twice (constant lambdas). No cooldown overload is used in this act.
- **`StatusIntent(<ascension value>)`** (`Aeonglass` Wither count 1/2, `TestSubject` Burn count 3/5): `Intent::Status`
  holds a plain `i32`, so these two classes return one of two graphs chosen by `has_ascension(DeadlyEnemies)`.
- **`Fabricator.aggroSpawns` / `defenseSpawns`** are `HashSet<MonsterModel>`; `Where(m != _lastSpawned).ToList()` relies on
  `HashSet` enumerating in insertion order (true for a set that never had a removal): Zapbot, Stabbot / Guardbot, Noisebot.
  `_lastSpawned` is shared by both categories, so only the very last bot built is excluded.
- **`Fabricator.SpawnBot` without an encounter.** C# dereferences `CombatState.Encounter` (null in a bare combat, which
  the game never creates); the port passes the engine's `""` slot and the bot gets no slot.
- **`Queen.AfterAddedToRoom`** does `Enemies.First(c => c.Monster is TorchHeadAmalgam)`, which throws without an amalgam.
  The port panics the same way (`expect`); a Queen can only appear in `QueenBoss`. Tests always use the encounter.
- **`Queen.AfterDeath`** has no `wasRemovalPrevented` check: any death event of an amalgam while the Queen lives sets
  `HasAmalgamDied`. Only `BURN_BRIGHT_FOR_ME_MOVE` is replaced by `ENRAGE_MOVE`; in her two opening moves she finishes
  the opening and the branch then leads to Off With Your Head.
- **`DampenPower.casters`** (`HashSet<Creature>`) is a bit set in `data[0..4]` (creature handles below 128; `assert`ed).
  Only add / contains / remove / "is empty" are used. `MagiKnight` and the power both know the layout because the
  monster calls the power's `AddCaster` (see the core-requests file).
- **`DampenPower.AfterRemoved`** re-upgrades through `CardCmd.Upgrade`, which does nothing once the combat is ending
  (`CombatManager.IsEnding`). So when the last caster is also the last enemy the combat copies stay downgraded; that is
  the C# behaviour and it has no effect after combat. The test keeps another enemy alive.
- **`PossessStrengthPower` / `PossessSpeedPower`**: `Dictionary<Creature, decimal>` keyed by player creatures becomes
  "has entry" + an `i32`. The hook's `amount` is a `decimal`; it is truncated when recorded. Every amount that reaches
  the hook today is a whole number. If a fractional modifier of power amounts is ever added, the stolen total would
  need a `Dec` slot.
- **`WitheringPresencePower`**: `cardPlay.Card.Owner == Target.Player` is "the power's target is the player creature"
  (a pet's `Player` is null). `Target` unset would be a null dereference in C#; the port `expect`s it. `Aeonglass`
  applies one instance per opponent creature, pets included (`GetOpponentsOf`), each with amount 6.
- **`Wither.FakeUpgrade()`** is ported in `helpers_monsters_glory::wither_fake_upgrade` (`state[0] += 1`,
  `Damage += 3`), because `Aeonglass` calls it and `Wither` belongs to another package that is still a stub.
  `WasJustUpgraded` (display) is not tracked.
- **`StockPower`** builds the Axebot with `combat::create_creature` + `CreatureCmd::add_created` so that the stock
  override is set before the first move is rolled (same pattern as `InfestedPower`).
- **`AdaptablePower` / `PainfulStabsPower`** return `false` from `ShouldCreatureBeRemovedFromCombatAfterDeath` for their
  owner, so a creature holding either stays in the room when it dies. `TestSubject.RespawnMove` removes both in the
  third form, so the final death removes the body normally (tested: the combat ends).
- **`NemesisPower`** toggles at the end of every side turn its owner takes part in; applied during `RespawnMove`, it
  fires the same enemy turn, so the third form is Intangible on the player's first turn against it.
- **`TheForgotten`**: `SingleAttackIntent(() => DreadDamage)` is `Amt::Dyn`; the move also reads the value when it
  attacks. Dexterity does not otherwise add to attack damage.
- **`SlimedBerserker.LeechingHugMove`** applies Weak with a null applier (kept).
- **`KnightsElite`** passes slot names ("first", "second", "third") but declares no `Slots`; the creatures have no slot index.

## C# behaviour that looks odd and is preserved

- `Axebot.BootUpMove` gives `BootUpStrGain * (2 - StockAmount)` Strength: 0 for a fresh Axebot (which never boots up
  anyway, its first move is the uppercut), one gain after the first death, two after the second.
- `TestSubject`'s `MULTI_CLAW_MOVE` follows itself for ever; the hit count grows by one per use.
- `OwlMagistrate.PeckAssaultDamage`, `SoulNexus.MaelstromRepeat`, `TorchHeadAmalgam.SoulBeamDamage`, the two
  `DebilitatingSmog*StealAmount`s and `Queen`'s Burn Bright strength are `GetValueIfAscension` with equal values on both
  sides; kept as written.
- `LivingShield` rolls its next move while the turret still lives, so it slams once more after the turret dies.
- `FrogKnight` compares against `MaxHp / 2` with integer division: exactly half is not "below half".
