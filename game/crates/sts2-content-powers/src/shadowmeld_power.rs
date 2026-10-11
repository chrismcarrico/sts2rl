// PORT-STATUS: done
//! `ShadowmeldPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShadowmeldPower.cs`
//
// Hooks overridden in C#: ModifyBlockMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShadowmeldPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (Owner != target)
//         {
//             return 1m;
//         }
//         return (decimal)Math.Pow(2.0, Amount);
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

pub struct ShadowmeldPower;

hooks! { impl Hooks<PowerRef> for ShadowmeldPower {
    fn modify_block_multiplicative(&self, g: &Game, me: PowerRef, target: CreatureId, _block: Dec, _props: ValueProp, _card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        if me.owner != target {
            return Dec::ONE;
        }
        // `(decimal)Math.Pow(2.0, Amount)`: exact for the amounts a combat can reach (the
        // double-to-decimal conversion only starts rounding at 2^50).
        Dec::from_i64(1i64 << g.power(me).amount.clamp(0, 62))
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ShadowmeldPower {}
