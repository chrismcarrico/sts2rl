// PORT-STATUS: stub
//! `Goopy` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Goopy.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: HasExtraCardText, CanEnchant, OnEnchant, EnchantBlockAdditive
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Goopy : EnchantmentModel
// {
//     public override bool HasExtraCardText => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override bool CanEnchant(CardModel card)
//     {
//         if (base.CanEnchant(card))
//         {
//             return card.Tags.Contains(CardTag.Defend);
//         }
//         return false;
//     }
//     protected override void OnEnchant()
//     {
//         Card.AddKeyword(CardKeyword.Exhaust);
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card != Card)
//         {
//             return Task.CompletedTask;
//         }
//         Amount++;
//         if (Card.DeckVersion != null)
//         {
//             Card.DeckVersion.Enchantment.Amount++;
//         }
//         return Task.CompletedTask;
//     }
//     public override decimal EnchantBlockAdditive(decimal originalBlock)
//     {
//         return Amount - 1;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Goopy;

impl Hooks<CardUid> for Goopy {}

impl EnchantmentBehavior for Goopy {
    fn ported(&self) -> bool {
        false
    }
}
