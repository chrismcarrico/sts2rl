// PORT-STATUS: done
//! `Greed` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Greed.cs`
//
// Other overrides: MaxUpgradeLevel, CanBeGeneratedByModifiers, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public class Greed : CardModel
// {
//     public override int MaxUpgradeLevel => 0;
//     public override bool CanBeGeneratedByModifiers => false;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Eternal,
//         CardKeyword.Unplayable
//     });
//     public Greed()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Greed;

// No behaviour: Eternal, Unplayable (table-driven keywords).
impl Hooks<CardUid> for Greed {}

impl CardBehavior for Greed {}
