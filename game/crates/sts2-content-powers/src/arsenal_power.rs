// PORT-STATUS: done
//! `ArsenalPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ArsenalPower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ArsenalPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), Owner, Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `creator.Creature == Owner` through the hook's creator.

pub struct ArsenalPower;

hooks! { impl Hooks<PowerRef> for ArsenalPower {
    fn after_card_generated_for_combat(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, creator: Option<PlayerId>) -> R {
        // `creator != null && creator.Creature == Owner`
        if creator.is_some_and(|p| p.creature() == me.owner) {
            let amount = Dec::from_i32(cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::StrengthPower, me.owner, amount, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ArsenalPower {}
