// PORT-STATUS: done
//! `MonologuePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/MonologuePower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed, AfterSideTurnEnd
// Other overrides: Type, StackType, DisplayAmount, InstanceType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class MonologuePower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public const string strengthAppliedKey = "StrengthApplied";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType
//     {
//         get
//         {
//             if (DynamicVars["StrengthApplied"].IntValue != 0)
//             {
//                 return PowerStackType.Counter;
//             }
//             return PowerStackType.None;
//         }
//     }
//     public override int DisplayAmount => DynamicVars["StrengthApplied"].IntValue;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(1m),
//         new DynamicVar("StrengthApplied", 0m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner.Creature != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, DynamicVars.Strength.IntValue);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var value))
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, value, Owner, null, silent: true);
//             DynamicVars["StrengthApplied"].BaseValue += (decimal)DynamicVars.Strength.IntValue;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//             await PowerCmd.Apply<StrengthPower>(choiceContext, Owner, -DynamicVars["StrengthApplied"].BaseValue, Owner, null, silent: true);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `DynamicVars.Strength.BaseValue` of this instance, as a delta over the canonical value
/// (the `Monologue` card assigns it right after applying the power).
pub const STRENGTH_DELTA: usize = 0;
/// `DynamicVars["StrengthApplied"].BaseValue` (canonical 0).
pub const STRENGTH_APPLIED: usize = 1;
// `Data.amountsForPlayedCards` (a `Dictionary<CardModel, int>`) is `cards`.

/// `DynamicVars.Strength.IntValue`
fn strength(g: &Game, me: PowerRef) -> i32 {
    g.power_var(PowerId::MonologuePower, Var::StrengthPower).trunc_i32() + g.power(me).data[STRENGTH_DELTA]
}

pub struct MonologuePower;

hooks! { impl Hooks<PowerRef> for MonologuePower {
    fn before_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner.Creature != Owner) return;`
        if cx.owner_creature(play.card) != me.owner {
            return Ok(());
        }
        // `Dictionary.Add` throws on a duplicate key.
        assert!(!cx.power(me).cards.iter().any(|(c, _)| *c == play.card), "An item with the same key has already been added.");
        let value = strength(cx.g, me);
        cx.power_mut(me).cards.push((play.card, value));
        Ok(())
    }
    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        // MP: `cardPlay.Card.Owner == Owner.Player && amountsForPlayedCards.Remove(cardPlay.Card, out value)`
        if Some(cx.card(play.card).owner) == cx.player_of(me.owner) {
            if let Some(i) = cx.power(me).cards.iter().position(|(k, _)| *k == play.card) {
                let (_, value) = cx.power_mut(me).cards.remove(i);
                PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, Dec::from_i32(value), Some(me.owner), None)?;
                let s = strength(cx.g, me);
                cx.power_mut(me).data[STRENGTH_APPLIED] += s;
            }
        }
        Ok(())
    }
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
            let applied = Dec::from_i32(cx.power(me).data[STRENGTH_APPLIED]);
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, -applied, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

// DROPPED: StackType (computed: Counter once StrengthApplied != 0, else None): only decides whether the
// icon shows a number; the engine never branches on a power's stack type.
impl PowerBehavior for MonologuePower {
    fn display_amount(&self, g: &Game, me: PowerRef) -> i32 {
        g.power(me).data[STRENGTH_APPLIED]
    }
}
