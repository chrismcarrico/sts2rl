// PORT-STATUS: done
//! `CorruptionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CorruptionPower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombatLate, ModifyCardPlayResultPileTypeAndPosition
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CorruptionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     public override bool TryModifyEnergyCostInCombatLate(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         if (card.Owner.Creature != Owner || card.Type != CardType.Skill)
//         {
//             modifiedCost = originalCost;
//             return false;
//         }
//         modifiedCost = 0m;
//         return true;
//     }
//     public override (PileType, CardPilePosition) ModifyCardPlayResultPileTypeAndPosition(CardModel card, bool isAutoPlay, ResourceInfo resources, PileType pileType, CardPilePosition position)
//     {
//         if (card.Owner.Creature != Owner)
//         {
//             return (pileType, position);
//         }
//         if (card.Type != CardType.Skill)
//         {
//             return (pileType, position);
//         }
//         return (PileType.Exhaust, position);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CorruptionPower;

hooks! { impl Hooks<PowerRef> for CorruptionPower {
    fn try_modify_energy_cost_in_combat_late(&self, g: &Game, me: PowerRef, card: CardUid, _original_cost: Dec) -> Option<Dec> {
        // MP: `card.Owner.Creature != Owner || card.Type != CardType.Skill`
        if g.owner_creature(card) != me.owner || g.card(card).ty() != CardType::Skill {
            return None;
        }
        Some(Dec::ZERO)
    }

    fn modify_card_play_result_pile_type_and_position(&self, g: &Game, me: PowerRef, card: CardUid, _is_auto_play: bool, _resources: &ResourceInfo, pile: PileType, position: CardPilePosition) -> (PileType, CardPilePosition) {
        // MP: `if (card.Owner.Creature != Owner)`
        if g.owner_creature(card) != me.owner {
            return (pile, position);
        }
        if g.card(card).ty() != CardType::Skill {
            return (pile, position);
        }
        (PileType::Exhaust, position)
    }
}}

impl PowerBehavior for CorruptionPower {}
