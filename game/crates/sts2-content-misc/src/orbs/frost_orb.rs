// PORT-STATUS: done
//! `FrostOrb` (orb). C# source: `src/MegaCrit.Sts2.Core.Models.Orbs/FrostOrb.cs`
//
// Other overrides: ChannelSfx, DarkenedColor, PassiveVal, EvokeVal, BeforeTurnEndOrbTrigger, Passive, Evoke
//
// namespace MegaCrit.Sts2.Core.Models.Orbs;
// public class FrostOrb : OrbModel
// {
//     protected override string ChannelSfx => "event:/sfx/characters/defect/defect_frost_channel";
//     public override Color DarkenedColor => new Color("7860a7");
//     public override decimal PassiveVal => ModifyOrbValue(2m);
//     public override decimal EvokeVal => ModifyOrbValue(5m);
//     public override async Task BeforeTurnEndOrbTrigger(PlayerChoiceContext choiceContext)
//     {
//         await Passive(choiceContext, null);
//     }
//     public override async Task Passive(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         if (target != null)
//         {
//             throw new InvalidOperationException("Frost orbs cannot target creatures.");
//         }
//         Trigger();
//         PlayPassiveSfx();
//         await CreatureCmd.GainBlock(Owner.Creature, PassiveVal, ValueProp.Unpowered, null);
//     }
//     public override async Task<IEnumerable<Creature>> Evoke(PlayerChoiceContext playerChoiceContext)
//     {
//         PlayEvokeSfx();
//         await CreatureCmd.GainBlock(Owner.Creature, EvokeVal, ValueProp.Unpowered, null);
//         return new _003C_003Ez__ReadOnlySingleElementList<Creature>(Owner.Creature);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FrostOrb;

impl Hooks<OrbRef> for FrostOrb {}

impl OrbBehavior for FrostOrb {
    fn passive_val(&self, g: &Game, orb: &OrbInst) -> Dec {
        hook::modify_orb_value(g, orb, dec!(2))
    }
    fn evoke_val(&self, g: &Game, orb: &OrbInst) -> Dec {
        hook::modify_orb_value(g, orb, dec!(5))
    }
    fn before_turn_end_orb_trigger(&self, cx: &mut Cx, me: OrbRef) -> R {
        self.passive(cx, me, None)
    }
    fn passive(&self, cx: &mut Cx, me: OrbRef, target: Option<CreatureId>) -> R {
        assert!(target.is_none(), "Frost orbs cannot target creatures.");
        let Some(orb) = cx.orb(me).cloned() else { return Ok(()) };
        let value = self.passive_val(cx.g, &orb);
        CreatureCmd::gain_block(cx, cx.owner_creature(me), value, ValueProp::UNPOWERED, None)?;
        Ok(())
    }
    fn evoke(&self, cx: &mut Cx, orb: &OrbInst) -> R<Vec<CreatureId>> {
        let value = self.evoke_val(cx.g, orb);
        let owner = cx.owner_creature(orb.uid);
        CreatureCmd::gain_block(cx, owner, value, ValueProp::UNPOWERED, None)?;
        Ok(vec![owner])
    }
}
