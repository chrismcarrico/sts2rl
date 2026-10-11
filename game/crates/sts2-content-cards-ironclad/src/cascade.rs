// PORT-STATUS: stub
//! `Cascade` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Cascade.cs`
//
// Other overrides: HasEnergyCostX, OnPlay
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Cascade : CardModel
// {
//     protected override bool HasEnergyCostX => true;
//     public Cascade()
//         : base(-1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         int num = ResolveEnergyXValue();
//         if (IsUpgraded)
//         {
//             num++;
//         }
//         await CardPileCmd.AutoPlayFromDrawPile(choiceContext, Owner, num, CardPilePosition.Top, forceExhaust: false);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Cascade;

impl Hooks<CardUid> for Cascade {}

impl CardBehavior for Cascade {
    fn ported(&self) -> bool {
        false
    }
}
