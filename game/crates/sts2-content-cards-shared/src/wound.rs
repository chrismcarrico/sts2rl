// PORT-STATUS: stub
//! `Wound` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Wound.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Wound : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public Wound()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Wound;

impl Hooks<CardUid> for Wound {}

impl CardBehavior for Wound {
    fn ported(&self) -> bool {
        false
    }
}
