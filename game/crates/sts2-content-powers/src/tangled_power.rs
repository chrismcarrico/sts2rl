// PORT-STATUS: done
//! `TangledPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/TangledPower.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, AfterSideTurnEnd, TryModifyEnergyCostInCombat
// Other overrides: Type, StackType, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class TangledPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     public override async Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         IEnumerable<CardModel> enumerable = Owner.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Type == CardType.Attack);
//         foreach (CardModel item in enumerable)
//         {
//             await CardCmd.Afflict<Entangled>(item, 1m);
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Owner == Owner.Player && card.Affliction == null && card.Type == CardType.Attack)
//         {
//             await CardCmd.Afflict<Entangled>(card, 1m);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         IEnumerable<CardModel> enumerable = oldOwner.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Affliction is Entangled);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.ClearAffliction(item);
//         }
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyEnergyCostInCombat(CardModel card, decimal originalCost, out decimal modifiedCost)
//     {
//         if (!(card.Affliction is Entangled) || card.Owner != Owner.Player)
//         {
//             modifiedCost = originalCost;
//             return false;
//         }
//         modifiedCost = originalCost + (decimal)Amount;
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_powers_shared::{clear_afflictions, has_affliction};

pub struct TangledPower;

hooks! { impl Hooks<PowerRef> for TangledPower {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        // MP: `card.Owner == Owner.Player && ...`
        if cx.player_of(me.owner) == Some(cx.card(card).owner) && cx.card(card).afflict.is_none() && cx.card(card).ty() == CardType::Attack {
            CardCmd::afflict(cx, AfflictionId::Entangled, card, Dec::ONE)?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

    fn try_modify_energy_cost_in_combat(&self, g: &Game, me: PowerRef, card: CardUid, original_cost: Dec) -> Option<Dec> {
        // MP: `if (!(card.Affliction is Entangled) || card.Owner != Owner.Player) return false;`
        if !has_affliction(g, card, AfflictionId::Entangled) || g.player_of(me.owner) != Some(g.card(card).owner) {
            return None;
        }
        Some(original_cost + Dec::from_i32(g.power(me).amount))
    }
}}

impl PowerBehavior for TangledPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // `Owner.Player.PlayerCombatState.AllCards` (throws in C# when the owner is not a player).
        if let Some(p) = cx.player_of(me.owner) {
            for c in cx.g.combat_cards_of(p) {
                if cx.card(c).ty() == CardType::Attack {
                    CardCmd::afflict(cx, AfflictionId::Entangled, c, Dec::ONE)?;
                }
            }
        }
        Ok(())
    }

    fn after_removed(&self, cx: &mut Cx, _me: PowerRef, old_owner: CreatureId) -> R {
        if let Some(p) = cx.player_of(old_owner) {
            clear_afflictions(cx.g, p, AfflictionId::Entangled);
        }
        Ok(())
    }
}
