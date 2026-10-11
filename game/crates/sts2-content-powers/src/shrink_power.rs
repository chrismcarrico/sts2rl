// PORT-STATUS: done
//! `ShrinkPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ShrinkPower.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd, AfterDeath, ModifyDamageMultiplicative
// Other overrides: Type, StackType, AllowNegative, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ShrinkPower : PowerModel
// {
//     public const decimal damageDecrease = 30m;
//     private const string _damageDecreaseKey = "DamageDecrease";
//     private const string _applierNameKey = "ApplierName";
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType
//     {
//         get
//         {
//             if (!IsInfinite)
//             {
//                 return PowerStackType.Counter;
//             }
//             return PowerStackType.Single;
//         }
//     }
//     public override bool AllowNegative => true;
//     private bool IsInfinite => Amount < 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("DamageDecrease", 30m),
//         new StringVar("ApplierName")
//     });
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         if (Owner.Monster is Vantom vantom)
//         {
//             vantom.ScaleTo(0.5f, 0.75f);
//         }
//         else
//         {
//             NCombatRoom.Instance?.GetCreatureNode(Owner)?.ScaleTo(0.5f, 0.75);
//         }
//         Creature applier2 = Applier;
//         if (applier2 != null && applier2.IsMonster)
//         {
//             ((StringVar)DynamicVars["ApplierName"]).StringValue = Applier.Monster.Title.GetFormattedText();
//         }
//         return Task.CompletedTask;
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         if (oldOwner.Monster is Vantom vantom)
//         {
//             vantom.ScaleTo(1f, 0.75f);
//         }
//         else
//         {
//             NCombatRoom.Instance?.GetCreatureNode(oldOwner)?.ScaleTo(1f, 0.75);
//         }
//         return Task.CompletedTask;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!IsInfinite && participants.Contains(Owner))
//         {
//             await PowerCmd.Decrement(this);
//         }
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (!wasRemovalPrevented && creature == Applier)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (Owner != dealer)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return (100m - DynamicVars["DamageDecrease"].BaseValue) / 100m;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ShrinkPower;

/// `IsInfinite`
fn is_infinite(g: &Game, me: PowerRef) -> bool {
    g.power(me).amount < 0
}

hooks! { impl Hooks<PowerRef> for ShrinkPower {
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if !is_infinite(cx.g, me) && participants.contains(&me.owner) {
            PowerCmd::decrement(cx, me)?;
        }
        Ok(())
    }

    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if !was_removal_prevented && Some(creature) == cx.power(me).applier {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }

    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if Some(me.owner) != dealer {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        (Dec::from_i32(100) - g.power_var(PowerId::ShrinkPower, Var::DamageDecrease)) / Dec::from_i32(100)
    }
}}

// DROPPED: AfterApplied / AfterRemoved: scale the creature node and fill the `ApplierName` string var.
// The dynamic `StackType` (Single while infinite) only changes how the amount is displayed.
impl PowerBehavior for ShrinkPower {}
