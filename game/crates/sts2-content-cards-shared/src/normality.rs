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
fn cards_played_this_turn(g: &Game, me: CardUid) -> i32 {
    // MP: `e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Owner == Owner`
    let owner = g.owner(me);
    g.card_plays_started().filter(|(e, play)| e.happened_this_turn(g) && g.card(play.card).owner == owner).count() as i32
}

/// `ShouldPreventCardPlay`
fn should_prevent_card_play(g: &Game, me: CardUid) -> bool {
    cards_played_this_turn(g, me) >= NUM_OF_CARDS_PER_TURN
}

hooks! { impl Hooks<CardUid> for Normality {
    fn should_play(&self, g: &Game, me: CardUid, card: CardUid, _auto_play_type: AutoPlayType) -> bool {
        // MP: `if (card.Owner != Owner) return true;`
        if g.card(card).owner != g.owner(me) {
            return true;
        }
        if g.card(me).pile != PileType::Hand {
            return true;
        }
        !should_prevent_card_play(g, me)
    }
}}

impl CardBehavior for Normality {
    /// `CalculatedCards` (description only): `3 - min(3, CardsPlayedThisTurn)`.
    fn calc_multiplier(&self, g: &Game, me: CardUid, _key: Var, _target: Option<CreatureId>) -> Dec {
        Dec::from_i32(NUM_OF_CARDS_PER_TURN.min(cards_played_this_turn(g, me)))
    }
}
