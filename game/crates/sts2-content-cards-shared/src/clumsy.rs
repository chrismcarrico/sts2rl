// PORT-STATUS: done
//! `Clumsy` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Clumsy.cs`
//
// Other overrides: CanonicalKeywords, MaxUpgradeLevel
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Clumsy : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[2]
//     {
//         CardKeyword.Unplayable,
//         CardKeyword.Ethereal
//     });
//     public override int MaxUpgradeLevel => 0;
//     public Clumsy()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Clumsy;

// No behaviour: Unplayable, Ethereal (table-driven keywords).
impl Hooks<CardUid> for Clumsy {}

impl CardBehavior for Clumsy {}
