// PORT-STATUS: stub
//! `PlasmaOrb` (orb). C# source: `src/MegaCrit.Sts2.Core.Models.Orbs/PlasmaOrb.cs`
//
// Other overrides: ChannelSfx, DarkenedColor, PassiveVal, EvokeVal, AfterTurnStartOrbTrigger, Passive, Evoke
//
// namespace MegaCrit.Sts2.Core.Models.Orbs;
// public class PlasmaOrb : OrbModel
// {
//     protected override string ChannelSfx => "event:/sfx/characters/defect/defect_plasma_channel";
//     public override Color DarkenedColor => new Color("008585");
//     public override decimal PassiveVal => 1m;
//     public override decimal EvokeVal => 2m;
//     public override async Task AfterTurnStartOrbTrigger(PlayerChoiceContext choiceContext)
//     {
//         await Passive(choiceContext, null);
//     }
//     public override async Task Passive(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         if (target != null)
//         {
//             throw new InvalidOperationException("Plasma orbs cannot target creatures.");
//         }
//         Trigger();
//         await PlayerCmd.GainEnergy(PassiveVal, Owner);
//     }
//     public override async Task<IEnumerable<Creature>> Evoke(PlayerChoiceContext playerChoiceContext)
//     {
//         PlayEvokeSfx();
//         await PlayerCmd.GainEnergy(EvokeVal, Owner);
//         return new _003C_003Ez__ReadOnlySingleElementList<Creature>(Owner.Creature);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PlasmaOrb;

impl Hooks<OrbRef> for PlasmaOrb {}

impl OrbBehavior for PlasmaOrb {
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
