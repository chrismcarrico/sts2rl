// PORT-STATUS: done
//! `DarkOrb` (orb). C# source: `src/MegaCrit.Sts2.Core.Models.Orbs/DarkOrb.cs`
//
// Other overrides: ChannelSfx, DarkenedColor, PassiveVal, EvokeVal, BeforeTurnEndOrbTrigger, Passive, Evoke
//
// namespace MegaCrit.Sts2.Core.Models.Orbs;
// public class DarkOrb : OrbModel
// {
//     private decimal _evokeVal = 6m;
//     protected override string ChannelSfx => "event:/sfx/characters/defect/defect_dark_channel";
//     public override Color DarkenedColor => new Color("9001d3");
//     public override decimal PassiveVal => ModifyOrbValue(6m);
//     public override decimal EvokeVal => _evokeVal;
//     public override async Task BeforeTurnEndOrbTrigger(PlayerChoiceContext choiceContext)
//     {
//         await Passive(choiceContext, null);
//     }
//     public override Task Passive(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         if (target != null)
//         {
//             throw new InvalidOperationException("Dark orbs cannot target creatures.");
//         }
//         Trigger();
//         _evokeVal += PassiveVal;
//         NCombatRoom.Instance?.GetCreatureNode(Owner.Creature)?.OrbManager?.UpdateVisuals(OrbEvokeType.None);
//         return Task.CompletedTask;
//     }
//     public override async Task<IEnumerable<Creature>> Evoke(PlayerChoiceContext playerChoiceContext)
//     {
//         IReadOnlyList<Creature> hittableEnemies = CombatState.HittableEnemies;
//         if (hittableEnemies.Count == 0)
//         {
//             return Array.Empty<Creature>();
//         }
//         PlayEvokeSfx();
//         Creature weakestEnemy = hittableEnemies.MinBy((Creature c) => c.CurrentHp);
//         await CreatureCmd.Damage(playerChoiceContext, weakestEnemy, EvokeVal, ValueProp.Unpowered, Owner.Creature);
//         return new _003C_003Ez__ReadOnlySingleElementList<Creature>(weakestEnemy);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DarkOrb;

// `_evokeVal` lives in `OrbInst::value` (initially 6).

impl Hooks<OrbRef> for DarkOrb {}

impl OrbBehavior for DarkOrb {
    fn initial_value(&self) -> Dec {
        dec!(6)
    }
    fn passive_val(&self, g: &Game, orb: &OrbInst) -> Dec {
        hook::modify_orb_value(g, orb, dec!(6))
    }
    fn evoke_val(&self, _g: &Game, orb: &OrbInst) -> Dec {
        orb.value
    }
    fn before_turn_end_orb_trigger(&self, cx: &mut Cx, me: OrbRef) -> R {
        self.passive(cx, me, None)
    }
    fn passive(&self, cx: &mut Cx, me: OrbRef, target: Option<CreatureId>) -> R {
        assert!(target.is_none(), "Dark orbs cannot target creatures.");
        let Some(orb) = cx.orb(me).cloned() else { return Ok(()) };
        let passive = self.passive_val(cx.g, &orb);
        if let Some(o) = cx.orb_mut(me) {
            o.value += passive;
        }
        Ok(())
    }
    fn evoke(&self, cx: &mut Cx, orb: &OrbInst) -> R<Vec<CreatureId>> {
        let hittable_enemies = cx.hittable_enemies();
        if hittable_enemies.is_empty() {
            return Ok(Vec::new());
        }
        // `MinBy(c => c.CurrentHp)`: the first enemy with the lowest HP.
        let mut weakest = hittable_enemies[0];
        for &e in &hittable_enemies[1..] {
            if cx.creature(e).hp < cx.creature(weakest).hp {
                weakest = e;
            }
        }
        let value = self.evoke_val(cx.g, orb);
        CreatureCmd::damage_one(cx, weakest, value, ValueProp::UNPOWERED, Some(cx.owner_creature(orb.uid)), None)?;
        Ok(vec![weakest])
    }
}
