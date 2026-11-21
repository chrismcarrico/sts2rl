// PORT-STATUS: done
//! `PanachePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PanachePower.cs`
//
// Hooks overridden in C#: AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, DisplayAmount, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PanachePower : PowerModel
// {
//     private class Data
//     {
//         public bool alreadyApplied;
//     }
//     private const int _baseCardsLeft = 5;
//     private const string _cardsLeftKey = "CardsLeft";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override int DisplayAmount => DynamicVars["CardsLeft"].IntValue;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("CardsLeft", 5m));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return;
//         }
//         Data data = GetInternalData<Data>();
//         if (data.alreadyApplied)
//         {
//             DynamicVars["CardsLeft"].BaseValue--;
//             InvokeDisplayAmountChanged();
//             if (DynamicVars["CardsLeft"].IntValue <= 0)
//             {
//                 await Cmd.Wait(0.5f);
//                 await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner);
//                 DynamicVars["CardsLeft"].BaseValue = 5m;
//                 InvokeDisplayAmountChanged();
//             }
//         }
//         data.alreadyApplied = true;
//     }
//     public override Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner))
//         {
//             return Task.CompletedTask;
//         }
//         DynamicVars["CardsLeft"].BaseValue = 5m;
//         InvokeDisplayAmountChanged();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `_baseCardsLeft`
const BASE_CARDS_LEFT: i32 = 5;
/// `Data.alreadyApplied`
pub const ALREADY_APPLIED: usize = 0;
/// `DynamicVars["CardsLeft"].BaseValue` of this instance, as a delta over the canonical 5.
pub const CARDS_LEFT_DELTA: usize = 1;

fn cards_left(g: &Game, me: PowerRef) -> i32 {
    g.power_var(PowerId::PanachePower, Var::CardsLeft).trunc_i32() + g.power(me).data[CARDS_LEFT_DELTA]
}

/// `DynamicVars["CardsLeft"].BaseValue = 5m`
fn reset_cards_left(g: &mut Game, me: PowerRef) {
    let base = g.power_var(PowerId::PanachePower, Var::CardsLeft).trunc_i32();
    g.power_mut(me).data[CARDS_LEFT_DELTA] = BASE_CARDS_LEFT - base;
}

pub struct PanachePower;

hooks! { impl Hooks<PowerRef> for PanachePower {
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner.Player) return;`
        if Some(cx.card(play.card).owner) != cx.player_of(me.owner) {
            return Ok(());
        }
        if cx.power(me).data[ALREADY_APPLIED] != 0 {
            cx.power_mut(me).data[CARDS_LEFT_DELTA] -= 1;
            if cards_left(cx.g, me) <= 0 {
                let enemies = cx.hittable_enemies();
                let amount = Dec::from_i32(cx.power(me).amount);
                CreatureCmd::damage(cx, &enemies, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
                reset_cards_left(cx.g, me);
            }
        }
        cx.power_mut(me).data[ALREADY_APPLIED] = 1;
        Ok(())
    }
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !participants.contains(&me.owner) {
            return Ok(());
        }
        reset_cards_left(cx.g, me);
        Ok(())
    }
}}

impl PowerBehavior for PanachePower {
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        cards_left(g, me)
    }
}
