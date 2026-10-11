# Core requests: silent

Nothing is blocked: every class is ported and tested. The items below were composed from public
engine pieces inside the package; each would be safer as a named engine helper.

## 1. `shiv-create-in-hand` — `Shiv.CreateInHand(owner, count, combatState)` / `(owner, combatState)`

A static factory on the `Shiv` card class (cards-shared), called by 11 classes of this package:
`BladeDance`, `BladeOfInk`, `CloakAndDagger`, `FanOfKnives`, `HiddenDaggers`, `LeadingStrike`,
`StormOfSteel`, `UpMySleeve` (cards), `InfiniteBladesPower`, `NinjaScroll`, `CunningPotion`
(and by other packages: `shiv` itself, colorless/event content).

The brief says a method of another content class belongs in `sts2_core::shared`; it is not there.
Because the body is only engine commands (`count == 0` / `IsOverOrEnding` guards, `CreateCard<Shiv>` x count,
`CardPileCmd.AddGeneratedCardsToCombat(shivs, Hand, owner)`), it is ported literally as
`create_shivs_in_hand` / `create_shiv_in_hand` in **each** crate's `helpers_silent.rs`
(cards-silent, powers, relics, misc: four identical copies).

Wanted, so the copies can go:

```rust
// sts2_core::shared::shiv
/// `Shiv.CreateInHand(owner, count, combatState)`; returns the created cards even if the add was refused.
pub fn create_in_hand(cx: &mut Cx, count: i32) -> R<Vec<CardUid>>;
/// `Shiv.CreateInHand(owner, combatState)`
pub fn create_one_in_hand(cx: &mut Cx) -> R<Option<CardUid>>;
```

## 2. `attack-context` — `AttackCommand.CreateContextAsync` / `AttackContext.AddHit` / `DisposeAsync`

Used by `EchoingSlash` (and other multi-`CreatureCmd.Damage` attacks in other packages).
Composed in the card from `DamageCmd::attack(0).from_card(me).targeting_all_opponents(..)`,
`hook::before_attack`, `increment_hits_internal()`, `results.push(..)`, `hook::after_attack`.
(No `CreatureAttacked` history entry, as in C#: only `Execute` records one.)

Wanted:

```rust
// cmd::attack
pub fn create_context(cx: &mut Cx, card: CardUid) -> R<AttackCommand>;   // + Hook.BeforeAttack
impl AttackCommand { pub fn add_hit(&mut self, results: Vec<DamageResult>); }
pub fn dispose_context(cx: &mut Cx, ctx: &AttackCommand) -> R;          // Hook.AfterAttack
```

## 3. `combat-room-add-extra-reward` — `CombatRoom.AddExtraReward(player, reward)`

Used by `TheHunt`. The card pushes `Reward::cards(CardCreationOptions::for_room(g, combat.room_type), 3)`
onto `Run::extra_rewards`, or onto the pending `AfterCombat::Event { extra_rewards, .. }` when the combat
was started by an event (the run layer ignores `Run::extra_rewards` in that case). In a sandbox combat
(`!g.in_run()`) there is no room and the reward is skipped; `TheHuntPower` is still applied.

Wanted: `run::add_extra_reward(g: &mut Game, reward: Reward)` hiding those three cases.

## 4. `dec-from-double` — `(decimal)Math.Pow(2.0, Amount)`

Used by `ShadowmeldPower.ModifyBlockMultiplicative`. `Dec` has `from_f32` but no `from_f64`/`pow`.
Ported as `Dec::from_i64(1 << amount.clamp(0, 62))`: exact up to 2^49; from 2^50 the .NET
double-to-decimal conversion would round to 15 significant digits (and overflow past 2^96).
Unreachable in play (it multiplies block), but a `Dec::from_f64` with .NET rounding would make it literal.

## 5. `creature-pets` — `Creature.Pets.Contains(dealer)`

Used by `DoubleDamagePower` and `TrackingPower` (`dealer != Owner && !Owner.Pets.Contains(dealer)`).
Ported in `sts2-content-powers/src/helpers_silent.rs::is_owner_or_pet` as
`creature(owner).is_player && combat.pets.contains(dealer)`. Wanted: `g.pets_of(c: CreatureId) -> &[CreatureId]`.
