// PORT-STATUS: done
//! `VeilpiercerPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VeilpiercerPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombatLate, BeforeCardPlayed
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VeilpiercerPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner)
//         {
//             return false;
//         }
//         if (!card.Keywords.Contains(CardKeyword.Ethereal))
//         {
//             return false;
//         }
//         bool flag;
//         switch (card.Pile?.Type)
//         {
//         case PileType.Hand:
//         case PileType.Play:
//             flag = true;
//             break;
//         default:
//             flag = false;
//             break;
//         }
//         if (!flag)
//         {
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override async Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature == Owner && cardPlay.Card.Keywords.Contains(CardKeyword.Ethereal))
//         {
//             bool flag;
//             switch (cardPlay.Card.Pile?.Type)
//             {
//             case PileType.Hand:
//             case PileType.Play:
//                 flag = true;
//                 break;
//             default:
//                 flag = false;
//                 break;
//             }
//             if (flag)
//             {
//                 await PowerCmd.Decrement(this);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VeilpiercerPower;

/// `card.Pile?.Type` is `Hand` or `Play`.
fn in_hand_or_play(g: &Game, card: CardUid) -> bool {
    matches!(g.card(card).pile, PileType::Hand | PileType::Play)
}

hooks! { impl Hooks<PowerRef> for VeilpiercerPower {
    fn try_modify_energy_cost_in_combat_late(&self, g: &Game, me: PowerRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        // MP: `if (card.Owner.Creature != Owner) return false;`
        if g.owner_creature(card) != me.owner {
            return None;
        }
        if !card::has_keyword(g, card, Keywords::ETHEREAL) {
            return None;
        }
        if !in_hand_or_play(g, card) {
            return None;
        }
        Some(Dec::ZERO)
    }

    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner.Creature == Owner && ...`
        if cx.owner_creature(play.card) == me.owner && card::has_keyword(cx.g, play.card, Keywords::ETHEREAL) && in_hand_or_play(cx.g, play.card) {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for VeilpiercerPower {}
