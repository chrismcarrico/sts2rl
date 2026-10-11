# Notes: necrobinder

128 files: 128 done, 0 blocked. Tests: `crates/sts2/tests/pkg_necrobinder.rs` (118 tests, every class covered, plus a 40-seed random playout over the whole package).
Core requests (none blocking): `port/core_requests/necrobinder.md`.

## Composed from engine pieces instead of calling another content class

Content crates cannot call each other, and the brief says such methods belong in `sts2_core::shared`. These were
small enough to compose from public engine functions, so the classes are done rather than blocked; each has a core
request for a named shared helper.

- `Soul.Create` -> `helpers_necrobinder::soul_create` (cards crate); `Soul.CreateInHand` inline in `pot_of_ghouls.rs`.
- `Osty.CheckMissingWithAnim` -> `helpers_necrobinder::osty_check_missing` (= `Game::is_osty_missing`).
- `DoomPower.DoomKill` / `GetDoomedCreatures` for `EndOfDays` -> a second copy of the body in the cards crate's
  helper (the original is in `doom_power.rs`). **This is duplicated logic**; see core request 1.
- `ReattachPower.DoReattach()` is `pub fn do_reattach` in `reattach_power.rs`, but its only caller
  (`DecimillipedeSegment.ReattachMove`, another package) cannot reach it yet; core request 2.

## Dropped (presentation)

- `ShouldGlowGoldInternal` / `ShouldGlowRedInternal` everywhere, `TriggerAnim`, `WithHitFx`, `WithAttackerAnim`,
  `CardCmd.Preview*`, `Flash()`, `NCombatRoom` calls, `EndOfDays`' missile VFX and wait.
- `DoomPower.PlayVfx` / `StartDoomAnim` / `WaitForTween`, `AmountLabelColor`. `PlayVfx` is the only caller of
  `Monster.OnDieToDoom()` and `ShouldDisappearFromDoom`, so neither is consulted by the ported `DoomKill`.
- `ReattachPower.DoFadeOutOnAllSegments` / `PlayVfxAndThenRemoveNodes`, `SetCreatureIsInteractable`,
  `ShouldScaleInMultiplayer` (single player).
- `Osty`: animator, offsets, SFX, `IsHealthBarVisible`. `BoundPhylactery.SpawnsPets` (reserves a pet node).
- `OblivionPower.AfterCardPlayed`'s `Flash()`; `SleightOfFleshPower`'s empty `CanonicalVars`.

## Decisions and places I was unsure

- **`Misery` power clones** (`ClonePreservingMutability`): ported as a fresh instance with `applier`, `target`,
  `skip_next_duration_tick` and `amount_on_turn_start` copied and `data` / `card` / `cards` empty. In C# the clone
  keeps plain fields and per-instance `DynamicVars` but resets `InitInternalData`; the engine stores all of these
  in `data`, so a debuff that keeps a plain field or var delta there would lose it on the copy. I found no such
  debuff among the ported powers, but could not check unported ones. Also the C# clone still carries
  `_amount == item.Amount` while `BeforePowerAmountChanged` / `BeforeApplied` run; here it is 0 until applied.
- **`player == Owner.Player` in powers** (`CallOfTheVoidPower`, `DemesnePower`, `FriendshipPower`,
  `SentryModePower`, `SpiritOfAshPower`, `SummonNextTurnPower`, `NecroMasteryPower`): `creature(me.owner).is_player`,
  as in the Ironclad port. `card.Owner.Creature == Owner` is `player_creature() == me.owner`.
- **`Creature.PetOwner?.Creature`**: `is_pet` -> the player (single player). `Monster is Osty` is `monster_id() == Osty`.
- **`OblivionPower.Data.amountsForPlayedCards`** is `PowerInst::cards`; a duplicate `Add` panics like the C# throws.
  `Applier?.Player == null` is ported as "the applier is not a player creature".
- **`ForbiddenGrimoirePower`**: writes the run's pending extra rewards directly (event combats keep theirs in
  `AfterCombat::Event`); does nothing in a sandbox combat (no room). Core request 6.
- **`ReattachPower.AfterDeath`**: `SetMoveImmediate(segment.DeadState)` is a lookup of `"DEAD_MOVE"` in the owner's
  graph, skipped if the state does not exist (true while the Decimillipede segments are stubs). Untested until
  those monsters are ported.
- **`TheScythe`**: `CurrentDamage` is not stored separately; it is always `13 + IncreasedDamage` and its setter
  mirrors it into the `Damage` var, so the var is the field. `IncreasedDamage` is `state[0]`. The generated table
  has `Damage = 0` (core request 7); `after_created` sets 13.
- **`Spur`**: `CreatureCmd.Heal(Owner.Osty, ..)` is skipped when there is no Osty at all (a hook reduced the summon
  to 0 and none existed); the C# would dereference null there.
- **`Hang`**: the `powerAmount + num > 999999999` test is done in `i64`.
- **`BoneFlute`**: `GainBlock(creature, DynamicVars.Block, null)` passed as amount + `ValueProp.UNPOWERED` (the var's props).
- **`CaptureSpirit`**: `CreatureCmd.Damage(ctx, target, DamageVar, this)` uses the var's props
  (`Unblockable | Unpowered | Move`) with the player as dealer.
- **`DrainPower`**: `TakeRandom` shuffles the whole filtered list (n-1 draws) even when fewer cards are wanted. `// LAZY:` marked.
- **`CallOfTheVoidPower`**: `GetDistinctForCombat(.., 1, rng).First()` per card, i.e. one whole-pool shuffle per
  generated card; `.First()` on an empty result would throw in C# and panics here.
- **`GlimpseBeyond` / `LegionOfBone`** are multiplayer-only but ported literally (single-player meaning) and tested.
- **Lethality**: `CardPlaysStarted` is counted with `card.ty() == Attack`; the owner check is always true.

## Tests that lean on other packages' stubs

`Soul`, `SweepingGaze`, `EnergyNextTurnPower`, `IntangiblePower` and `DieForYouPower` are still stubs in this
branch. The tests only assert what this package's classes do (power amounts applied, cards created, Osty HP), and
should keep passing once those are ported. Until `DieForYouPower` is ported a dead Osty is dropped from the pet list
(`Game::osty()` returns `None`) and nothing redirects damage to Osty; the cards use `osty()` / `is_osty_alive()`
exactly where the C# uses `Owner.Osty` / `IsOstyAlive`, so both situations are handled.

## C# oddities kept as they are

- `BoneShards` gives no block at all when Osty is missing (the block is inside the Osty check).
- `SicEm` applies `SicEmPower` even without Osty; its own hit never triggers the summon (power applied after).
- `Snap` / `SculptingStrike` offer their keyword choice even when the attack did nothing.
- `RightHandHand` compares the played card's `Resources.EnergyValue`, so a card made free this turn (tested with
  Flatten after an Osty attack) does not bring it back.
- `DoomPower`: only the first doomed creature on the side performs the kill, for all doomed creatures at once;
  `GetDoomedCreatures` does not filter out dead creatures. The player-side turn end passes only the player as
  participant, so Doom on Osty never triggers its own kill.
- `Fetch.HasBeenPlayedThisTurn` compares card instances: a second copy still draws.
