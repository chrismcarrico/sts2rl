// PORT-STATUS: done
//! `ThunderPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/ThunderPower.cs`
//
// Hooks overridden in C#: AfterOrbEvoked
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class ThunderPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.Evoke),
//         HoverTipFactory.FromOrb<LightningOrb>()
//     });
//     public override async Task AfterOrbEvoked(PlayerChoiceContext choiceContext, OrbModel orb, IEnumerable<Creature> targets)
//     {
//         if (orb.Owner == Owner.Player && orb is LightningOrb)
//         {
//             List<Creature> livingTargets = targets.Where((Creature c) => c.IsAlive).ToList();
//             Flash();
//             SfxCmd.Play("slash_attack.mp3");
//             VfxCmd.PlayOnCreatureCenters(livingTargets, "vfx/vfx_attack_slash");
//             await CreatureCmd.TriggerAnim(orb.Owner.Creature, "Attack", Owner.Player.Character.AttackAnimDelay);
//             await CreatureCmd.Damage(choiceContext, livingTargets, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ThunderPower;

hooks! { impl Hooks<PowerRef> for ThunderPower {
    fn after_orb_evoked(&self, cx: &mut Cx, me: PowerRef, orb: &OrbInst, targets: &[CreatureId]) -> R {
        // MP: `orb.Owner == Owner.Player && orb is LightningOrb`
        if Some(cx.owner(orb.uid)) == cx.owner_of(me) && orb.id == OrbId::LightningOrb {
            let living_targets: Vec<CreatureId> = targets.iter().copied().filter(|&c| cx.is_alive(c)).collect();
            let amount = Dec::from_i32(cx.power(me).amount);
            CreatureCmd::damage(cx, &living_targets, amount, ValueProp::UNPOWERED, Some(me.owner), None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for ThunderPower {}
