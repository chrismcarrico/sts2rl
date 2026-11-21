// PORT-STATUS: done
//! `LightningOrb` (orb). C# source: `src/MegaCrit.Sts2.Core.Models.Orbs/LightningOrb.cs`
//
// Other overrides: PassiveSfx, EvokeSfx, ChannelSfx, DarkenedColor, PassiveVal, EvokeVal, BeforeTurnEndOrbTrigger, Passive, Evoke
//
// namespace MegaCrit.Sts2.Core.Models.Orbs;
// public class LightningOrb : OrbModel
// {
//     protected override string PassiveSfx => "event:/sfx/characters/defect/defect_lightning_passive";
//     protected override string EvokeSfx => "event:/sfx/characters/defect/defect_lightning_evoke";
//     protected override string ChannelSfx => "event:/sfx/characters/defect/defect_lightning_channel";
//     public override Color DarkenedColor => new Color("796606");
//     public override decimal PassiveVal => ModifyOrbValue(3m);
//     public override decimal EvokeVal => ModifyOrbValue(8m);
//     public override async Task BeforeTurnEndOrbTrigger(PlayerChoiceContext choiceContext)
//     {
//         await Passive(choiceContext, null);
//     }
//     public override async Task Passive(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         Trigger();
//         await ApplyLightningDamage(PassiveVal, target, choiceContext);
//     }
//     public override async Task<IEnumerable<Creature>> Evoke(PlayerChoiceContext playerChoiceContext)
//     {
//         return await ApplyLightningDamage(EvokeVal, null, playerChoiceContext);
//     }
//     private async Task<IEnumerable<Creature>> ApplyLightningDamage(decimal value, Creature? target, PlayerChoiceContext choiceContext)
//     {
//         List<Creature> list = (from e in CombatState.GetOpponentsOf(Owner.Creature)
//             where e.IsHittable
//             select e).ToList();
//         if (list.Count == 0)
//         {
//             return Array.Empty<Creature>();
//         }
//         IReadOnlyList<Creature> targets = ((target == null) ? new _003C_003Ez__ReadOnlySingleElementList<Creature>(Owner.RunState.Rng.CombatTargets.NextItem(list)) : new _003C_003Ez__ReadOnlySingleElementList<Creature>(target));
//         foreach (Creature item in targets)
//         {
//             VfxCmd.PlayOnCreature(item, "vfx/vfx_attack_lightning");
//         }
//         PlayEvokeSfx();
//         await CreatureCmd.Damage(choiceContext, targets, value, ValueProp.Unpowered, Owner.Creature);
//         return targets;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LightningOrb;

impl Hooks<OrbRef> for LightningOrb {}

/// `ApplyLightningDamage(value, target, choiceContext)`
fn apply_lightning_damage(cx: &mut Cx, me: OrbRef, value: Dec, target: Option<CreatureId>) -> R<Vec<CreatureId>> {
    let owner = cx.owner_creature(me);
    let list: Vec<CreatureId> = cx.opponents_of(owner).into_iter().filter(|&e| cx.is_hittable(e)).collect();
    if list.is_empty() {
        return Ok(Vec::new());
    }
    let targets: Vec<CreatureId> = match target {
        None => vec![cx.rng(Stream::CombatTargets).next_item(&list).expect("non-empty")],
        Some(t) => vec![t],
    };
    CreatureCmd::damage(cx, &targets, value, ValueProp::UNPOWERED, Some(owner), None)?;
    Ok(targets)
}

impl OrbBehavior for LightningOrb {
    fn passive_val(&self, g: &Game, orb: &OrbInst) -> Dec {
        hook::modify_orb_value(g, orb, dec!(3))
    }
    fn evoke_val(&self, g: &Game, orb: &OrbInst) -> Dec {
        hook::modify_orb_value(g, orb, dec!(8))
    }
    fn before_turn_end_orb_trigger(&self, cx: &mut Cx, me: OrbRef) -> R {
        self.passive(cx, me, None)
    }
    fn passive(&self, cx: &mut Cx, me: OrbRef, target: Option<CreatureId>) -> R {
        let Some(orb) = cx.orb(me).cloned() else { return Ok(()) };
        let value = self.passive_val(cx.g, &orb);
        apply_lightning_damage(cx, me, value, target)?;
        Ok(())
    }
    fn evoke(&self, cx: &mut Cx, orb: &OrbInst) -> R<Vec<CreatureId>> {
        let value = self.evoke_val(cx.g, orb);
        apply_lightning_damage(cx, orb.uid, value, None)
    }
}
