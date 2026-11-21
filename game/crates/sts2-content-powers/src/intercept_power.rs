// PORT-STATUS: done
//! `InterceptPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/InterceptPower.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, AfterSideTurnEnd
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class InterceptPower : PowerModel
// {
//     private class Data
//     {
//         public readonly List<Creature> coveredCreatures = new List<Creature>();
//     }
//     private const string _coveringKey = "Covering";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("Covering"));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public void AddCoveredCreature(Creature c)
//     {
//         List<Creature> coveredCreatures = GetInternalData<Data>().coveredCreatures;
//         if (!GetInternalData<Data>().coveredCreatures.Contains(c))
//         {
//             coveredCreatures.Add(c);
//         }
//         StringVar stringVar = (StringVar)DynamicVars["Covering"];
//         stringVar.StringValue = "";
//         for (int i = 0; i < coveredCreatures.Count; i++)
//         {
//             stringVar.StringValue += PlatformUtil.GetPlayerName(RunManager.Instance.NetService.Platform, coveredCreatures[i].Player.NetId);
//             if (i == coveredCreatures.Count - 2)
//             {
//                 stringVar.StringValue += ", and ";
//             }
//             else if (i < coveredCreatures.Count - 2)
//             {
//                 stringVar.StringValue += ", ";
//             }
//         }
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return 1m;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         return GetInternalData<Data>().coveredCreatures.Count + 1;
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (side == CombatSide.Enemy)
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

// `Data.coveredCreatures` (a `List<Creature>` used only for `Contains` and `Count`) is a bit set
// over creature handles spread across `data[0..4]`; `CoveredPower.AfterApplied` sets the bits
// (`AddCoveredCreature`).
// MP-OK: the `Covering` StringVar (`GetPlayerName(.., coveredCreatures[i].Player.NetId)`) is the description only.

/// `Data.coveredCreatures.Count`
fn covered_count(g: &Game, me: PowerRef) -> i32 {
    g.power(me).data.iter().map(|w| (*w as u32).count_ones() as i32).sum()
}

pub struct InterceptPower;

// Only applied by `CoveredPower` (multiplayer-only `Intercept`); ported literally.
hooks! { impl Hooks<PowerRef> for InterceptPower {
    fn modify_damage_multiplicative(&self, g: &Game, me: PowerRef, target: Option<CreatureId>, _amount: Dec, props: ValueProp,
                                    _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != Some(me.owner) {
            return Dec::ONE;
        }
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        Dec::from_i32(covered_count(g, me) + 1)
    }
    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, side: CombatSide, _participants: &[CreatureId]) -> R {
        if side == CombatSide::Enemy {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for InterceptPower {}
