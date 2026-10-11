// PORT-STATUS: stub
//! `Apotheosis` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Apotheosis.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Apotheosis : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Exhaust,
//         CardKeyword.Innate
//     });
//     public Apotheosis()
//         : base(2, CardType.Skill, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         foreach (CardModel allCard in Owner.PlayerCombatState.AllCards)
//         {
//             if (allCard != this && allCard.IsUpgradable)
//             {
//                 CardCmd.Upgrade(allCard);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     protected override void OnUpgrade()
//     {
//         EnergyCost.UpgradeBy(-1);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Apotheosis;

impl Hooks<CardUid> for Apotheosis {}

impl CardBehavior for Apotheosis {
    fn ported(&self) -> bool {
        false
    }
}
