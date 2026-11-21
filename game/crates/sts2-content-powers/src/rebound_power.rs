// PORT-STATUS: done
//! `ReboundPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ReboundPower.cs`
//
// Hooks overridden in C#: ModifyCardPlayResultPileTypeAndPosition, AfterModifyingCardPlayResultPileOrPosition, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ReboundPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override (PileType, CardPilePosition) ModifyCardPlayResultPileTypeAndPosition(CardModel card, bool isAutoPlay, ResourceInfo resources, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return (pileType, position);
//         }
//         if (pileType != PileType.Discard)
//         {
//             return (pileType, position);
//         }
//         return (PileType.Draw, CardPilePosition.Top);
//     }
//     public override async Task AfterModifyingCardPlayResultPileOrPosition(CardModel card, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature == Owner)
//         {
//             Flash();
//             await PowerCmd.Decrement(this);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ReboundPower;

hooks! { impl Hooks<PowerRef> for ReboundPower {
    fn modify_card_play_result_pile_type_and_position(&self, g: &Game, me: PowerRef, _card: CardUid, _is_auto_play: bool,
                                                      _resources: &ResourceInfo, pile: PileType, position: CardPilePosition) -> (PileType, CardPilePosition) {
        // MP: `if (card.Owner.Creature != Owner) return (pileType, position);`
        if g.owner_creature(_card) != me.owner {
            return (pile, position);
        }
        if pile != PileType::Discard {
            return (pile, position);
        }
        (PileType::Draw, CardPilePosition::Top)
    }
    fn after_modifying_card_play_result_pile_or_position(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, _pile: PileType, _position: CardPilePosition) -> R {
        // MP: `if (card.Owner.Creature == Owner)`
        if cx.owner_creature(_card) == me.owner {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ReboundPower {}
