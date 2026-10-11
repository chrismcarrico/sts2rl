# Core requests: monsters-hive

Nothing in the package is blocked. Each entry is a place where a class calls a *member of another content
class* (or an engine member with no public Rust counterpart) and the port composes it from public engine
pieces instead. Each should become one named function/constant in `sts2-core` so the logic exists once.

## 1. `shared-swipe-steal`: `SwipePower.Steal(CardModel card)`

C#: `SwipePower swipe = (SwipePower)ModelDb.Power<SwipePower>().ToMutable(); await swipe.Steal(item);
await PowerCmd.Apply(ctx, swipe, Creature, 1m, Creature, null);` in `ThievingHopper.ThieveryMove`.
Classes: `ThievingHopper` (caller, this package); `SwipePower` (owner, another package, still a stub) and any
other thief that calls `Steal`.

Composed inline in `thieving_hopper.rs`: `Target` -> `PowerInst::target`, `StolenCard` -> `PowerInst::card`,
then `CardPileCmd::remove_from_deck(&[deck_version])`. **The `SwipePower` porter must use the same two fields**
(`BeforeDeath` reads `StolenCard.DeckVersion`, which has been freed by `remove_from_deck` at that point - see note 4).

Wanted, in `sts2_core::shared::swipe`:

```rust
/// `SwipePower.Steal(card)`: `Target = card.Owner.Creature; StolenCard = card;` and, if the card has a
/// deck version, `CardPileCmd.RemoveFromDeck(card.DeckVersion, showPreview: false)`.
pub fn steal(cx: &mut Cx, swipe: PowerRef, card: CardUid) -> R;
```

## 2. `shared-ichoosable-on-chosen`: `KnowledgeDemon.IChoosable.OnChosen()`

C#: `await ((IChoosable)cardModel).OnChosen();` in `KnowledgeDemon.ChooseCurse`.
Classes: `KnowledgeDemon` (caller); `Disintegration`, `MindRot`, `Sloth`, `WasteAway` (cards, another package).

All four bodies are `PowerCmd.Apply<XPower>(ctx, Owner.Creature, DynamicVars["XPower"].BaseValue|IntValue,
Owner.Creature, this)`; `knowledge_demon.rs` carries a `(CardId, PowerId, Var)` table and applies the power itself.

Wanted: either `fn on_chosen(&self, cx: &mut Cx, me: CardUid) -> R` on `CardBehavior` (implemented by the four
cards) or `sts2_core::shared::choosable::on_chosen(cx: &mut Cx, card: CardUid) -> R`.

## 3. `shared-hive-monster-members`: public monster members used by powers

The powers crate cannot see the monsters crate, so `sts2-content-powers/src/helpers_monsters_hive.rs` repeats
the monsters' slot numbers and stun-move names:

| C# call (power) | Port |
|---|---|
| `tunneler.GetStunned()` (`BurrowedPower`) | `state[tunneler::IS_STUNNED] = 1` |
| `CreatureCmd.Stun(Owner, tunneler.StillDizzyMove, "BITE_MOVE")` (`BurrowedPower`) | stun move `"Tunneler.StillDizzyMove"` |
| `louseProgenitor.Curled = true` (`CurlUpPower`) | `state[louse_progenitor::CURLED] = 1` |
| `((ThievingHopper)Owner.Monster).IsHovering = false` (`FlutterPower`) | `state[thieving_hopper::IS_HOVERING] = 0` |
| `bowlbugRock.IsOffBalance = true` (`ImbalancedPower`) | `state[bowlbug_rock::IS_OFF_BALANCE] = 1` |
| `CreatureCmd.Stun(Owner, slumberingBeetle.WakeUpMove, "ROLL_OUT_MOVE")` (`SlumberPower`) | stun move `"SlumberingBeetle.WakeUpMove"` |
| `await slumberingBeetle.WakeUpMove(Array.Empty<Creature>())` (`SlumberPower.AfterSideTurnEnd`) | body duplicated as `helpers_monsters_hive::slumbering_beetle_wake_up_move` |

Wanted: `sts2_core::shared::hive` with the slot constants and stun-move names, plus a way to run a registered
move directly so `WakeUpMove` exists once:

```rust
/// Runs a move registered with `Registry::stun_move(name, f)` right now (outside the state machine).
pub fn perform_registered_move(cx: &mut Cx, name: &'static str, creature: CreatureId) -> R;
```

## 4. `monster-get-next-state`: `MonsterState.GetNextState(owner, rng)`

C#: `string nextState = Owner.Monster.MoveStateMachine.StateLog.Last().GetNextState(Owner, Owner.Monster.RunRng.MonsterAi);`
in `FlutterPower.AfterDamageReceived`. `monster::next_state` is private. `flutter_power.rs` reads the logged move's
`follow_up` from the graph (logged states are always moves, so no RNG is drawn; this is the gate's
"RNG stream MonsterAi: 1 use(s) in C#, 0 in Rust" note).

Wanted: `pub fn next_state_id(g: &mut Game, me: CreatureId, state: u8) -> &'static str` in `monster.rs`.

## 5. `monster-force-current-state`: `MonsterMoveStateMachine.ForceCurrentState(state)`

C#: `MoveStateMachine?.ForceCurrentState(AfterHatchedState);` in `ToughEgg.AfterAddedToRoom` (the `IsHatched`
branch, which nothing reaches in v0.107.1). `monster::set_current_state` is private; `tough_egg.rs` writes
`MonsterInst::current` and `performed_at_least_once` directly.

Wanted: `pub fn force_current_state(g: &mut Game, me: CreatureId, state: u8)`.

## 6. `creature-slot-name`: `Creature.SlotName`

`Creature::slot` is only the index into the encounter's `Slots`; a slot name that is not in `Slots` is stored as -1.
`Exoskeleton` and `Myte` branch on `Creature.SlotName == "first"` etc. That works for their own encounters
(`ExoskeletonsNormal/Weak`, `MytesNormal` list those names in `Slots`), but:

- `BowlbugsNormal` ("first"/"middle"/"last"), `BowlbugsWeak` ("odd"/"even") and `SlumberingBeetleNormal`
  ("first"/"second"/"third") pass slot names while `Slots` is empty, so the names are dropped. Nothing reads them
  for gameplay today.
- `SandboxCombat::Monsters` cannot give a slot (or a `Spawn::with` setup value), so an `Exoskeleton` or `Myte`
  started that way panics with "No valid next state found in INIT_MOVE" - the same `InvalidOperationException`
  the C# throws for a null `SlotName`, but it means those two can only be fought through their encounters.

Wanted: keep the name (`Creature::slot_name: Option<&'static str>`) or expose
`pub fn slot_name(g: &Game, c: CreatureId) -> Option<&'static str>` in core (today a copy lives in
`sts2-content-monsters/src/helpers_monsters_hive.rs`), and let `SandboxCombat::Monsters` take `Spawn`s.

## 7. `dec-rem`: `decimal % decimal`

`DecimillipedeSegment.AfterAddedToRoom` does `maxHp % 2m == 1m`. `Dec` has no `Rem`; the value is integral,
so the port uses `i32`. Wanted: `impl Rem for Dec` (low priority).
