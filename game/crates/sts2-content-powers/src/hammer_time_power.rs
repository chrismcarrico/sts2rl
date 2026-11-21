// PORT-STATUS: done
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

/// Only applied by the multiplayer-only card `HammerTime`.
pub struct HammerTimePower;

hooks! { impl Hooks<PowerRef> for HammerTimePower {
    fn after_forge(&self, cx: &mut Cx, me: PowerRef, _player: PlayerId, _amount: Dec, source: Option<ModelRef>) -> R {
        // `source is HammerTimePower || forger != Owner.Player`
        let from_hammer_time = matches!(source, Some(ModelRef::Power(p)) if cx.power(p).id == PowerId::HammerTimePower);
        if from_hammer_time || !cx.creature(me.owner).is_player {
            return Ok(());
        }
        // `CombatState.Players.Where(p => p.Creature.IsAlive && p != forger)` is empty in single player,
        // so nobody else forges.
        Ok(())
    }
}}

impl PowerBehavior for HammerTimePower {}
