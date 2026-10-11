// PORT-STATUS: stub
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
