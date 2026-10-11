// PORT-STATUS: stub
//! `Restlessness` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Restlessness.cs`
//
// Other overrides: CanonicalKeywords, ShouldGlowGoldInternal, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Restlessness : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new EnergyVar(2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(EnergyHoverTip);
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Retain);
//     protected override bool ShouldGlowGoldInternal => IsOnlyCardInHand;
//     private bool IsOnlyCardInHand => !PileType.Hand.GetPile(Owner).Cards.Except(new _003C_003Ez__ReadOnlySingleElementList<CardModel>(this)).Any();
//     public Restlessness()
//         : base(0, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (IsOnlyCardInHand)
//         {
//             for (int i = 0; i < DynamicVars.Cards.IntValue; i++)
//             {
//                 await CardPileCmd.Draw(choiceContext, Owner);
//             }
//             await PlayerCmd.GainEnergy(DynamicVars.Energy.IntValue, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//         DynamicVars.Energy.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Restlessness;

impl Hooks<CardUid> for Restlessness {}

impl CardBehavior for Restlessness {
    fn ported(&self) -> bool {
        false
    }
}
