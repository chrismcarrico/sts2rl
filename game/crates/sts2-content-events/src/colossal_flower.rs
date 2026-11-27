// PORT-STATUS: done
//! `ColossalFlower` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/ColossalFlower.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class ColossalFlower : EventModel
// {
//     private static readonly string[] _prizeKeys = new string[3] { "Prize1", "Prize2", "Prize3" };
//     private static readonly int[] _prizeCosts = new int[3] { 35, 75, 135 };
//     private static readonly int[] _prizeDamage = new int[3] { 5, 6, 7 };
//     private int _numberOfDigs;
//     private int NumberOfDigs
//     {
//         get
//         {
//             return _numberOfDigs;
//         }
//         set
//         {
//             AssertMutable();
//             _numberOfDigs = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new GoldVar(_prizeKeys[0], _prizeCosts[0]),
//         new GoldVar(_prizeKeys[1], _prizeCosts[1]),
//         new GoldVar(_prizeKeys[2], _prizeCosts[2])
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.All((Player p) => p.Creature.CurrentHp >= 19);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, ExtractCurrentPrize, $"COLOSSAL_FLOWER.pages.INITIAL.options.EXTRACT_CURRENT_PRIZE_{NumberOfDigs + 1}"),
//             new EventOption(this, ReachDeeper, $"COLOSSAL_FLOWER.pages.INITIAL.options.REACH_DEEPER_{NumberOfDigs + 1}").ThatDoesDamage(_prizeDamage[NumberOfDigs])
//         });
//     }
//     private async Task ReachDeeper()
//     {
//         await DealReachDeeperDamage();
//         NumberOfDigs++;
//         if (NumberOfDigs < 2)
//         {
//             SetEventState(L10NLookup($"COLOSSAL_FLOWER.pages.REACH_DEEPER_{NumberOfDigs}.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//             {
//                 new EventOption(this, ExtractCurrentPrize, $"COLOSSAL_FLOWER.pages.REACH_DEEPER_{NumberOfDigs}.options.EXTRACT_CURRENT_PRIZE_{NumberOfDigs + 1}"),
//                 new EventOption(this, ReachDeeper, $"COLOSSAL_FLOWER.pages.REACH_DEEPER_{NumberOfDigs}.options.REACH_DEEPER_{NumberOfDigs + 1}").ThatDoesDamage(_prizeDamage[NumberOfDigs])
//             }));
//         }
//         else
//         {
//             SetEventState(L10NLookup("COLOSSAL_FLOWER.pages.REACH_DEEPER_2.description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//             {
//                 new EventOption(this, ExtractInstead, "COLOSSAL_FLOWER.pages.REACH_DEEPER_2.options.EXTRACT_INSTEAD"),
//                 new EventOption(this, ObtainPollinousCore, "COLOSSAL_FLOWER.pages.REACH_DEEPER_2.options.POLLINOUS_CORE", HoverTipFactory.FromRelic<PollinousCore>()).ThatDoesDamage(_prizeDamage[NumberOfDigs])
//             }));
//         }
//     }
//     private async Task ExtractCurrentPrize()
//     {
//         await PlayerCmd.GainGold(_prizeCosts[NumberOfDigs], Owner);
//         SetEventFinished(L10NLookup("COLOSSAL_FLOWER.pages.EXTRACT_CURRENT_PRIZE.description"));
//     }
//     private async Task ExtractInstead()
//     {
//         await PlayerCmd.GainGold(_prizeCosts[NumberOfDigs], Owner);
//         SetEventFinished(L10NLookup("COLOSSAL_FLOWER.pages.EXTRACT_INSTEAD.description"));
//     }
//     private async Task ObtainPollinousCore()
//     {
//         await DealReachDeeperDamage();
//         await RelicCmd.Obtain<PollinousCore>(Owner);
//         SetEventFinished(L10NLookup("COLOSSAL_FLOWER.pages.POLLINOUS_CORE.description"));
//     }
//     private async Task DealReachDeeperDamage()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, _prizeDamage[NumberOfDigs], ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct ColossalFlower;

/// `_prizeKeys`
const PRIZE_KEYS: [&str; 3] = ["Prize1", "Prize2", "Prize3"];
/// `_prizeCosts`
const PRIZE_COSTS: [i32; 3] = [35, 75, 135];
/// `_prizeDamage`
const PRIZE_DAMAGE: [i32; 3] = [5, 6, 7];

/// `_numberOfDigs`
const NUMBER_OF_DIGS: usize = 0;

fn digs(cx: &Cx) -> usize {
    event::state(cx.g).state[NUMBER_OF_DIGS] as usize
}

/// `DealReachDeeperDamage()`
fn deal_reach_deeper_damage(cx: &mut Cx) -> R {
    let me = event::owner(cx.g);
    let damage = Dec::from_i32(PRIZE_DAMAGE[digs(cx)]);
    CreatureCmd::damage_one(cx, me.creature(), damage, ValueProp::UNBLOCKABLE | ValueProp::UNPOWERED, None, None)?;
    Ok(())
}

impl EventBehavior for ColossalFlower {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        for i in 0..3 {
            event::set_var(cx.g, PRIZE_KEYS[i], Dec::from_i32(PRIZE_COSTS[i]));
        }
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `runState.Players.All(p => p.Creature.CurrentHp >= 19)`
        g.player_ids().all(|p| g.creature(p.creature()).hp >= 19)
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let mut page = "COLOSSAL_FLOWER.pages.INITIAL.description".to_string();
        let mut prefix = "COLOSSAL_FLOWER.pages.INITIAL.options".to_string();
        loop {
            let n = digs(cx);
            if n >= 2 {
                break;
            }
            let options = [
                EventOption::new(format!("{prefix}.EXTRACT_CURRENT_PRIZE_{}", n + 1)),
                EventOption::new(format!("{prefix}.REACH_DEEPER_{}", n + 1)),
            ];
            if event::choose_option(cx, me, &page, &options)? == 0 {
                // ExtractCurrentPrize
                PlayerCmd::gain_gold(cx, me, Dec::from_i32(PRIZE_COSTS[n]))?;
                return event::finish(cx, "COLOSSAL_FLOWER.pages.EXTRACT_CURRENT_PRIZE.description");
            }
            // ReachDeeper
            deal_reach_deeper_damage(cx)?;
            event::state_mut(cx.g).state[NUMBER_OF_DIGS] += 1;
            // The run is over once the flower has killed the player: no further page is shown.
            if cx.is_dead(me.creature()) {
                return Ok(());
            }
            let n = digs(cx);
            page = format!("COLOSSAL_FLOWER.pages.REACH_DEEPER_{n}.description");
            prefix = format!("COLOSSAL_FLOWER.pages.REACH_DEEPER_{n}.options");
        }
        let options = [
            EventOption::new("COLOSSAL_FLOWER.pages.REACH_DEEPER_2.options.EXTRACT_INSTEAD"),
            EventOption::new("COLOSSAL_FLOWER.pages.REACH_DEEPER_2.options.POLLINOUS_CORE"),
        ];
        match event::choose_option(cx, me, "COLOSSAL_FLOWER.pages.REACH_DEEPER_2.description", &options)? {
            0 => {
                // ExtractInstead
                PlayerCmd::gain_gold(cx, me, Dec::from_i32(PRIZE_COSTS[digs(cx)]))?;
                event::finish(cx, "COLOSSAL_FLOWER.pages.EXTRACT_INSTEAD.description")
            }
            _ => {
                // ObtainPollinousCore
                deal_reach_deeper_damage(cx)?;
                RelicCmd::obtain(cx, me, RelicId::PollinousCore)?;
                event::finish(cx, "COLOSSAL_FLOWER.pages.POLLINOUS_CORE.description")
            }
        }
    }
}
