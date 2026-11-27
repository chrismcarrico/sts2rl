// PORT-STATUS: done
//! `CrimsonMantlePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CrimsonMantlePower.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CrimsonMantlePower : PowerModel
// {
//     private const string _selfDamageKey = "SelfDamage";
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar("SelfDamage", 0m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner.Player)
//         {
//             Flash();
//             DamageVar damageVar = (DamageVar)DynamicVars["SelfDamage"];
//             await CreatureCmd.Damage(choiceContext, Owner, damageVar.BaseValue, damageVar.Props, Owner, null);
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//         }
//     }
//     public void IncrementSelfDamage()
//     {
//         AssertMutable();
//         DynamicVars["SelfDamage"].BaseValue++;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CrimsonMantlePower;

/// `DynamicVars["SelfDamage"].BaseValue` (canonical 0; `IncrementSelfDamage()` adds 1 per application).
/// The engine has no per-instance power vars, so the instance value lives in a data slot.
pub const SELF_DAMAGE: usize = 0;

hooks! { impl Hooks<PowerRef> for CrimsonMantlePower {
    fn after_player_turn_start(&self, cx: &mut Cx, me: PowerRef, player: PlayerId) -> R {
        // MP: `if (player == Owner.Player)`
        if cx.owner_of(me) == Some(player) {
            let def = PowerId::CrimsonMantlePower.def().vars.iter().find(|v| v.key == Var::SelfDamage).expect("SelfDamage");
            let self_damage = def.base + Dec::from_i32(cx.power(me).data[SELF_DAMAGE]);
            CreatureCmd::damage_one(cx, me.owner, self_damage, def.props, Some(me.owner), None)?;
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::gain_block(cx, me.owner, amount, ValueProp::UNPOWERED, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for CrimsonMantlePower {}
