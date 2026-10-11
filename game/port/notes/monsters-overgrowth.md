# Notes: monsters-overgrowth

54 files ported in this pass: 54 done, 0 blocked (28 monsters, 20 encounters, 6 powers).
Tests: `crates/sts2/tests/pkg_monsters_overgrowth.rs` (`Wriggler` is also covered by `pkg_monsters_misc.rs`).

## Slots other classes use

| Class | Slot | Meaning | Written by |
|---|---|---|---|
| `Wriggler` | `state[0]` `START_STUNNED` | `StartStunned` | `InfestedPower` (1), `DenseVegetationEventEncounter` (0) |
| `Inklet` | `state[0]` `MIDDLE_INKLET` | `MiddleInklet` | `InkletsNormal` |
| `KinFollower` | `state[0]` `STARTS_WITH_DANCE` | `StartsWithDance` | `TheKinBoss` |
| `CeremonialBeast` | `state[0]` `IS_IN_SECOND_PHASE` | `IsInSecondPhase` | `PlowPower` (`SetStunned()`) |
| `SlowPower` | `data[0]` | `DynamicVars["SlowAmount"]` (canonical base 0) | itself |

## Dropped (presentation)

- Every `SetupSkins`, `GenerateAnimator`, SFX/VFX/camera call, `ShouldShowMoveInBestiary`, `GenerateBestiaryMoveList`,
  `TakeDamageSfxType`, `ShouldFadeAfterDeath`, `HasPhobiaSpineSkin`, `AssetPaths`, encounter camera/background members.
- `KinPriest.AfterDeath` (`// DROPPED(AfterDeath)`): music parameter and the followers-death speech line; `_speechUsed`.
- `Vantom.AfterDeath` (`// DROPPED(AfterDeath)`): music parameter. `Vantom.ScaleTo` / `_scaleTween` (called by `ShrinkPower`).
- `SlowPower.AfterModifyingDamageAmount` (`// DROPPED(AfterModifyingDamageAmount)`): only `Flash()`.
- Fields that only feed the animator: `CrossbowRubyRaider._isCrossbowReloaded`, `FuzzyWurmCrawler._isPuffed`,
  `CubexConstruct._isBurrowed` / `_isCharging` (+ `OnHpChanged`, `BeforeRemovedFromRoom`: a looping SFX),
  `CeremonialBeast._isStunnedByPlowRemoval` / `_inMidCharge`, `SnappingJaxfruit.AfterAddedToRoom` / `BeforeRemovedFromRoom`.
- `TestMode.IsOff` blocks in moves (`BygoneEffigy`, `Flyconid`, `FuzzyWurmCrawler`, `KinFollower`, `LeafSlimeM`,
  `TwigSlimeM`, `SnappingJaxfruit`, `Vantom`, `InfestedPower`) only position nodes, set animations or music.
- `GetScaledAmountForMultiplayer` / `ShouldScaleInMultiplayer` (`SlipperyPower`, `PlowPower`).

## Decisions and places I was unsure

- **Unreachable states.** `Inklet` builds an `INIT_RAND` branch state that nothing leads to and that is not in the
  state list; it is left out of the graph. `PhrogParasite` builds a `RAND` state that nothing leads to; it is in the
  graph but unreachable. `CeremonialBeast` has a `STUN_MOVE` state (must-perform-once, follows into Beast Cry) that
  nothing leads to: `PlowPower` stuns through `CreatureCmd.Stun` with a fresh `STUNNED` state instead. It is kept in
  the graph; the performed stun shows up as the engine's `STUNNED` move.
- **`AddBranch` overloads.** `(state, int, MoveRepeatType)` is a *cooldown* (`Flyconid`: 3 and 2);
  `(state, int)` is *maxRepeats* (`TwigSlimeM`: 2); `(state, MoveRepeatType, () => w)` lambdas are constant weights
  (`Fogmog`: 0.4 / 0.6).
- **`DebuffIntent(strong: true)`** (`ShrinkerBeetle`) is `Intent::Debuff`.
- **`InfestedPower`** builds the Wrigglers with `combat::create_creature` + `CreatureCmd::add_created` so that
  `StartStunned` is set before the first move is rolled (see the core-requests file). The power is applied with
  amount 4 although its stack type is Single; the amount stays 4 and is never read.
- **`PlowPower`**: `GetPowerInstances<TemporaryStrengthPower>()` is "powers whose table `base` is
  `PowerBase::TemporaryStrength`". For any owner other than a Ceremonial Beast it uses the plain stun.
- **`Wriggler`** needs an encounter: `Creature.SlotName` picks its first move, and with no matching slot the C#
  conditional state throws ("No valid next state"); so does the port (panic). It can only appear in
  `PhrogParasiteElite` and `DenseVegetationEventEncounter`, which both have the four slots.
- **`SlowPower`** counts every finished card play of anyone (no owner check in C#), and the multiplier only applies
  to powered attacks against its owner.
- **`RubyRaidersNormal`** relies on `Dictionary.Keys` enumerating in insertion order (true for a dictionary that
  never had a removal); ported as an ordered array.
- **`SlitheringStranglerNormal`**: `Rng.NextItem(Enum.GetValues<SecondaryEnemyType>())` is one draw over three values
  in declaration order; the SmallSlimes case draws twice from the same two-element list (duplicates allowed).
- **`SlimesWeak`**: the second small slime is `NextItem` over the one remaining element, which still draws.

## C# behaviour that looks odd and is preserved

- **`CubexConstruct` starts without its 13 block.** `AfterAddedToRoom` runs from `StartCombatInternal` before
  `IsInProgress` is set, and `CreatureCmd.GainBlock` returns early on `IsOverOrEnding` (which is true whenever the
  combat is not in progress). Artifact is still applied. A Cubex Construct added to a running combat gets the block.
  The test asserts both. (If the live game shows 13 block on turn 1, the decompiled guard is not what runs and the
  engine's `gain_block` guard needs another look; I could not check that.)
- **`Flyconid` can break its own cooldowns.** After `..., FRAIL_SPORES, SMASH` with Vulnerable Spores used within the
  last three moves, all three branch weights are 0; `NextFloat(0)` returns 0 and `RandomBranchState.GetNextState`
  returns the first branch (Vulnerable Spores). The engine does the same; the test covers that dead end.
- `PhrogParasite`'s move order is fixed (Infect, Lash, ...) although the class builds a random branch state.
- `TrackerRubyRaider` applies Frail once and then only attacks; `KinFollower` at slot1 opens with Power Dance.
- `BygoneEffigy`'s `SLEEP_MOVE_2` is never reached.
- `TheAdversary*`/`Vantom`/`KinFollower` `AscValue`s with identical values on both sides are kept as written.
