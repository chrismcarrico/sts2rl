// PORT-STATUS: done
//! `PoorSleep` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PoorSleep.cs`
//
// Other overrides: CanBeGeneratedByModifiers, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PoorSleep : CardModel
// {
//     public override bool CanBeGeneratedByModifiers => false;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Unplayable,
//         CardKeyword.Retain
//     });
//     public PoorSleep()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PoorSleep;

// No behaviour: Unplayable, Retain (table-driven keywords).
impl Hooks<CardUid> for PoorSleep {}

impl CardBehavior for PoorSleep {}
