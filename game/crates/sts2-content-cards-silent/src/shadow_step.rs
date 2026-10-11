// PORT-STATUS: stub
//! `ShadowStep` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/ShadowStep.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class ShadowStep : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public ShadowStep()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CardCmd.Discard(choiceContext, PileType.Hand.GetPile(Owner).Cards);
//         await PowerCmd.Apply<ShadowStepPower>(choiceContext, Owner.Creature, 1m, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShadowStep;

impl Hooks<CardUid> for ShadowStep {}

impl CardBehavior for ShadowStep {
    fn ported(&self) -> bool {
        false
    }
}
