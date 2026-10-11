// PORT-STATUS: done
//! `Soot` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Soot.cs`
//
// Other overrides: CanBeGeneratedInCombat, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Soot : CardModel
// {
//     public override bool CanBeGeneratedInCombat => false;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     public Soot()
//         : base(-1, CardType.Status, CardRarity.Status, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Soot;

// No behaviour: Unplayable (table-driven keyword).
impl Hooks<CardUid> for Soot {}

impl CardBehavior for Soot {}
