// PORT-STATUS: stub
//! `CrimsonMantlePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CrimsonMantlePower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CrimsonMantlePower : PowerModel
// {
//     private const string _selfDamageKey = "SelfDamage";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar("SelfDamage", 0m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player)
//         {
//             Flash();
//             DamageVar damageVar = (DamageVar)DynamicVars["SelfDamage"];
//             await CreatureCmd.Damage(choiceContext, Owner, damageVar.BaseValue, damageVar.Props, Owner, null);
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
//     public void IncrementSelfDamage()
//     {
//         AssertMutable();
//         DynamicVars["SelfDamage"].BaseValue++;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrimsonMantlePower;

impl Hooks<PowerRef> for CrimsonMantlePower {}

impl PowerBehavior for CrimsonMantlePower {
    fn ported(&self) -> bool {
        false
    }
}
