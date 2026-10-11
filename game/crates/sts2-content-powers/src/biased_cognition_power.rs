// PORT-STATUS: done
//! `BiasedCognitionPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/BiasedCognitionPower.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class BiasedCognitionPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<FocusPower>());
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner))
//         {
//             Flash();
//             await PowerCmd.Apply<FocusPower>(new ThrowingPlayerChoiceContext(), Owner, -Amount, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BiasedCognitionPower;

hooks! { impl Hooks<PowerRef> for BiasedCognitionPower {
    fn after_side_turn_start(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let amount = Dec::from_i32(-cx.power(me).amount);
            PowerCmd::apply(cx, PowerId::FocusPower, me.owner, amount, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for BiasedCognitionPower {}
