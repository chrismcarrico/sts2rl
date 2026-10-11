// PORT-STATUS: stub
//! `CrabRagePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CrabRagePower.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CrabRagePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(6m),
//         new BlockVar(99m, ValueProp.Unpowered)
//     });
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (creature != Owner && creature.Side == Owner.Side)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, DynamicVars.Strength.IntValue, Owner, null);
//             await CreatureCmd.GainBlock(Owner, DynamicVars.Block, null);
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrabRagePower;

impl Hooks<PowerRef> for CrabRagePower {}

impl PowerBehavior for CrabRagePower {
    fn ported(&self) -> bool {
        false
    }
}
