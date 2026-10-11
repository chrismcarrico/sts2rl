// PORT-STATUS: stub
//! `Enthralled` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Enthralled.cs`
//
// Hooks overridden in C#: ShouldPlay
// Other overrides: CanBeGeneratedByModifiers, ShouldGlowRedInternal, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Enthralled : CardModel
// {
//     public override bool CanBeGeneratedByModifiers => false;
//     protected override bool ShouldGlowRedInternal => true;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Eternal);
//     public Enthralled()
//         : base(2, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType autoPlayType)
//     {
//         if (card.Owner != Owner)
//         {
//             return true;
//         }
//         CardPile? pile = Pile;
//         if (pile == null || pile.Type != PileType.Hand)
//         {
//             return true;
//         }
//         if (card is Enthralled)
//         {
//             return true;
//         }
//         if (autoPlayType != AutoPlayType.None)
//         {
//             return true;
//         }
//         return false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Enthralled;

impl Hooks<CardUid> for Enthralled {}

impl CardBehavior for Enthralled {
    fn ported(&self) -> bool {
        false
    }
}
