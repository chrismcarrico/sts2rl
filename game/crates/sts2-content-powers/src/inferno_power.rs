// PORT-STATUS: done
//! `InfernoPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/InfernoPower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart, AfterDamageReceived
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class InfernoPower : PowerModel
// {
//     private const string _selfDamageKey = "SelfDamage";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar("SelfDamage", 0m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player)
//         {
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(NFireSmokePuffVfx.Create(Owner));
//             await Cmd.CustomScaledWait(0.2f, 0.4f);
//             DamageVar damageVar = (DamageVar)DynamicVars["SelfDamage"];
//             await CreatureCmd.Damage(choiceContext, Owner, damageVar.BaseValue, damageVar.Props, Owner, null);
//         }
//     }
//     public override async Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner || result.UnblockedDamage <= 0 || Owner.CombatState.CurrentSide != Owner.Side)
//         {
//             return;
//         }
//         foreach (Creature hittableEnemy in CombatState.HittableEnemies)
//         {
//             NFireBurstVfx child = NFireBurstVfx.Create(hittableEnemy, 0.75f);
//             NCombatRoom.Instance?.CombatVfxContainer.AddChildSafely(child);
//         }
//         await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//     }
//     public void IncrementSelfDamage()
//     {
//         AssertMutable();
//         DynamicVars["SelfDamage"].BaseValue++;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct InfernoPower;

/// `DynamicVars["SelfDamage"].BaseValue` (canonical 0; `IncrementSelfDamage()` adds 1 per application).
/// The engine has no per-instance power vars, so the instance value lives in a data slot.
pub const SELF_DAMAGE: usize = 0;

hooks! { impl Hooks<PowerRef> for InfernoPower {
    fn after_player_turn_start(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.owner_of(me) == Some(player) {
            let def = PowerId::InfernoPower.def().vars.iter().find(|v| v.key == Var::SelfDamage).expect("SelfDamage");
            let self_damage = def.base + Dec::from_i32(cx.power(me).data[SELF_DAMAGE]);
            CreatureCmd::damage_one(cx, me.owner, self_damage, def.props, Some(me.owner), None)?;
        }
        Ok(())
    }

    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, result: &DamageResult, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if target != me.owner || result.unblocked_damage <= 0 || cx.combat().side != cx.creature(me.owner).side {
            return Ok(());
        }
        let targets = cx.hittable_enemies();
        let amount = Dec::from_i32(cx.power(me).amount);
        CreatureCmd::damage(cx, &targets, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
        Ok(())
    }
}}

impl PowerBehavior for InfernoPower {}
