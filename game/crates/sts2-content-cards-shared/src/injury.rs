// PORT-STATUS: done
//! `Injury` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Injury.cs`
//
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Injury : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public Injury()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Injury;

// No behaviour: Unplayable (table-driven keyword).
impl Hooks<CardUid> for Injury {}

impl CardBehavior for Injury {}
