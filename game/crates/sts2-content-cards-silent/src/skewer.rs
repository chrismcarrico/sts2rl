// PORT-STATUS: stub
//! `Skewer` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Skewer.cs`
//
// Other overrides: HasEnergyCostX, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Skewer : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(8m, ValueProp.Move));
//     public Skewer()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(ResolveEnergyXValue()).FromCard(this)
//             .Targeting(cardPlay.Target)
//             .WithHitVfxNode((Creature t) => NStabVfx.Create(t, facingEnemies: true, VfxColor.Gold))
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Skewer;

impl Hooks<CardUid> for Skewer {}

impl CardBehavior for Skewer {
    fn ported(&self) -> bool {
        false
    }
}
