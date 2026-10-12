# Review: core commands (damage, block, creatures, powers, resources, relics, potions, orbs, pets)

Reviewed against HEAD `f807cef`. Rust paths are under `game/crates/`, C# paths under `.reference/src/`.
Line numbers in C# files are those of the raw file (not the `tools/cs` output).

Result in one line: the command layer is a faithful port. I found one divergence that is reachable in
normal play (MEDIUM) and four that are latent or unreachable with today's content (LOW). No HIGH findings.

## Findings

### MEDIUM

#### M1. Potions can be drunk while `CanRemovePotions` is false

- Rust: `sts2-core/src/potion.rs:48` (use is offered with no `can_remove_potions` check) and `:68` (only
  the discard is gated). Reached from the event screen through `sts2-core/src/api.rs:411-413`
  (`is_room_screen()` includes `SelectKind::Event`, `sts2-core/src/exec.rs:142-143`).
- C#: `MegaCrit.Sts2.Core.Nodes.Potions/NPotionPopup.cs:252-256` and `:451-455`. When
  `!Potion.Owner.CanRemovePotions`, both `_useButton` and `_discardButton` are disabled.
- Situation: the player is in `RanwidTheElder`, `TheFutureOfPotions` or `StoneOfAllTime` (each sets
  `Owner.CanRemovePotions = false` in `BeforeEventStarted` and restores it in `OnEventFinished`) and holds
  an `AnyTime` potion: `FruitJuice`, `BloodPotion` or `EntropicBrew`.
- C#: the potion can be neither used nor discarded until the event finishes.
- Rust: `legal_actions()` contains `UsePotion` for that slot (only `DiscardPotion` is withheld), so the
  potion can be drunk while the event's options, which are built from the belt contents, are on screen.
- Not run: this is from reading both sides. A test that opens `RanwidTheElder` with a Fruit Juice in the
  belt and asserts no `Action::UsePotion` in `legal_actions()` would confirm it.
- Fix direction: gate the use branch on `g.player.can_remove_potions` as well. `usable_belt_potions`
  (`potion.rs:158-170`) has the same gap if it is still used anywhere.

### LOW

#### L1. `Actor` of `DamageReceived` and `PowerReceived` history entries is the wrong creature

- Rust: `sts2-core/src/cmd/creature.rs:145` records `DamageReceived` with `actor = dealer`;
  `sts2-core/src/cmd/power.rs:128` and `:184` record `PowerReceived` with `actor = applier`.
- C#: `MegaCrit.Sts2.Core.Combat.History.Entries/DamageReceivedEntry.cs:35` passes `receiver` as the
  actor; `PowerReceivedEntry.cs:29` passes `power.Owner`.
- Situation: any code that filters these two entry kinds by `e.actor`.
- Effect today: none. Every current consumer (`tear_asunder`, `spite`, `gang_up`, `beat_into_shape`,
  `emotion_chip`, `deaths_door`) reads the explicit `result.receiver` / `dealer` / `applier` fields, as the
  C# does. It is a trap for the next port that writes `e.actor == Some(x)` on these kinds, as
  `unmovable_power.rs` already does for `BlockGained` (where the actor is correct).

#### L2. `CreatureCmd.Damage` takes its combat state from the first target; Rust uses the global one

- Rust: `sts2-core/src/cmd/creature.rs:105` (`let in_combat = cx.in_combat()`), and every `RC` hook in
  the function resolves its listeners from the global combat.
- C#: `MegaCrit.Sts2.Core.Commands/CreatureCmd.cs:252` (`combatState = targetList[0].CombatState`). That
  value is passed to every hook in the function and gates `ModifyUnblockedDamageTarget` (`:267`) and
  `AfterDamageGiven` (`:387-390`).
- Situation: a multi-target `Damage` call whose first list element is an enemy already removed from
  combat (`CombatState == null`) while later elements are alive.
- C#: the whole call runs with a null combat state. The hooks see only deck cards, relics and potions, so
  no power (Vulnerable, Intangible, Buffer, Thorns, ...) applies to any target, there is no Osty
  redirection, and `AfterDamageGiven` is skipped.
- Rust: runs the normal in-combat pipeline for the live targets.
- Reachability: I found no C# call site that passes such a stale list (the list-taking callers build it
  from `HittableEnemies` or `Creatures` at call time). A content class that captures an enemy list before
  a kill and reuses it afterwards would confirm it.

#### L3. Orb passives no-op once the orb has left the queue

- Rust: `sts2-core/src/orbs.rs:131-150` snapshots `(uid, id)` and each orb's `passive` begins with
  `let Some(orb) = cx.orb(me).cloned() else { return Ok(()) }`
  (`sts2-content-misc/src/orbs/lightning_orb.rs:81`, `frost_orb.rs:54`, `glass_orb.rs:65`,
  `dark_orb.rs:67`, `plasma_orb.rs:53`).
- C#: `MegaCrit.Sts2.Core.Entities.Orbs/OrbQueue.cs:83` and `:105` iterate `Orbs.ToList()` and call
  `orb.BeforeTurnEndOrbTrigger` / `AfterTurnStartOrbTrigger` on the object whether or not it is still
  queued.
- Situation: during the turn-start or turn-end orb loop, an earlier orb's trigger causes a later orb in
  the snapshot to be removed (evoked, or dropped by `RemoveSlots`).
- C#: the removed orb still fires its passive (Lightning damage, Frost block, Plasma energy).
- Rust: nothing happens for that orb.
- Reachability: no current content removes orbs in reaction to orb passives (`ConsumingShadowPower` evokes
  in `AfterSideTurnEnd`, after the orb loop), so this is unreachable today.

#### L4. Shrinking the potion belt while every slot is full

- Rust: `sts2-core/src/cmd/player.rs:123-127`: with no empty slot the potion in the removed slot is
  silently dropped.
- C#: `MegaCrit.Sts2.Core.Entities.Players/Player.cs:600-610`: `IndexOf(null)` returns -1, `-1 <
  newMaxPotionCount` is true, and `_potionSlots[-1] = ...` throws `ArgumentOutOfRangeException`.
- Reachability: the only caller is `AscensionManager.cs:58` at run start, before a full belt is possible.
  Unreachable; listed only because the two sides differ.

## Checked and found equivalent

- Damage pipeline (`creature.rs:95-177` against `CreatureCmd.cs:240-411`):
  - order: enchantment additive/multiplicative, then additive, multiplicative and cap hooks, then
    `BeforeDamageReceived`, block, `ModifyHpLost` before Osty, target redirection, `ModifyHpLost` after
    Osty, HP loss, overkill spill back to the original target;
  - the pet's hit is absorbed by the owner's block;
  - truncation points: `(int)` on block, HP loss and `WasFullyBlocked`; `decimal.Truncate` when comparing
    for modifier lists;
  - the second pass: `AfterBlockBroken`, `AfterCurrentHpChanged`, `AfterDamageGiven`,
    `AfterDamageReceived` (+Late), with killed targets deferred to one `Kill` call;
  - a dead dealer returns empty results; dead targets are skipped.
- Listener scope of every hook used by these commands (`dispatch.rs` against `Hook.cs`): 37 dispatchers
  compared, all match, including the ones deliberately not behind the combat-ending guard.
- `Creature` internals: `DamageBlockInternal`, `LoseHpInternal` (kill flag, 999,999,999 cap, overkill),
  `GainBlockInternal`, `LoseBlockInternal`, `SetCurrentHpInternal`, `HealInternal` (hook reactivation on
  revive), `SetMaxHpInternal`.
- `AttackCommand.Execute`: early exits, `BeforeAttack`, hit-count hook, per-hit attacker-dead and
  no-target breaks, target refresh per hit (filter is `IsAlive`, not `IsHittable`), single-target collapse,
  random targeting on `CombatTargets` with one `NextInt(0, n)` per hit and none when empty, no-duplicates
  filter, calculated damage per hit, history entry, `AfterAttack`.
- Kill and death: HP-to-zero with hook, `BeforeDeath`, force / max-HP-0 / `ShouldDie` + `ShouldDieLate`,
  pet removal on `Died`, `AfterDeath`, enemy removal (skipping the state removal while performing a move),
  power removal with `AfterRemoved`, primary-enemy death killing secondaries, player death clearing orbs
  and capacity and killing Osty, prevention path with its recursion limit, loss on player death.
- Block gain/loss, heal, set HP, max-HP gain/loss/set, escape, add creature, default stun.
- `PowerCmd`: `Apply<T>`, `Apply(power)`, `ModifyAmount`, `Decrement`, `TickDownDuration`, `Remove`,
  `FindExistingInstanceForStacking`, `SetAmount` clamp, `ShouldRemoveDueToAmount`, `GetTypeForAmount`,
  `SkipNextDurationTick` rule, history entry, hook order.
- Power table flags: a script compared `Type`, `StackType`, `InstanceType`, `AllowNegative` and
  `OwnerIsSecondaryEnemy` for all 257 powers against `gen/tables.rs`. No mismatches; the only rows it
  flagged are the ones where the C# value is a computed getter (the temporary powers' `Type`, and
  `MonologuePower` / `ShrinkPower` `StackType`), which I did not resolve by hand.
- Potion table: rarity, usage, target type and `CanBeGeneratedInCombat` for all 63 ported potions match
  (`FoulPotion`'s target is dynamic and handled by its behaviour).
- `PlayerCmd`: energy, stars and gold gain/lose/set, including clamps and truncation; `EndTurn`.
- `RelicCmd`: obtain (index, grab-bag removal, floor, `AfterObtained`), remove, replace, melt.
- `PotionCmd` and the use flow: procure, discard, `IsValidTarget`, `OnUseWrapper` order
  (remove, `BeforePotionUsed`, effect, history, `AfterPotionUsed`, empty-hand check).
- `OrbCmd` / `OrbQueue`: add/remove slots and the cap of 10, channel (auto slot for orb-less characters,
  evoke-when-full, enqueue, history, hook), evoke next/last with and without dequeue, passive, the
  turn-start and turn-end loops, and the five orbs' values, focus hook use, targeting and RNG.
- Osty: `Summon` (first summon, grow, revive), `AddPet`, `DieForYouPower`, dead Osty staying in allies and
  pets.
- Shared helpers: Vulnerable/Weak multipliers with Paper Phrog, Paper Krane, Cruelty and Debilitate;
  temporary Strength/Dexterity/Focus powers; Doom kill; Reattach; Swipe.
- `dotnet` shims: `Dec` truncation, `Math.Round` half-to-even, `Math.Floor`/`Ceiling`, `(double)decimal`,
  `(decimal)float`, `Enumerable.Sum(float)` accumulating in double, `Rng.NextItem` (no draw when empty)
  and `Shuffle`.

## Not covered

- Content classes other than the orbs, the four pipeline powers I spot-checked (Artifact, Thorns,
  Intangible, Buffer), `DieForYouPower`, `Osty` and the shared helpers. In particular the
  `AttackCommand.BeforeDamage` / `AfterAttackerAnim` callbacks and `AttackContext` users (Fiend Fire,
  Hyperbeam, Dagger Spray, Sweeping Beam, Sovereign Blade, Omnislice, Echoing Slash, five monsters) were
  not compared; any gameplay inside those callbacks lives in the content ports.
- `rust_decimal` rounding of the 29th digit on multiply/divide against .NET. I reasoned about the common
  cases (thirds, `/100`) but did not test long multiplier chains.
- The monster move state machine behind `Stun` (`monster.rs`), including `ResetStateMachine` on removal,
  and combat turn flow, both of which I only read where a command called into them.
- Multiplayer scaling of power amounts and HP, by brief.
- No tests were run; every finding is from reading both sides.
