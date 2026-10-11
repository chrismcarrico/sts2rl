// PORT-STATUS: stub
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

impl Hooks<OrbRef> for GlassOrb {}

impl OrbBehavior for GlassOrb {
    fn ported(&self) -> bool {
        false
    }
    fn passive_val(&self, _g: &Game, _orb: &OrbInst) -> Dec {
        Dec::ZERO
    }
    fn evoke_val(&self, _g: &Game, _orb: &OrbInst) -> Dec {
        Dec::ZERO
    }
}
