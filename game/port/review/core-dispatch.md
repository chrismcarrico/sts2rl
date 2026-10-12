# Review: hook dispatch (`dispatch.rs`, `hooks.rs`, `exec.rs` on_pause)

Scope read: every static method of `Hook.cs` (137 dispatchers incl. `ModifyDamageInternal`), `CombatState.IterateHookListeners`/`Contains`,
`RunState.IterateHookListeners`/`Contains`, the 182 virtuals of `AbstractModel.cs`, against all of `dispatch.rs` / `hooks.rs` and the
`on_pause` path in `exec.rs` + `combat.rs`.

Result in one line: the dispatch layer is a faithful port. Scope (G/C/RC/RN), guard, pass order (Early/normal/Late), fold semantics,
modifier bookkeeping, argument mapping, listener order and query defaults matched for every dispatcher. One real behavioural
difference was found (choice pauses inside hook-context dispatchers); the rest are edge cases that no current content reaches.

Paths: Rust under `game/crates/sts2-core/src/`, C# under `.reference/src/`.

## Findings (by severity)

### 1. MEDIUM - a choice raised inside `AfterDeath` / `AfterDiedToDoom` / `BeforeSideTurnStart` listeners is resolved inline; C# defers it and carries on

- Rust: `dispatch.rs:278-281` (`after_death`), `286-289` (`after_died_to_doom`), `466-469` (`before_side_turn_start`) use plain `notify!`;
  `exec.rs:227-244` (`Cx::choose`) suspends on the spot. `Deferred` (`exec.rs:155-159`) only models `RestOfStartTurn`.
- C#: `MegaCrit.Sts2.Core.Hooks/Hook.cs:450` (AfterDeath), `:484` (AfterDiedToDoom), `:1144` (BeforeSideTurnStart): each listener gets
  its own `HookPlayerChoiceContext` and the dispatcher does `await ctx.AssignTaskAndWaitForPauseOrCompletion(task)` with **no**
  `WaitForCompletion()`. `MegaCrit.Sts2.Core.GameActions.Multiplayer/HookPlayerChoiceContext.cs:107` (`AssignTaskAndWaitForPauseOrCompletion`) and `:146` (`SignalPlayerChoiceBegun`): when the listener asks
  for a choice the context enqueues a `GenericHookGameAction`, signals "paused", and blocks that one listener on
  `_gameAction.ExecutionStartedTask`. The dispatcher returns to the next listener and then to its caller.
- Situation: player has `GremlinHorn` and `StratagemPower`, draw pile empty, discard non-empty, an enemy dies mid-action (e.g. first
  hit of a multi-hit / multi-effect card, or one of several enemies killed by an AoE).
  `GremlinHorn.AfterDeath` -> `CardPileCmd.Draw(choiceContext, 1)` -> shuffle -> `Hook.AfterShuffle(choiceContext)` ->
  `StratagemPower.AfterShuffle` -> `CardSelectCmd.FromCombatPile` (Models.Relics/GremlinHorn.cs, Models.Powers/StratagemPower.cs).
  - C#: energy is gained and the shuffle happens, then GremlinHorn's listener parks. Remaining `AfterDeath` listeners, creature removal,
    `RemoveAllPowersAfterDeath`, the rest of the card (further hits, draws, a second death and a second GremlinHorn trigger) all run
    first. Stratagem's pick and GremlinHorn's draw happen later, when the queued hook action executes.
  - Rust: Stratagem's pick is presented immediately in the middle of the kill, the card goes to hand and GremlinHorn's draw completes
    before anything else in the kill flow or the card continues (`sts2-content-relics/src/gremlin_horn.rs:34-42`,
    `sts2-content-powers/src/stratagem_power.rs:32-41`, `cmd/creature.rs:230`).
  - Observable: different choice set (draw pile contents at pick time), different cards drawn by later draws of the same action, different
    hand at the point later effects of the card read it.
- Not confirmed: exactly when the queued hook action starts (after the running action completes, or at the next play phase when the
  executor is paused during the enemy turn). That needs `ActionExecutor` / `ActionQueueSet` read end to end. The "dispatcher does not
  wait" half is certain from the code above.
- Reach today: `AfterDeath` listeners that can reach a choice are only the drawing ones (found: `GremlinHorn`), and the only choice a
  draw can raise is an `AfterShuffle` one (`StratagemPower`; `BiiigHug.AfterShuffle` raises none). No `AfterDiedToDoom` /
  `BeforeSideTurnStart` listener reaches a choice.

### 2. LOW - `BeforeFlush` / `BeforeTurnEnd` / `AfterTurnEnd`: later listeners of the pass run before an earlier listener's choice is answered

- Rust: `dispatch.rs:299-303`, `492-503` plain sequential `notify!`.
- C#: `Hook.cs:532` (BeforeFlush), `:1232` (BeforeTurnEnd), `:1267` (AfterTurnEnd): same per-listener context as above,
  but the `WaitForCompletion()` tasks are collected and awaited with `Task.WhenAll` (BeforeFlush/BeforeTurnEnd: after all passes;
  AfterTurnEnd: after each pass). So nothing escapes the dispatcher, but listeners after the pausing one run first.
- Reachable cases: `WellLaidPlansPower.BeforeFlushLate` (only other flush listener is `SlumberingEssence.BeforeFlush`, an earlier
  pass: no difference). `DarkEmbracePower.AfterSideTurnEnd` draw -> shuffle -> `StratagemPower` choice: any `AfterSideTurnEnd` listener
  later in order runs before the pick in C#, after it in Rust. No such listener that reads hand/draw pile was identified, hence LOW.

### 3. LOW - RC scope is chosen from `g.combat.is_some()`, not from the combat state the C# caller passes

- Rust: `dispatch.rs:98-99` (`run_listeners(.., !g.in_combat(), ..)` then `combat_listeners`), used by `after_card_changed_piles`
  `dispatch.rs:198-202`.
- C#: `MegaCrit.Sts2.Core.Commands/CardPileCmd.cs:634` and `:682` pass `card.CombatState`, which is null for a card not in a combat pile
  (`MegaCrit.Sts2.Core.Models/CardModel.cs:1017-1028`). `RunState.IterateHookListeners(null)` (`RunState.cs:545-596`) then yields deck
  cards, relics, potions only.
- Situation: a card is added to / moved within the Deck pile while a combat exists. C#: no powers, monsters, orbs or combat-pile cards are
  notified. Rust: they are.
- Not observable today: the only gameplay `AfterCardChangedPiles(Late)` overrides are four relics (same order through either path);
  `SoulFysh` and `SovereignBlade` overrides are music/VFX only. Becomes real if a power/monster/card listener is added.

### 4. LOW - card arena slot reuse can make a stale `ModelRef::Card` pass `still_listening`

- Rust: `cmd/card_pile.rs:66-74` (`remove_from_deck` frees the slot), `state.rs:755-764` (`alloc_card` reuses it), `hooks.rs:404-406`
  (`!g.card(c).removed`). C#: `RunState.cs:725-727`, `CombatState.cs:589-593` test the object's `HasBeenRemovedFromState`.
- Situation: during one RN/RC dispatch a listener removes a deck card that is later in the snapshot and a new card is allocated before
  the loop reaches it. C#: the removed card is skipped. Rust: the entry now names the new card, which is invoked (through its own
  behaviour table) even though it was not in the snapshot. Same shape for `Affliction`/`Enchantment` refs when an attachment is cleared
  and a different one applied mid-dispatch (identity is the card uid, `hooks.rs:405-406`).
- Needs a concrete trigger to matter (a hook listener that removes a deck card and creates a card in the same dispatch while another deck
  card implements that hook). None identified.

### 5. LOW / informational - listeners and dispatchers with no Rust counterpart

- `ModifierModel`, `BadgeModel`, `MultiplayerScalingModel` are appended to both listener lists in C# (`CombatState.cs:470-481`,
  `RunState.cs:573-575`); Rust has no such listener kinds. Scaling is a no-op with one player, badges are achievements; custom-run
  modifiers (e.g. `Hoarder`) are simply absent.
- `Hook.ModifyExtraRestSiteHealText` (`Hook.cs:1645`, rest-site text) has no Rust dispatcher: UI text only.
- `dispatch::should_allow_targeting` (`dispatch.rs:959`) and `should_proceed_to_next_map_point` (`:1016`) are never called. The C# callers
  are UI nodes (`NTargetManager.cs:594`, `NMapScreen.cs:1251`, `NRewardsScreen.cs:605`) and no model overrides either hook: no effect.

## Verified equal (no finding)

- Scope and guard of every dispatcher; `IsEnding` / `IsOverOrEnding` / `IsStarting` (`dispatch.rs:32-61, 90-95` vs `CombatManager.cs:180-220`);
  the guard is evaluated once per pass in both.
- Snapshot timing: eager list, lazy `Contains`; RC snapshots the combat stage only after the deck stage has run (`dispatch.rs:79-103`).
- Listener order: allies then enemies; per creature powers, then monster, or relics (non-melted), potions (slot order), orbs, piles
  Hand/Draw/Discard/Exhaust/Play with card, affliction, enchantment; run stage deck card then enchantment (no affliction), relics, potions.
- `still_listening` per kind, including that a power removed mid-dispatch is still invoked (C# only tests `Owner.CombatState`).
- Folds: block (enchant additive/multiplicative first, clamp at 0), damage (enchant pre-pass gated by flags, additive, multiplicative,
  cap as running minimum with modifier only when it clamps, multi-target preview with `Distinct`, clamp at 0), hp-lost passes, power
  given/received, energy/gold/hand-draw `(int)` comparisons, energy/star cost early return for negative cost, `Try*` out-parameter
  semantics (all C# overrides set the out value to the input when returning false), `should_*` all/any short-circuits and preventers.
- `AfterModifying*`: listener-order iteration filtered by membership, same scopes as C#.
- Query defaults in `hooks.rs:204-273` against `AbstractModel.cs:1411-2426`: all equal. Hook name sets match exactly (182 C# virtuals
  minus `CompareTo`, `AfterTargetingBlockedVfx`, `ModifyExtraRestSiteHealText`).
- `card_hooks` / `card_attachment_mask` skip (`hooks.rs:359, 377`): sound. `alloc_card` is the only way a `CardInst` enters the arena and
  it ORs the class mask (`state.rs:755-756`); `CardInst.id` is never reassigned; the mask is serialized and cloned with `Game`; it only
  grows; enchantment/affliction masks are covered by the registry-wide union (`registry.rs:524-528`). No manual `impl Hooks` bypasses
  the `hooks!` mask derivation.
- `on_pause` / `Deferred::RestOfStartTurn` (`exec.rs:228-235`, `combat.rs:478-489, 521-541`) matches `CombatManager.StartTurn`
  (`CombatManager.cs:422-608`): first real pause in `SetupPlayerTurn` runs `AfterSideTurnStart`, orb turn-start triggers and the win
  check ahead of the choice. All choice-raising turn-start listeners found (`ToolsOfTheTrade`, `Tyranny`, `Entropy`, `ForegoneConclusion`,
  `GamblingChip`, `ChoicesParadox`, `Toolbox`, `Stratagem` via shuffle) sit inside that window.

## Not covered

- Purity of query hooks: Rust queries take `&Game`; C# overrides of `Modify*` / `Should*` that mutate state were not audited (content).
- Call sites: only spot-checked (`cmd/power.rs`, `cmd/creature.rs`, `combat.rs` start/end of combat). Whether every C# `Hook.X(...)` call
  site has a Rust call at the same point was not checked.
- `dispatch::relic_modify_offered_card_reward` (`dispatch.rs:1218-1237`) appeared as an uncommitted working-tree change during the review
  and was not compared against `CardReward.OnRelicObtained`.
- Post-combat RC calls that C# makes with a stale non-null `player.Creature.CombatState` (rewards gold, healing) versus Rust after
  `combat::dispose`: reasoned to be equivalent (only relics/potions remain), not traced.
- No tests were run.
