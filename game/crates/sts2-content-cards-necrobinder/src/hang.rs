// PORT-STATUS: stub
//! `Hang` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Hang.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Hang : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(10m, ValueProp.Move));
//     public Hang()
//         : base(1, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         int powerAmount = cardPlay.Target.GetPowerAmount<HangPower>();
//         int num = Math.Max(2, powerAmount);
//         if (powerAmount + num > 999999999)
//         {
//             num = Math.Max(0, 999999999 - powerAmount);
//         }
//         await PowerCmd.Apply<HangPower>(choiceContext, cardPlay.Target, num, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Hang;

impl Hooks<CardUid> for Hang {}

impl CardBehavior for Hang {
    fn ported(&self) -> bool {
        false
    }
}
