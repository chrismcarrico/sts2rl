// PORT-STATUS: done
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

hooks! { impl Hooks<CardUid> for Enthralled {
    fn should_play(&self, g: &Game, me: CardUid, card: CardUid, auto_play_type: AutoPlayType) -> bool {
        // MP: `if (card.Owner != Owner) return true;`
        if g.card(card).owner != g.owner(me) {
            return true;
        }
        if g.card(me).pile != PileType::Hand {
            return true;
        }
        if g.card(card).id == CardId::Enthralled {
            return true;
        }
        if auto_play_type != AutoPlayType::None {
            return true;
        }
        false
    }
}}

impl CardBehavior for Enthralled {}
