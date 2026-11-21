// PORT-STATUS: done
//! `HailstormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HailstormPower.cs`
//
// Hooks overridden in C#: BeforeSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HailstormPower : PowerModel
// {
//     public const string frostOrbKey = "FrostOrbs";
//     public const int frostOrbCount = 1;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromOrb<FrostOrb>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("FrostOrbs", 1m));
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             int num = Owner.Player.PlayerCombatState.OrbQueue.Orbs.Count((OrbModel o) => o is FrostOrb);
//             if (num >= DynamicVars["FrostOrbs"].IntValue)
//             {
//                 Flash();
//                 await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HailstormPower;

hooks! { impl Hooks<PowerRef> for HailstormPower {
    fn before_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            let num = cx.pc(cx.owner(me)).orbs.iter().filter(|o| o.id == OrbId::FrostOrb).count() as i32;
            if num >= cx.power_var(PowerId::HailstormPower, Var::FrostOrbs).trunc_i32() {
                let targets = cx.hittable_enemies();
                let amount = Dec::from_i32(cx.power(me).amount);
                CreatureCmd::damage(cx, &targets, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for HailstormPower {}
