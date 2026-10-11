// PORT-STATUS: done
//! `ConquerorPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ConquerorPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ConquerorPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromCardWithCardHoverTips<SovereignBlade>();
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!(cardSource is SovereignBlade))
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ConquerorPower;

hooks! { impl Hooks<PowerRef> for ConquerorPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        // `!(cardSource is SovereignBlade)`
        if !card_source.is_some_and(|c| g.card(c).id == CardId::SovereignBlade) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        dec!(2)
    }
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ConquerorPower {}
