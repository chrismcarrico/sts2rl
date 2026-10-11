// PORT-STATUS: stub
//! `Stardust` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Stardust.cs`
//
// Other overrides: HasStarCostX, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Stardust : CardModel
// {
//     public override bool HasStarCostX => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(5m, ValueProp.Move));
//     public Stardust()
//         : base(0, CardType.Attack, CardRarity.Uncommon, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(ResolveStarXValue()).FromCard(this)
//             .TargetingRandomOpponents(CombatState)
//             .WithHitFx("vfx/vfx_starry_impact")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Stardust;

impl Hooks<CardUid> for Stardust {}

impl CardBehavior for Stardust {
    fn ported(&self) -> bool {
        false
    }
}
