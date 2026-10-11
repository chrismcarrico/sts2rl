// PORT-STATUS: done
//! `AscendersBane` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/AscendersBane.cs`
//
// Other overrides: CanBeGeneratedByModifiers, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public class AscendersBane : CardModel
// {
//     public override bool CanBeGeneratedByModifiers => false;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlyArray<CardKeyword>(new CardKeyword[3]
//     {
//         CardKeyword.Eternal,
//         CardKeyword.Unplayable,
//         CardKeyword.Ethereal
//     });
//     public AscendersBane()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AscendersBane;

// No behaviour: Eternal, Unplayable, Ethereal (table-driven keywords).
impl Hooks<CardUid> for AscendersBane {}

impl CardBehavior for AscendersBane {}
