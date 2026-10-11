// PORT-STATUS: stub
//! `Guilty` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Guilty.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Guilty : CardModel
// {
//     public const int maxCombats = 5;
//     private const string _combatsKey = "Combats";
//     private int _combatsSeen;
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Combats", 5m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     [SavedProperty]
//     public int CombatsSeen
//     {
//         get
//         {
//             return _combatsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsSeen = value;
//             DynamicVars["Combats"].BaseValue = 5 - CombatsSeen;
//         }
//     }
//     public Guilty()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     public override async Task AfterCombatEnd(CombatRoom _)
//     {
//         CardPile? pile = Pile;
//         if (pile != null && pile.Type == PileType.Deck)
//         {
//             CombatsSeen++;
//             if (CombatsSeen >= 5 && Pile.Type == PileType.Deck)
//             {
//                 await CardPileCmd.RemoveFromDeck(this);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Guilty;

impl Hooks<CardUid> for Guilty {}

impl CardBehavior for Guilty {
    fn ported(&self) -> bool {
        false
    }
}
