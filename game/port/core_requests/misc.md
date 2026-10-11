# Core requests: misc

Two files are blocked; each carries `// BLOCKED(core): <id>` at the missing spot. Items 3-5 block nothing.

## 1. `potion-on-use-wrapper` — blocks `FairyInABottle`

C# member: `PotionModel.OnUseWrapper(PlayerChoiceContext, Creature? target)`, called by
`FairyInABottle.AfterPreventingDeath` on a potion that is still in its slot:

```csharp
public override async Task AfterPreventingDeath(Creature creature)
{
    await OnUseWrapper(new ThrowingPlayerChoiceContext(), creature);
}
```

The engine only has `PotionCmd::use_potion_action(cx, slot, target)`, which is `UsePotionAction`: it first
runs `is_valid_target` (the player is dead at this point, so a `Self` potion is rejected and nothing would
happen) and ends with the executor's `check_win_condition`, neither of which is part of `OnUseWrapper`.

Wanted (and `use_potion_action` built on it):

```rust
// sts2_core::potion
/// `PotionModel.OnUseWrapper(ctx, target)`: RemoveBeforeUse, BeforePotionUsed, Begin/EndCardOrPotionEffect
/// around OnUse, History.PotionUsed, AfterPotionUsed, CheckForEmptyHand. No target validation, no win check.
pub fn on_use_wrapper(cx: &mut Cx, me: PotionRef, target: Option<CreatureId>) -> R;
```

Current behaviour: `fairy_in_a_bottle.rs` spells those steps out itself from public engine pieces, in C#
order (it omits only `LogEvent::PotionUsed`, which is not exported for content). The class is tested
(revive at 30% max HP, minimum 1, potion consumed, history entry, no second revive) and I believe it is
behaviourally complete; it is marked blocked because it duplicates an engine method.

## 2. `fake-merchant-foul-potion-thrown` — blocks `FoulPotion`

C# member: `FakeMerchant.FoulPotionThrown(FoulPotion potion)` (a public method of an event class, called
from `FoulPotion.OnUse` when the current room is the FakeMerchant event):

```csharp
StartedFight = true;
List<Reward> list = [ new RelicReward(FakeMerchantsRug), ...one RelicReward per stocked relic entry ];
EnterCombatWithoutExitingEvent<FakeMerchantEventEncounter>(list, shouldResumeAfterCombat: false);
```

A method of another content class must live in `sts2_core::shared`:

```rust
// sts2_core::shared::fake_merchant
/// `FakeMerchant.FoulPotionThrown(potion)`
pub fn foul_potion_thrown(cx: &mut Cx) -> R;
```

It needs the FakeMerchant event's inventory (its stocked relic entries), so it probably has to be designed
together with that event's port (`events-*`).

Current behaviour: the combat branch (12 unpowered damage to every non-pet creature, the player included)
and the merchant-room branch (+100 gold) are live and tested; the FakeMerchant branch does nothing.

## 3. `potion-use-outside-combat` — affects `FoulPotion`, `BloodPotion`, `FruitJuice`, `EntropicBrew`

`potion::legal_potion_actions` is only consulted from the combat play phase (`Sim::compute_legal` returns
before it for every run phase, and while a room choice is pending only `Select/Confirm/Skip` are legal).
`PotionUsage.AnyTime` potions can therefore never be used on the map, in a shop, at a rest site, in an
event or on the rewards screen, although `legal_potion_actions` already has the `!g.in_combat()` case.
`FoulPotion`'s merchant branch is consequently unreachable through `Action::UsePotion` (its test calls
`on_use` directly).

Related: `FoulPotion.PassesCustomUsabilityCheck` is true in a merchant room only while the inventory
screen is closed (`GetFoulPotionMerchantTarget(...).button != null`). The engine's shop is one choice loop
with no "standing in the room, inventory closed" state; the port treats "in a merchant room" as usable.
Whoever adds out-of-combat potion use should decide where in the shop flow the throw is offered.

## 4. `enchantment-accessors` — convenience, all enchantments

There is no `cx.enchantment_var(..)` / instance accessor like the ones for cards, powers, relics and
potions. `helpers_misc.rs` has `enchantment_var(id, key)`, `enchantment(g, card)`, `enchantment_mut(g, card)`,
`potion_var_with_props(id, key)` and `gain_block_potion_var(..)` (`CreatureCmd.GainBlock(creature, BlockVar, null)`
for a potion's `BlockVar`; `CreatureCmd::gain_block_var` only takes a card). Candidates for `query.rs` / `cmd/creature.rs`.

Per-instance enchantment `DynamicVars` are not modelled (`EnchantInst` has `amount`, `disabled`, `state[2]`).
Only `Adroit` writes one (`RecalculateValues`: `Block.BaseValue = Amount`); it reads `amount` directly instead,
so `EnchantmentBehavior::recalculate_values` is unused by this package.

## 5. Generated table: `PotionId::FoulPotion.def().target`

The table says `TargetType::Self_`. The C# property is dynamic (`TargetedNoCreature` outside combat,
`AllEnemies` in combat) and never `Self`. Harmless today because `FoulPotion` overrides
`PotionBehavior::target_type` and the engine always asks the behaviour, but any code reading `def().target`
directly would get a value the C# never returns.
