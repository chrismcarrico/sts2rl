// PORT-STATUS: done
//! `WongosMysteryTicket` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WongosMysteryTicket.cs`
//
// Hooks overridden in C#: AfterCombatEnd, TryModifyRewards, AfterModifyingRewards
// Other overrides: Rarity, IsUsedUp, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WongosMysteryTicket : RelicModel
// {
//     private const string _remainingCombatsKey = "RemainingCombats";
//     public const int combatsToActivate = 5;
//     public const int relicCount = 3;
//     private int _combatsFinished;
//     private bool _gaveRelic;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool IsUsedUp => GaveRelic;
//     public override bool ShowCounter => DisplayAmount > 0;
//     public override int DisplayAmount => 5 - CombatsFinished;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new RepeatVar(3),
//         new DynamicVar("RemainingCombats", 5m)
//     });
//     [SavedProperty]
//     public int CombatsFinished
//     {
//         get
//         {
//             return _combatsFinished;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsFinished = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty]
//     public bool GaveRelic
//     {
//         get
//         {
//             return _gaveRelic;
//         }
//         set
//         {
//             AssertMutable();
//             _gaveRelic = value;
//             InvokeDisplayAmountChanged();
//             if (_gaveRelic)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         CombatsFinished++;
//         int num = 5 - CombatsFinished;
//         DynamicVars["RemainingCombats"].BaseValue = decimal.Max(num, 0m);
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyRewards(Player player, List<Reward> rewards, AbstractRoom? room)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (!(room is CombatRoom))
//         {
//             return false;
//         }
//         if (GaveRelic)
//         {
//             return false;
//         }
//         int num = 5 - CombatsFinished;
//         if (num > 0)
//         {
//             return false;
//         }
//         for (int i = 0; i < DynamicVars.Repeat.IntValue; i++)
//         {
//             rewards.Add(new RelicReward(player));
//         }
//         return true;
//     }
//     public override Task AfterModifyingRewards()
//     {
//         Flash();
//         GaveRelic = true;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WongosMysteryTicket;

/// `CombatsFinished` (`[SavedProperty]`)
const COMBATS_FINISHED: usize = 0;
/// `GaveRelic` (`[SavedProperty]`)
const GAVE_RELIC: usize = 1;
/// `combatsToActivate`
const COMBATS_TO_ACTIVATE: i32 = 5;

hooks! { impl Hooks<RelicRef> for WongosMysteryTicket {
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[COMBATS_FINISHED] += 1;
        Ok(())
    }
    fn try_modify_rewards(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, rewards: &mut Vec<Reward>, room: Option<&RoomInfo>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if !room.is_some_and(|r| r.is_combat) {
            return Ok(());
        }
        let st = cx.relic(me).unwrap().state;
        if st[GAVE_RELIC] != 0 {
            return Ok(());
        }
        let num = COMBATS_TO_ACTIVATE - st[COMBATS_FINISHED];
        if num > 0 {
            return Ok(());
        }
        for _ in 0..cx.relic_var(RelicId::WongosMysteryTicket, Var::Repeat).trunc_i32() {
            rewards.push(Reward::random_relic());
        }
        *modified = true;
        Ok(())
    }
    fn after_modifying_rewards(&self, cx: &mut Cx, me: RelicRef) -> R {
        cx.relic_mut(me).unwrap().state[GAVE_RELIC] = 1;
        Ok(())
    }
}}

impl RelicBehavior for WongosMysteryTicket {
    /// `DynamicVars["RemainingCombats"].BaseValue = decimal.Max(5 - CombatsFinished, 0m)`
    fn text_vars(&self, _g: &Game, inst: Option<&RelicInst>) -> Vec<(&'static str, sts2_core::view::TextVar)> {
        let finished = inst.map_or(0, |r| r.state[COMBATS_FINISHED]);
        vec![("RemainingCombats", sts2_core::view::TextVar::Int((COMBATS_TO_ACTIVATE - finished).max(0)))]
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        g.relic(me).unwrap().state[GAVE_RELIC] != 0
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        let n = COMBATS_TO_ACTIVATE - g.relic(me).unwrap().state[COMBATS_FINISHED];
        if n > 0 { Some(n) } else { None }
    }
}
