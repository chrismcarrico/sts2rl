# Core requests: powers-shared

Each blocked file carries `// BLOCKED(core): <id>` at the missing spot.

## 1. `dynamic-move-state` — blocks `IllusionPower`

C# (`IllusionPower.AfterDeath`):

```csharp
MoveState state = new MoveState("REVIVE_MOVE", ReviveMove, new HealIntent())
{
    FollowUpStateId = FollowUpStateId ?? Owner.Monster.MoveStateMachine.StateLog.Last().Id,
    MustPerformOnceBeforeTransitioning = true
};
Owner.Monster.SetMoveImmediate(state);
```

A move state that is not part of the monster's graph is injected at run time, on a creature that is dead
(`IsDead`, still in combat). The engine only has static graphs plus the injected `STUNNED` state, and
`monster::stun_internal_with` returns early for dead creatures (correct for `Creature.StunInternal`, but
`SetMoveImmediate` has no such check).

Wanted: an injected-state call that is not tied to "stun", e.g.

```rust
/// `Monster.SetMoveImmediate(new MoveState(id, f, intents) { FollowUpStateId, MustPerformOnceBeforeTransitioning = true })`
pub fn set_injected_move_immediate(g: &mut Game, me: CreatureId, id: &'static str, registered_move: &'static str,
                                   intents: &'static [Intent], follow_up: Option<&str>);
```

with `monster::intents` / `graph.id()` reporting the injected id and intents, and `is_stunned` staying false.

Current behaviour: the power writes the stun slots of `MonsterInst` itself (`stun_move`, `stunned_follow_up`,
`next_move = STUNNED`), with the registered move `"IllusionPower.ReviveMove"`. Transition rules and the follow-up
are the same as in C#; the differences are the intent (reads as `Stun`, C# shows `Heal`), the state id
(`STUNNED` instead of `REVIVE_MOVE`) and `monster::is_stunned` being true while reviving.

`FollowUpStateId` (a string set by the owning monster) is kept in `data[FOLLOW_UP_STATE]` as *state index + 1*.

## 2. `swipe-steal` — blocks `SwipePower`

C# member: `SwipePower.Steal(CardModel card)` (public, called by the stealing monster):

```csharp
Target = card.Owner.Creature;
StolenCard = card;
if (card.DeckVersion != null)
    await CardPileCmd.RemoveFromDeck(card.DeckVersion, showPreview: false);
```

and `BeforeDeath` hands the deck card back (`runState.AddCard(StolenCard.DeckVersion, player)` plus a
`SpecialCardReward` through `CombatRoom.AddExtraReward`).

Two problems:
- `Steal` is a method of a power called from a monster class, so it must live in `sts2_core::shared`.
- `CardPileCmd::remove_from_deck` calls `Game::free_card`, so the removed deck card's arena slot can be reused
  before the thief dies. C# keeps the removed `CardModel` alive (`HasBeenRemovedFromState = true`) and re-adds it.

Wanted:

```rust
/// `SwipePower.Steal(card)`: removes the deck version from the deck without freeing it.
pub fn swipe_steal(cx: &mut Cx, power: PowerRef, card: CardUid) -> R;
/// `RunState.AddCard(card, owner)` for a card removed with `swipe_steal`.
pub fn run_add_card(g: &mut Game, card: CardUid);
```

Current behaviour: `BeforeDeath` is ported against `PowerInst::card` (= `StolenCard`) and `PowerInst::target`
(= `Target`): if the deck version is still allocated it clears `removed` and, in a run, pushes
`Reward::SpecialCard` onto `run.extra_rewards`. Nothing sets those fields yet.

## Not blocking

- `AttackCommand` identity. `VigorPower` keeps a reference to "the command being modified" and compares later
  commands against it. Commands are passed by value, so the port tracks the nesting depth of
  `BeforeAttack`/`AfterAttack` instead (exact as long as the two hooks stay strictly paired, which
  `AttackCommand::execute` guarantees). A `serial: u32` on `AttackCommand` (like `CardPlay::serial`) would be simpler.
- `PowerModel.GetTypeForAmount(amount)` / `IsVisible` on a canonical power (`ArtifactPower`; also
  `SleightOfFleshPower`). Implemented locally in `helpers_powers_shared::get_type_for_amount` from `PowerDef`;
  a `PowerId::type_for_amount(Dec)` in core would avoid duplicates in other packages.
- `PlayerCombatState.AllCards`: `helpers_powers_shared::all_cards` (same request as the ironclad package).
