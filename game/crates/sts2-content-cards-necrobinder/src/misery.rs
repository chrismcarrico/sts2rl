// PORT-STATUS: stub
//! `Misery` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Misery.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Misery : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(7m, ValueProp.Move));
//     public Misery()
//         : base(0, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         List<PowerModel> originalDebuffs = (from p in cardPlay.Target.Powers
//             where p.TypeForCurrentAmount == PowerType.Debuff
//             select (PowerModel)p.ClonePreservingMutability()).ToList();
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         foreach (Creature enemy in CombatState.HittableEnemies)
//         {
//             if (enemy == cardPlay.Target)
//             {
//                 continue;
//             }
//             foreach (PowerModel item in originalDebuffs)
//             {
//                 PowerModel powerModel = PowerCmd.FindExistingInstanceForStacking(item, enemy, item.Applier);
//                 if (powerModel != null)
//                 {
//                     DoHackyThingsForSpecificPowers(powerModel);
//                     await PowerCmd.ModifyAmount(choiceContext, powerModel, item.Amount, item.Applier, this);
//                 }
//                 else
//                 {
//                     PowerModel power = (PowerModel)item.ClonePreservingMutability();
//                     DoHackyThingsForSpecificPowers(power);
//                     await PowerCmd.Apply(choiceContext, power, enemy, item.Amount, item.Applier, this);
//                 }
//             }
//         }
//     }
//     private static void DoHackyThingsForSpecificPowers(PowerModel power)
//     {
//         if (power is ITemporaryPower temporaryPower)
//         {
//             temporaryPower.IgnoreNextInstance();
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         AddKeyword(CardKeyword.Retain);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Misery;

impl Hooks<CardUid> for Misery {}

impl CardBehavior for Misery {
    fn ported(&self) -> bool {
        false
    }
}
