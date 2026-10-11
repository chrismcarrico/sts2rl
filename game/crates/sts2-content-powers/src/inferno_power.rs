// PORT-STATUS: stub
//! `InfernoPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/InfernoPower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart, AfterDamageReceived
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class InfernoPower : PowerModel
// {
//     private const string _selfDamageKey = "SelfDamage";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar("SelfDamage", 0m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NFireSmokePuffVfx.Create(Owner));
//             await Cmd.CustomScaledWait(0.2f, 0.4f);
//             DamageVar damageVar = (DamageVar)DynamicVars["SelfDamage"];
//             await CreatureCmd.Damage(choiceContext, Owner, damageVar.BaseValue, damageVar.Props, Owner, null);
//         }
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner || result.UnblockedDamage <= 0 || Owner.CombatState.CurrentSide != Owner.Side)
//         {
//             return;
//         }
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             NFireBurstVfx child = NFireBurstVfx.Create(hittableEnemy, 0.75f);
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//         }
//         await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//     }
//     public void IncrementSelfDamage()
//     {
//         AssertMutable();
//         DynamicVars["SelfDamage"].BaseValue++;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct InfernoPower;

impl Hooks<PowerRef> for InfernoPower {}

impl PowerBehavior for InfernoPower {
    fn ported(&self) -> bool {
        false
    }
}
