// PORT-STATUS: stub
//! `HammerTimePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/HammerTimePower.cs`
//
// Hooks overridden in C#: AfterForge
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class HammerTimePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public override async Task AfterForge(decimal amount, Player forger, AbstractModel? source)
//     {
//         if (source is HammerTimePower || forger != Owner.Player)
//         {
//             return;
//         }
//         IEnumerable<Player> enumerable = CombatState.Players.Where((Player p) => p.Creature.IsAlive && p != forger);
//         foreach (Player item in enumerable)
//         {
//             await ForgeCmd.Forge(amount, item, this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HammerTimePower;

impl Hooks<PowerRef> for HammerTimePower {}

impl PowerBehavior for HammerTimePower {
    fn ported(&self) -> bool {
        false
    }
}
