// PORT-STATUS: stub
//! `Normality` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Normality.cs`
//
// Hooks overridden in C#: ShouldPlay
// Other overrides: ShouldGlowRedInternal, MaxUpgradeLevel, CanonicalKeywords
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Normality : CardModel
// {
//     private const int _numOfCardsPerTurn = 3;
//     private const string _calculatedCardsKey = "CalculatedCards";
//     protected override bool ShouldGlowRedInternal => ShouldPreventCardPlay;
//     private bool ShouldPreventCardPlay => CardsPlayedThisTurn >= 3;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new CalculationBaseVar(3m),
//         new CalculationExtraVar(-1m),
//         new CalculatedVar("CalculatedCards").WithMultiplier((CardModel card, Creature? _) => Math.Min(3, ((Normality)card).CardsPlayedThisTurn))
//     });
//     private int CardsPlayedThisTurn => CombatManager.Instance.History.CardPlaysStarted.Count((CardPlayStartedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Owner == Owner);
//     public Normality()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     public override bool ShouldPlay(CardModel card, AutoPlayType _)
//     {
//         if (card.Owner != Owner)
//         {
//             return true;
//         }
//         CardPile? pile = Pile;
//         if (pile == null || pile.Type != PileType.Hand)
//         {
//             return true;
//         }
//         return !ShouldPreventCardPlay;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Normality;

impl Hooks<CardUid> for Normality {}

impl CardBehavior for Normality {
    fn ported(&self) -> bool {
        false
    }
}
