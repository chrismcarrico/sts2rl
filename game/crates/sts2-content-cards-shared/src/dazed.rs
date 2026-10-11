// PORT-STATUS: done
//! `Dazed` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Dazed.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Dazed : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Ethereal,
//         CardKeyword.Unplayable
//     });
//     public Dazed()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Dazed;

// No behaviour: Ethereal, Unplayable (table-driven keywords).
impl Hooks<CardUid> for Dazed {}

impl CardBehavior for Dazed {}
