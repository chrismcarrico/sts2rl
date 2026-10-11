// PORT-STATUS: stub
//! `SpeedsterPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SpeedsterPower.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SpeedsterPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override async Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (!fromHandDraw && card.Owner.Creature == Owner && card.Owner.Creature.CombatState.CurrentSide == card.Owner.Creature.Side)
//         {
//             VfxCmd.PlayOnCreatureCenters(CombatState.HittableEnemies, "vfx/vfx_attack_slash");
//             SfxCmd.Play("slash_attack.mp3");
//             await CreatureCmd.Damage(choiceContext, CombatState.HittableEnemies, Amount, ValueProp.Unpowered, Owner, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpeedsterPower;

impl Hooks<PowerRef> for SpeedsterPower {}

impl PowerBehavior for SpeedsterPower {
    fn ported(&self) -> bool {
        false
    }
}
