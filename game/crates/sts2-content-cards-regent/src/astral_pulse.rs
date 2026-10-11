// PORT-STATUS: stub
//! `AstralPulse` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/AstralPulse.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class AstralPulse : CardModel
// {
//     public override int CanonicalStarCost => 3;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(6m, ValueProp.Move));
//     public AstralPulse()
//         : base(0, CardType.Attack, CardRarity.Common, TargetType.AllEnemies)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).TargetingAllOpponents(CombatState)
//             .WithHitCount(2)
//             .WithHitFx("vfx/vfx_starry_impact")
//             .SpawningHitVfxOnEachCreature()
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AstralPulse;

impl Hooks<CardUid> for AstralPulse {}

impl CardBehavior for AstralPulse {
    fn ported(&self) -> bool {
        false
    }
}
