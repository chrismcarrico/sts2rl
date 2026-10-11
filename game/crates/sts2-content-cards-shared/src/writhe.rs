// PORT-STATUS: stub
//! `Writhe` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Writhe.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Writhe : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Innate,
//         CardKeyword.Unplayable
//     });
//     public Writhe()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Writhe;

impl Hooks<CardUid> for Writhe {}

impl CardBehavior for Writhe {
    fn ported(&self) -> bool {
        false
    }
}
