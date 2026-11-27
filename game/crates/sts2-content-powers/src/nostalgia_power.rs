// PORT-STATUS: done
//! `NostalgiaPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/NostalgiaPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayResultPileTypeAndPosition, AfterModifyingCardPlayResultPileOrPosition
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class NostalgiaPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override (PileType, CardPilePosition) ModifyCardPlayResultPileTypeAndPosition(CardModel card, bool isAutoPlay, ResourceInfo resources, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return (pileType, position);
//         }
//         CardType type = card.Type;
//         if ((uint)(type - 1) > 1u)
//         {
//             return (pileType, position);
//         }
//         if (pileType != PileType.Discard)
//         {
//             return (pileType, position);
//         }
//         int num = CombatManager.Instance.History.CardPlaysStarted.Count((CardPlayStartedEntry e) =>
//         {
//             bool flag = e.HappenedThisTurn(CombatState);
//             bool flag2 = flag;
//             if (flag2)
//             {
//                 CardType type2 = e.CardPlay.Card.Type;
//                 bool flag3 = (uint)(type2 - 1) <= 1u;
//                 flag2 = flag3;
//             }
//             return flag2 && e.CardPlay.Card.Owner == Owner.Player;
//         });
//         if (num >= Amount)
//         {
//             return (pileType, position);
//         }
//         return (PileType.Draw, CardPilePosition.Top);
//     }
//     public override Task AfterModifyingCardPlayResultPileOrPosition(CardModel card, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct NostalgiaPower;

// DROPPED(AfterModifyingCardPlayResultPileOrPosition): only `Flash()`.
// MP-OK: its `if (card.Owner.Creature != Owner)` only guards that `Flash()`.
hooks! { impl Hooks<PowerRef> for NostalgiaPower {
    fn modify_card_play_result_pile_type_and_position(&self, g: &Game, me: PowerRef, card: CardUid, _is_auto_play: bool,
                                                      _resources: &ResourceInfo, pile: PileType, position: CardPilePosition) -> (PileType, CardPilePosition) {
        // MP: `if (card.Owner.Creature != Owner) return (pileType, position);`
        if g.owner_creature(card) != me.owner {
            return (pile, position);
        }
        // `(uint)(type - 1) > 1u`: neither Attack nor Skill.
        if !matches!(g.card(card).ty(), CardType::Attack | CardType::Skill) {
            return (pile, position);
        }
        if pile != PileType::Discard {
            return (pile, position);
        }
        // MP: `... && e.CardPlay.Card.Owner == Owner.Player`
        let owner_player = g.player_of(me.owner);
        let num = g
            .card_plays_started()
            .filter(|(e, p)| {
                e.happened_this_turn(g) && matches!(g.card(p.card).ty(), CardType::Attack | CardType::Skill) && Some(g.card(p.card).owner) == owner_player
            })
            .count() as i32;
        if num >= g.power(me).amount {
            return (pile, position);
        }
        (PileType::Draw, CardPilePosition::Top)
    }
}}

impl PowerBehavior for NostalgiaPower {}
