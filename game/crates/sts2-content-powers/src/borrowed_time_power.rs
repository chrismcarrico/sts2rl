// PORT-STATUS: done
//! `BorrowedTimePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BorrowedTimePower.cs`
//
// Hooks overridden in C#: TryModifyEnergyCostInCombat, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BorrowedTimePower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override bool TryModifyEnergyCostInCombat(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         modifiedCost = originalCost;
//         if (card.Owner.Creature != Owner)
//         {
//             return false;
//         }
//         modifiedCost = originalCost + (decimal)Amount;
//         return true;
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

pub struct BorrowedTimePower;

hooks! { impl Hooks<PowerRef> for BorrowedTimePower {
    fn try_modify_energy_cost_in_combat(&self, g: &Game, me: PowerRef, _card: CardUid, original_cost: Dec) -> Option<Dec> {
        // MP: `if (card.Owner.Creature != Owner) return false;`
        if g.owner_creature(_card) != me.owner {
            return None;
        }
        Some(original_cost + Dec::from_i32(g.power(me).amount))
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for BorrowedTimePower {}
