// PORT-STATUS: stub
//! `Rend` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Rend.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Rend : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(15m),
//         new ExtraDamageVar(5m),
//         new CalculatedDamageVar(ValueProp.Move).WithMultiplier((CardModel card, Creature? target) => target?.Powers.Count(ShouldCountPower) ?? 0)
//     });
//     public Rend()
//         : base(2, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.CalculatedDamage).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.ExtraDamage.UpgradeValueBy(3m);
//         DynamicVars.CalculationBase.UpgradeValueBy(3m);
//     }
//     private static bool ShouldCountPower(PowerModel power)
//     {
//         if (power.TypeForCurrentAmount == PowerType.Debuff)
//         {
//             return !(power is ITemporaryPower);
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Rend;

impl Hooks<CardUid> for Rend {}

impl CardBehavior for Rend {
    fn ported(&self) -> bool {
        false
    }
}
