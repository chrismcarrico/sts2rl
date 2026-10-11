// PORT-STATUS: stub
//! `RipAndTear` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/RipAndTear.cs`
//
// Other overrides: VisualCardPool, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class RipAndTear : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(7m, ValueProp.Move));
//     public override CardPoolModel VisualCardPool => ModelDb.CardPool<DefectCardPool>();
//     public RipAndTear()
//         : base(1, CardType.Attack, CardRarity.Event, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).WithHitCount(2).FromCard(this)
//             .TargetingRandomOpponents(CombatState)
//             .WithHitVfxNode((Creature t) => NScratchVfx.Create(t, goingRight: true))
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RipAndTear;

impl Hooks<CardUid> for RipAndTear {}

impl CardBehavior for RipAndTear {
    fn ported(&self) -> bool {
        false
    }
}
