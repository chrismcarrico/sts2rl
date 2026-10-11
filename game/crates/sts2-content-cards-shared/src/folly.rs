// PORT-STATUS: stub
//! `Folly` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Folly.cs`
//
// Other overrides: CanBeGeneratedByModifiers, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Folly : CardModel
// {
//     public override bool CanBeGeneratedByModifiers => false;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[4]
//     {
//         CardKeyword.Unplayable,
//         CardKeyword.Eternal,
//         CardKeyword.Innate,
//         CardKeyword.Ethereal
//     });
//     public Folly()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Folly;

impl Hooks<CardUid> for Folly {}

impl CardBehavior for Folly {
    fn ported(&self) -> bool {
        false
    }
}
