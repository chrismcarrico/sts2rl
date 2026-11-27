// PORT-STATUS: done
//! `Regret` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Regret.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, HasTurnEndInHandEffect, OnTurnEndInHand
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Regret : CardModel
// {
//     private int _cardsInHand;
//     public override int MaxUpgradeLevel => 0;
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     private int CardsInHand
//     {
//         get
//         {
//             return _cardsInHand;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsInHand = value;
//         }
//     }
//     public override bool HasTurnEndInHandEffect => true;
//     public Regret()
//         : base(-1, CardType.Curse, CardRarity.Curse, TargetType.None)
//     {
//     }
//     public override Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Pile.Type != PileType.Hand)
//         {
//             return Task.CompletedTask;
//         }
//         CardsInHand = Pile.Cards.Count;
//         return Task.CompletedTask;
//     }
//     protected override async Task OnTurnEndInHand(PlayerChoiceContext choiceContext)
//     {
//         await CreatureCmd.Damage(choiceContext, Owner.Creature, CardsInHand, ValueProp.Unblockable | ValueProp.Unpowered | ValueProp.Move, this);
//         CardsInHand = 0;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Regret;

/// `_cardsInHand`
const CARDS_IN_HAND: usize = 0;

hooks! { impl Hooks<CardUid> for Regret {
    fn before_side_turn_end(&self, cx: &mut Cx, me: CardUid, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&cx.owner_creature(me)) {
            return Ok(());
        }
        if cx.card(me).pile != PileType::Hand {
            return Ok(());
        }
        let n = cx.pc(cx.owner(me)).hand.len() as i32;
        cx.card_mut(me).state[CARDS_IN_HAND] = n;
        Ok(())
    }
}}

impl CardBehavior for Regret {
    fn on_turn_end_in_hand(&self, cx: &mut Cx, me: CardUid) -> R {
        let amount = Dec::from_i32(cx.card(me).state[CARDS_IN_HAND]);
        crate::helpers_cards_shared::damage_self(cx, me, amount, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED | ValueProp::MOVE)?;
        cx.card_mut(me).state[CARDS_IN_HAND] = 0;
        Ok(())
    }
}
