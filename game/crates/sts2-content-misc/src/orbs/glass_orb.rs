// PORT-STATUS: done
//! `GlassOrb` (orb). C# source: `src/MegaCrit.Sts2.Core.Models.Orbs/GlassOrb.cs`
//
// Other overrides: ChannelSfx, DarkenedColor, PassiveVal, EvokeVal, BeforeTurnEndOrbTrigger, Passive, Evoke
//
// namespace MegaCrit.Sts2.Core.Models.Orbs;
// public class GlassOrb : OrbModel
// {
//     private decimal _passiveVal = 4m;
//     protected override string ChannelSfx => "event:/sfx/characters/defect/defect_glass_channel";
//     public override Color DarkenedColor => new Color("008585");
//     public override decimal PassiveVal => ModifyOrbValue(_passiveVal);
//     public override decimal EvokeVal => PassiveVal * 2m;
//     public override async Task BeforeTurnEndOrbTrigger(PlayerChoiceContext choiceContext)
//     {
//         await Passive(choiceContext, null);
//     }
//     public override async Task Passive(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         List<Creature> targets = CombatState.HittableEnemies.Where((Creature e) => e.IsHittable).ToList();
//         decimal passiveVal = PassiveVal;
//         if (!(passiveVal <= 0m))
//         {
//             Trigger();
//             PlayPassiveSfx();
//             _passiveVal = Math.Max(0m, _passiveVal - 1m);
//             await CreatureCmd.Damage(choiceContext, targets, passiveVal, ValueProp.Unpowered, Owner.Creature);
//         }
//     }
//     public override async Task<IEnumerable<Creature>> Evoke(PlayerChoiceContext playerChoiceContext)
//     {
//         List<Creature> enemies = CombatState.HittableEnemies.Where((Creature e) => e.IsHittable).ToList();
//         if (EvokeVal <= 0m)
//         {
//             return Array.Empty<Creature>();
//         }
//         await CreatureCmd.Damage(playerChoiceContext, enemies, EvokeVal, ValueProp.Unpowered, Owner.Creature);
//         return enemies;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GlassOrb;

// `_passiveVal` lives in `OrbInst::value` (initially 4).

impl Hooks<OrbRef> for GlassOrb {}

impl OrbBehavior for GlassOrb {
    fn initial_value(&self) -> Dec {
        dec!(4)
    }
    fn passive_val(&self, g: &Game, orb: &OrbInst) -> Dec {
        hook::modify_orb_value(g, orb, orb.value)
    }
    fn evoke_val(&self, g: &Game, orb: &OrbInst) -> Dec {
        self.passive_val(g, orb) * dec!(2)
    }
    fn before_turn_end_orb_trigger(&self, cx: &mut Cx, me: OrbRef) -> R {
        self.passive(cx, me, None)
    }
    fn passive(&self, cx: &mut Cx, me: OrbRef, _target: Option<CreatureId>) -> R {
        let Some(orb) = cx.orb(me).cloned() else { return Ok(()) };
        let targets: Vec<CreatureId> = cx.hittable_enemies().into_iter().filter(|&e| cx.is_hittable(e)).collect();
        let passive_val = self.passive_val(cx.g, &orb);
        if !(passive_val <= Dec::ZERO) {
            if let Some(o) = cx.orb_mut(me) {
                o.value = (o.value - Dec::ONE).max(Dec::ZERO);
            }
            CreatureCmd::damage(cx, &targets, passive_val, ValueProp::UNPOWERED, Some(cx.owner_creature(me)), None)?;
        }
        Ok(())
    }
    fn evoke(&self, cx: &mut Cx, orb: &OrbInst) -> R<Vec<CreatureId>> {
        let enemies: Vec<CreatureId> = cx.hittable_enemies().into_iter().filter(|&e| cx.is_hittable(e)).collect();
        if self.evoke_val(cx.g, orb) <= Dec::ZERO {
            return Ok(Vec::new());
        }
        let value = self.evoke_val(cx.g, orb);
        CreatureCmd::damage(cx, &enemies, value, ValueProp::UNPOWERED, Some(cx.owner_creature(orb.uid)), None)?;
        Ok(enemies)
    }
}
