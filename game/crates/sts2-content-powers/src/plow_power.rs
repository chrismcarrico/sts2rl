// PORT-STATUS: stub
//! `PlowPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PlowPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived
// Other overrides: Type, StackType, ShouldScaleInMultiplayer
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PlowPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Stun),
//         HoverTipFactory.FromPower<StrengthPower>()
//     });
//     public override bool ShouldScaleInMultiplayer => true;
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner || result.UnblockedDamage <= 0 || target.CurrentHp > Amount)
//         {
//             return;
//         }
//         Flash();
//         List<TemporaryStrengthPower> list = Owner.GetPowerInstances<TemporaryStrengthPower>().ToList();
//         foreach (TemporaryStrengthPower item in list)
//         {
//             await PowerCmd.Remove(item);
//         }
//         await PowerCmd.Remove<StrengthPower>(Owner);
//         MonsterModel monster = Owner.Monster;
//         if (monster is CeremonialBeast ceremonialBeast)
//         {
//             await ceremonialBeast.SetStunned();
//             await CreatureCmd.Stun(Owner, ceremonialBeast.StunnedMove, ceremonialBeast.BeastCryState.StateId);
//         }
//         else
//         {
//             await CreatureCmd.Stun(Owner);
//         }
//         await PowerCmd.Remove(this);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PlowPower;

impl Hooks<PowerRef> for PlowPower {}

impl PowerBehavior for PlowPower {
    fn ported(&self) -> bool {
        false
    }
}
