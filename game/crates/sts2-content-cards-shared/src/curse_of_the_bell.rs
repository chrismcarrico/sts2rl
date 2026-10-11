// PORT-STATUS: done
//! `CurseOfTheBell` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CurseOfTheBell.cs`
//
// Other overrides: CanBeGeneratedByModifiers, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CurseOfTheBell : CardModel
// {
//     public override bool CanBeGeneratedByModifiers => false;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Eternal,
//         CardKeyword.Unplayable
//     });
//     public CurseOfTheBell()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CurseOfTheBell;

// No behaviour: Eternal, Unplayable (table-driven keywords).
impl Hooks<CardUid> for CurseOfTheBell {}

impl CardBehavior for CurseOfTheBell {}
