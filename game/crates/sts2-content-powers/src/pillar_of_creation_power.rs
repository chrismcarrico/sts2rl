// PORT-STATUS: done
//! `PillarOfCreationPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PillarOfCreationPower.cs`
//
// Hooks overridden in C#: AfterCardGeneratedForCombat
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PillarOfCreationPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override async Task AfterCardGeneratedForCombat(CardModel card, Player? creator)
//     {
//         if (creator != null && creator.Creature == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `creator.Creature == Owner` through the hook's creator.

pub struct PillarOfCreationPower;

hooks! { impl Hooks<PowerRef> for PillarOfCreationPower {
    fn after_card_generated_for_combat(&self, cx: &mut Cx, me: PowerRef, _card: CardUid, creator: Option<PlayerId>) -> R {
        if creator.is_some_and(|p| p.creature() == me.owner) {
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for PillarOfCreationPower {}
