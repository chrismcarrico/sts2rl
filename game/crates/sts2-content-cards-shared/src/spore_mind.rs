// PORT-STATUS: done
//! `SporeMind` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SporeMind.cs`
//
// Other overrides: CanBeGeneratedByModifiers, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SporeMind : CardModel
// {
//     public override bool CanBeGeneratedByModifiers => false;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     public SporeMind()
//         : base(1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SporeMind;

// No behaviour and no `OnPlay` override: a playable curse that only exhausts.
impl Hooks<CardUid> for SporeMind {}

impl CardBehavior for SporeMind {}
