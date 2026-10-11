// PORT-STATUS: stub
//! `PainfulStabsPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PainfulStabsPower.cs`
//
// Hooks overridden in C#: ShouldCreatureBeRemovedFromCombatAfterDeath, AfterAttack
// Other overrides: Type, StackType, ShouldPowerBeRemovedAfterOwnerDeath
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PainfulStabsPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<Wound>();
//     public override bool ShouldPowerBeRemovedAfterOwnerDeath()
//     {
//         return false;
//     }
//     public override bool ShouldCreatureBeRemovedFromCombatAfterDeath(Creature creature)
//     {
//         return creature != Owner;
//     }
//     public override async Task AfterAttack(PlayerChoiceContext choiceContext, AttackCommand command)
//     {
//         if (command.Attacker != Owner || command.TargetSide == Owner.Side || !command.DamageProps.IsPoweredAttack())
//         {
//             return;
//         }
//         List<DamageResult> list = command.Results.SelectMany((List<DamageResult> r) => r).ToList();
//         if (!list.Any((DamageResult r) => r.UnblockedDamage > 0))
//         {
//             return;
//         }
//         Dictionary<Creature, List<DamageResult>> damageResultsByCreature = new Dictionary<Creature, List<DamageResult>>();
//         foreach (DamageResult item in list)
//         {
//             if (item.Receiver.IsPlayer)
//             {
//                 if (!damageResultsByCreature.ContainsKey(item.Receiver))
//                 {
//                     damageResultsByCreature.Add(item.Receiver, new List<DamageResult>());
//                 }
//                 damageResultsByCreature[item.Receiver].Add(item);
//             }
//         }
//         bool anyWoundApplied = false;
//         foreach (Creature key in damageResultsByCreature.Keys)
//         {
//             int num = damageResultsByCreature[key].Count((DamageResult r) => r.UnblockedDamage > 0);
//             anyWoundApplied |= num > 0;
//             await CardPileCmd.AddToCombatAndPreview<Wound>(key, PileType.Discard, Amount * num, null);
//         }
//         if (anyWoundApplied)
//         {
//             Flash();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PainfulStabsPower;

impl Hooks<PowerRef> for PainfulStabsPower {}

impl PowerBehavior for PainfulStabsPower {
    fn ported(&self) -> bool {
        false
    }
}
