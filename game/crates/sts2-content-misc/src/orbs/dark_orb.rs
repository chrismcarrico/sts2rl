// PORT-STATUS: stub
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

impl Hooks<OrbRef> for DarkOrb {}

impl OrbBehavior for DarkOrb {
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
