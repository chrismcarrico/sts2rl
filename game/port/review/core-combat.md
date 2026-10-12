# Review: core combat loop and monster state machine

Scope: `crates/sts2-core/src/combat.rs`, `monster.rs`, combat parts of `state.rs` / `query.rs` /
`api.rs`, plus the kill / add / escape paths in `cmd/creature.rs` that the loop depends on.
Compared against `CombatManager.cs`, `CombatState.cs`, `Creature.cs`, `PlayerCombatState.cs`,
`MonsterModel.cs`, `EncounterModel.cs`, `CombatRoom.cs`, the four move-state-machine classes,
`ActionExecutor.cs` / `GameAction.cs` / `PlayCardAction.cs` / `EndPlayerTurnAction.cs` /
`ReadyToBeginEnemyTurnAction.cs`, and `CreatureCmd.cs` (Add / Kill / Escape / Stun).

Method: reading only; no tests were run.

**Result: no HIGH or MEDIUM findings.** The turn loop, setup order, win/lose check points, enemy
turn loop, state machine and RNG streams match the C#. Five LOW findings follow.

Paths: Rust under `game/crates/`, C# under `.reference/src/`.

---

## LOW

### L1. `ready_to_end_turn` is cleared at the wrong point and only consumed once per root

- Rust: `sts2-core/src/combat.rs:616` (cleared at the top of `end_player_turn`),
  `combat.rs:863-869` (`end_turn_if_requested`, called once from `api.rs:490`),
  `cmd/player.rs:10-14` (sets the flag unconditionally).
- C#: `MegaCrit.Sts2.Core.Combat/CombatManager.cs:468` (`_playersReadyToEndTurn.Clear()` at each
  player `StartTurn`), `:681-711` (`SetReadyToEndTurn`: no-op if already ready; deferred while
  `_inPlayerTurnSetup`), `:719-732` (`ReleaseDeferredEndTurnTransitionIfNeeded` at the end of
  every `StartTurn`), `MegaCrit.Sts2.Core.Commands/PlayerCmd.cs:288`.

Two differences:

1. **Not re-checked after a nested turn start.** C# releases the deferred end-turn at the end of
   every player `StartTurn`. Rust checks once, after the root.
   Situation: `MayhemPower` (auto-plays the top of the draw pile in `AfterAutoPrePlayPhaseEntered`)
   with `VoidForm` on top at the start of turn N+1 and another `VoidForm` on top at the start of
   turn N+2.
   - C#: turn N+1 ends immediately, enemy turn, turn N+2 ends immediately, enemy turn, turn N+3.
   - Rust: the player ends turn N (root `EndTurn`). Turn N+1 starts inside that root, sets the
     flag, and `end_turn_if_requested` ends it. That nested `end_player_turn` starts turn N+2,
     which sets the flag again, and nothing re-checks it. The player gets a normal Play phase in
     turn N+2 with the flag still set. The first action taken (even a card play) is then followed
     by `end_turn_if_requested` and ends the turn.
2. **Flag set during end-of-turn or the enemy turn leaks into the next turn.** In C# a
   `PlayerCmd.EndTurn` between "player ended turn" and the next player `StartTurn` is a no-op
   (already ready) and the set is cleared at `StartTurn`. In Rust the flag is cleared *before*
   phase one, so such a call would set it and the next player turn would end as soon as the root
   returns. I found no content that reaches this today: `StampedePower` only plays Attacks, and
   `IAmInvincible` / `HowlFromBeyond` play themselves. It is latent.

Fix shape: clear the flag where C# does (player-side `start_turn`, after `BeforeSideTurnStart`),
ignore `end_turn` while the turn is already ending, and loop `end_turn_if_requested` until the
flag is clear.

### L2. Default gold proportion divides by spawned creatures; C# divides by distinct monster types

- Rust: `sts2-core/src/combat.rs:193-195` (`spawned_enemy_count += 1` per enemy creature),
  `combat.rs:819-822` (`1 - escaped / spawned_enemy_count`).
- C#: `MegaCrit.Sts2.Core.Models/EncounterModel.cs:401-417` (`OnCreatureSpawned` adds
  `creature.Monster.CanonicalInstance` only if not already in `_spawnedEnemies`), `:373-376`
  (`1f - EscapedCreatures.Count / SpawnedEnemies.Count`).

`SpawnedEnemies` is a list of distinct canonical monster models, so its count is the number of
monster *types* seen, not creatures.

Situation: an encounter with two creatures of the same type where one escapes. C# gives
`1 - 1/1 = 0` (no gold). Rust gives `1 - 1/2 = 0.5`.

Unreachable today: the only escapers are `ThievingHopper` (only in `ThievingHopperWeak`, one
creature), `FatGremlin` (`GremlinMercNormal` overrides the formula) and the Battleworn Dummy
power. In each case both counts are 1.

### L3. `AfterSideTurnStart` participants are recomputed instead of using the `StartTurn` snapshot

- Rust: `sts2-core/src/combat.rs:521-525` (`rest_of_start_turn` rebuilds `creatures` from the
  current side list); the snapshot is taken at `combat.rs:448`.
- C#: `MegaCrit.Sts2.Core.Combat/CombatManager.cs:439/444` (`creaturesStartingTurn` captured
  once), `:522` (the same list passed to `Hook.AfterSideTurnStart`).

Situation: a creature joins the side between the top of `StartTurn` and `AfterSideTurnStart`.
Examples: `BoundPhylactery.AfterEnergyResetLate` or `SummonNextTurnPower.AfterPlayerTurnStart`
summoning Osty on the player side; `InfestedPower` / `StockPower` / `SurprisePower` `AfterDeath`
spawns if an enemy dies during enemy-side `BeforeSideTurnStart`.
- C#: the new creature is not in `participants`, so its powers that test
  `participants.Contains(Owner)` (`PlatingPower`, `PoisonPower`, `BlurPower`, `SlowPower`, …) do
  nothing this turn.
- Rust: the new creature is in `participants`, so they fire.

The other per-creature loops in `start_turn` use the snapshot correctly. I did not find a
combination that changes an outcome today; it needs a freshly added creature that already
carries one of those powers. To confirm: summon a monster with `PlatingPower` from an `AfterDeath`
triggered inside enemy `BeforeSideTurnStart` and compare Plating after the turn start.

Fix: pass the snapshot from `start_turn` into `rest_of_start_turn` / `Deferred::RestOfStartTurn`.

### L4. Enemy list is not re-sorted when a creature has a slot name that is not in `Encounter.Slots`

- Rust: `sts2-core/src/combat.rs:242-244` (`if g.creature(c).slot >= 0`), `combat.rs:125-130`
  (an unknown name, including `""`, becomes `-1`).
- C#: `MegaCrit.Sts2.Core.Combat/CombatManager.cs:845` (`if (creature.SlotName != null)`),
  `MegaCrit.Sts2.Core.Combat/CombatState.cs:495-501` (sort key `Slots.IndexOf(SlotName)`, `-1`
  for unknown names).

Situation: `CreatureCmd.Add(..., slotName: "")` in an encounter that has slots. `"" ` is what
`GetNextSlot` returns when every slot is taken (`EncounterModel.cs:245`), and `Fabricator.SpawnBot`
passes it through unguarded.
- C#: the name is non-null, so the list is sorted and the new creature (key `-1`) moves to the
  **front** of `Enemies`. It acts first and is first in enemy iteration order.
- Rust: no sort; the creature stays at the **end**.

Not reachable in normal play: `Fabricator.CanFabricate` keeps bots within the four bot slots, and
`LivingFog` / `TwoTailedRat` check for an empty slot name first.

### L5. `CreatureId` is a `u8` and creature slots are never reused within a combat

- Rust: `sts2-core/src/combat.rs:161-189` (`g.creatures.push(...)`, then
  `CreatureId((g.creatures.len() - 1) as u8)`), `state.rs:21`; slots are only released in
  `dispose` (`combat.rs:830`).
- C#: creatures are objects; there is no limit.

Situation: a combat that creates more than 255 creatures. The 256th id silently wraps to
`CreatureId(0)`, which is the player. Removed and dead creatures still occupy a slot.

Needs an extremely long stall against a summoner (Fabricator, repeated Osty summons). Not normal
play, but an RL agent can stall; an assert on overflow would at least make it loud.

---

## Checked and found equivalent

- **Setup order.** Player added (combat id 0); monsters created and added interleaved in
  `MonstersWithSlots` order; HP via `SetUniqueMonsterHpValue` on `Niche` (ascending candidate
  order matches the `HashSet<int>` enumeration; the fallback `NextInt(min, max+1)` matches);
  `IsStarting`; deck cloned into draw; `UnstableShuffle` on the `Shuffle` stream then
  `ModifyShuffleOrder(isInitialShuffle)`; `SetUpForCombat` + slot sort per creature;
  `AfterRoomEntered`; `AfterAddedToRoom` + initial `RollMove` per creature; `IsInProgress`;
  `BeforeCombatStart`; first `StartTurn`.
- **Encounter seed.** `(uint)((int)Seed + TotalFloor + GetDeterministicHashCode(Id.Entry))` matches.
  The per-monster `MonsterModel.Rng` is only used for skins.
- **Player turn.** `BeforeTurnStart` (`AmountOnTurnStart`), `BeforeSideTurnStart`, enemy re-roll
  (skipped on extra turns), block clear (skipped for the player on turn 1, not for pets),
  `AfterBlockCleared`, energy reset/add, `AfterEnergyReset`, `BeforeHandDraw`, `ModifyHandDraw`,
  bottom-of-draw enchantments then innate to top, the turn-1 max/min clamp, draw,
  `AfterPlayerTurnStart`, `AfterSideTurnStart` (+Late), orb turn start, AutoPrePlay, win check.
- **End of turn.** AutoPostPlay, `BeforeTurnEnd` (three stages), win check, orb `BeforeTurnEnd`,
  ethereal exhaust before turn-end-in-hand effects, `BeforeFlush`, win check, flush/retain,
  `AfterFlush`, `EndOfTurnCleanup`, `AfterTurnEnd`, extra-turn evaluation, `SwitchSides`
  (round and turn counters, `SpawnedThisTurn` reset), `AfterTakingExtraTurn`.
- **Enemy turn.** Snapshot of `Enemies`, `ContainsCreature` check, `SpawnedThisTurn` skip, win
  check after every monster, `EndEnemyTurnInternal` (`BeforeTurnEnd`, cleanup, `AfterTurnEnd`),
  win check, `IsEnding` gate before switching sides. Dead-but-kept monsters still act, as in C#.
- **Win/lose.** Pending loss takes priority; `IsEnding` (alive primary enemies, then
  `ShouldStopCombatFromEnding`); the executor's post-action check (not after end-turn actions);
  `EndCombatInternal` order (revive, `AfterCombatEnd`, history clear, gold proportion, player
  cleanup, `AfterCombatVictory`).
- **Kill / Add / Escape.** Deferred state removal while `IsPerformingMove`; minion sweep when the
  last primary enemy dies; pet removal; `Add` ordering and the roll only when the current side is
  the player's.
- **State machine.** `FindNextMoveState` gating (`CanTransitionAway`, `_performedFirstMove`);
  first-loggable-state logging; `RandomBranchState` weights, repeat rules, cooldown, float-sum and
  draw on `MonsterAi`; conditional branches; `SetMoveImmediate` / `forceTransition`; stun
  injection (`MustPerformOnceBeforeTransitioning`, follow-up defaulting to the last logged state,
  refusal when the current move cannot be left); `PerformMove` and post-move removal. The single
  per-monster `performed_at_least_once` flag is equivalent to the per-`MoveState` flag, because
  `NextMove` is always the current state and the flag is reset on every `SetCurrentState`.
- **Intents.** `GetSingleDamage` = `max(0, (int)ModifyDamage(..., ValueProp.Move, All))`; multi =
  single × repeats. Display only.
- **Choice at a pause.** The executor also runs `CheckWinCondition` when an action pauses for a
  player choice. This cannot end combat in practice because `CardSelectCmd` does not raise a
  choice while `IsEnding`, and the Rust selection commands have the same guard.

## Not covered

- Hook dispatch internals (listener order, `still_listening`, the `IsOverOrEnding` gate) beyond
  how the combat loop calls them.
- `CardModel.OnPlayWrapper` / `SpendResources`, `CardPileCmd.Draw` and shuffle-on-empty, orbs,
  potions.
- The run layer (`TotalFloor` bookkeeping, room entry, rewards) and when `dispose` runs relative
  to rewards.
- Per-monster and per-encounter content (move graphs, `AfterAddedToRoom`, revive users of
  `set_revive_move_immediate`).
- The `dotnet::introsort` port and `Rng` internals (assumed exact).
- The suspend/replay machinery for mid-effect choices, other than the `RestOfStartTurn` deferral,
  which matches the C# ordering.
