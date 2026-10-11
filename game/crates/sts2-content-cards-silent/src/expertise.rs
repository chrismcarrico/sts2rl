// PORT-STATUS: stub
//! `Expertise` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Expertise.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Expertise : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(6));
//     public Expertise()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         decimal baseValue = DynamicVars.Cards.BaseValue;
//         int count = Owner.PlayerCombatState.Hand.Cards.Count;
//         decimal count2 = Math.Max(0m, baseValue - (decimal)count);
//         await CardPileCmd.Draw(choiceContext, count2, Owner);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Expertise;

impl Hooks<CardUid> for Expertise {}

impl CardBehavior for Expertise {
    fn ported(&self) -> bool {
        false
    }
}
