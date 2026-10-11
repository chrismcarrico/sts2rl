// PORT-STATUS: done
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

/// `_numOfCardsPerTurn`
const NUM_OF_CARDS_PER_TURN: i32 = 3;

/// `CardsPlayedThisTurn`
fn cards_played_this_turn(g: &Game) -> i32 {
    g.card_plays_started().filter(|(e, _)| e.happened_this_turn(g)).count() as i32
}

/// `ShouldPreventCardPlay`
fn should_prevent_card_play(g: &Game) -> bool {
    cards_played_this_turn(g) >= NUM_OF_CARDS_PER_TURN
}

hooks! { impl Hooks<CardUid> for Normality {
    fn should_play(&self, g: &Game, me: CardUid, _card: CardUid, _auto_play_type: AutoPlayType) -> bool {
        // `card.Owner != Owner`: always the same player.
        if g.card(me).pile != PileType::Hand {
            return true;
        }
        !should_prevent_card_play(g)
    }
}}

impl CardBehavior for Normality {
    /// `CalculatedCards` (description only): `3 - min(3, CardsPlayedThisTurn)`.
    fn calc_multiplier(&self, g: &Game, _me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        Dec::from_i32(NUM_OF_CARDS_PER_TURN.min(cards_played_this_turn(g)))
    }
}
