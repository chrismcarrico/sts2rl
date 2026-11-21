// PORT-STATUS: done
//! `Metronome` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Metronome.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterOrbChanneled, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public class Metronome : RelicModel
// {
//     private const string _orbCountKey = "OrbCount";
//     private bool _isActivating;
//     private int _orbsChanneled;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool ShowCounter
//     {
//         get
//         {
//             if (CombatManager.Instance.IsInProgress)
//             {
//                 if (OrbsChanneled >= DynamicVars["OrbCount"].IntValue)
//                 {
//                     return IsActivating;
//                 }
//                 return true;
//             }
//             return false;
//         }
//     }
//     public override int DisplayAmount => Math.Min(OrbsChanneled, DynamicVars["OrbCount"].IntValue);
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(30m, ValueProp.Unpowered),
//         new DynamicVar("OrbCount", 7m)
//     });
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             UpdateDisplay();
//         }
//     }
//     private int OrbsChanneled
//     {
//         get
//         {
//             return _orbsChanneled;
//         }
//         set
//         {
//             AssertMutable();
//             _orbsChanneled = value;
//             UpdateDisplay();
//         }
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (!(room is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         OrbsChanneled = 0;
//         UpdateDisplay();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterOrbChanneled(PlayerChoiceContext choiceContext, Player player, OrbModel orb)
//     {
//         if (player == Owner)
//         {
//             OrbsChanneled++;
//             if (OrbsChanneled == DynamicVars["OrbCount"].IntValue)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, DynamicVars.Damage, Owner.Creature);
//             }
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         Status = RelicStatus.Normal;
//         OrbsChanneled = 0;
//         UpdateDisplay();
//         return Task.CompletedTask;
//     }
//     private void UpdateDisplay()
//     {
//         int intValue = DynamicVars["OrbCount"].IntValue;
//         if (OrbsChanneled == intValue - 1 && !IsActivating)
//         {
//             Status = RelicStatus.Active;
//         }
//         else
//         {
//             Status = RelicStatus.Normal;
//         }
//         InvokeDisplayAmountChanged();
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Metronome;

/// `_orbsChanneled`
const ORBS_CHANNELED: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: drive the relic's flash and status only.

hooks! { impl Hooks<RelicRef> for Metronome {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if !room.is_combat {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[ORBS_CHANNELED] = 0;
        Ok(())
    }

    fn after_orb_channeled(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, _orb: OrbRef) -> R {
        // MP: `if (player == Owner)`
        if player != cx.owner(me) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[ORBS_CHANNELED] += 1;
        if cx.relic(me).unwrap().state[ORBS_CHANNELED] == cx.relic_var(RelicId::Metronome, Var::OrbCount).trunc_i32() {
            // `CreatureCmd.Damage(ctx, targets, DynamicVars.Damage, Owner.Creature)`: the var's value and props (Unpowered).
            let targets = cx.hittable_enemies();
            let damage = cx.relic_var(RelicId::Metronome, Var::Damage);
            CreatureCmd::damage(cx, &targets, damage, ValueProp::UNPOWERED, Some(cx.owner_creature(me)), None)?;
        }
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[ORBS_CHANNELED] = 0;
        Ok(())
    }
}}

impl RelicBehavior for Metronome {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        // `ShowCounter` (minus the `IsActivating` animation window) and `DisplayAmount`.
        let count = g.relic_var(RelicId::Metronome, Var::OrbCount).trunc_i32();
        let channeled = g.relic(me).unwrap().state[ORBS_CHANNELED];
        if hook::in_progress(g) && channeled < count {
            Some(channeled.min(count))
        } else {
            None
        }
    }
}
