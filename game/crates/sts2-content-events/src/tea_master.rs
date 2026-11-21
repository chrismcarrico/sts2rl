// PORT-STATUS: done
//! `TeaMaster` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/TeaMaster.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class TeaMaster : EventModel
// {
//     private const string _boneTeaCostKey = "BoneTeaCost";
//     private const string _emberTeaCostKey = "EmberTeaCost";
//     private const int _boneTeaCost = 50;
//     private const int _emberTeaCost = 150;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[5]
//     {
//         new DynamicVar("BoneTeaCost", 50m),
//         new DynamicVar("EmberTeaCost", 150m),
//         new StringVar("BoneTeaDescription", ModelDb.Relic<BoneTea>().DynamicDescription.GetFormattedText()),
//         new StringVar("EmberTeaDescription", ModelDb.Relic<EmberTea>().DynamicDescription.GetFormattedText()),
//         new StringVar("TeaOfDiscourtesyDescription", ModelDb.Relic<TeaOfDiscourtesy>().DynamicDescription.GetFormattedText())
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex < 2)
//         {
//             return runState.Players.All((Player p) => p.Gold >= 150);
//         }
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = new List<EventOption>();
//         if ((decimal)Owner.Gold >= DynamicVars["BoneTeaCost"].BaseValue)
//         {
//             list.Add(new EventOption(this, BoneTea, "TEA_MASTER.pages.INITIAL.options.BONE_TEA", HoverTipFactory.FromRelicExcludingItself<BoneTea>()));
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "TEA_MASTER.pages.INITIAL.options.BONE_TEA_LOCKED"));
//         }
//         if ((decimal)Owner.Gold >= DynamicVars["EmberTeaCost"].BaseValue)
//         {
//             list.Add(new EventOption(this, EmberTea, "TEA_MASTER.pages.INITIAL.options.EMBER_TEA", HoverTipFactory.FromRelicExcludingItself<EmberTea>()));
//         }
//         else
//         {
//             list.Add(new EventOption(this, null, "TEA_MASTER.pages.INITIAL.options.EMBER_TEA_LOCKED"));
//         }
//         list.Add(new EventOption(this, TeaOfDiscourtesy, "TEA_MASTER.pages.INITIAL.options.TEA_OF_DISCOURTESY", HoverTipFactory.FromRelicExcludingItself<TeaOfDiscourtesy>()));
//         return list;
//     }
//     private async Task BoneTea()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["BoneTeaCost"].BaseValue, Owner, GoldLossType.Spent);
//         await RelicCmd.Obtain<BoneTea>(Owner);
//         SetEventFinished(L10NLookup("TEA_MASTER.pages.DONE.description"));
//     }
//     private async Task EmberTea()
//     {
//         await PlayerCmd.LoseGold(DynamicVars["EmberTeaCost"].BaseValue, Owner, GoldLossType.Spent);
//         await RelicCmd.Obtain<EmberTea>(Owner);
//         SetEventFinished(L10NLookup("TEA_MASTER.pages.DONE.description"));
//     }
//     private async Task TeaOfDiscourtesy()
//     {
//         await RelicCmd.Obtain<TeaOfDiscourtesy>(Owner);
//         SetEventFinished(L10NLookup("TEA_MASTER.pages.TEA_OF_DISCOURTESY.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TeaMaster;

/// `_boneTeaCost`
const BONE_TEA_COST: i32 = 50;
/// `_emberTeaCost`
const EMBER_TEA_COST: i32 = 150;

impl EventBehavior for TeaMaster {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "BoneTeaCost", Dec::from_i32(BONE_TEA_COST));
        event::set_var(cx.g, "EmberTeaCost", Dec::from_i32(EMBER_TEA_COST));
        // `ModelDb.Relic<T>().DynamicDescription`: the relics' own descriptions.
        event::set_str_var(cx.g, "BoneTeaDescription", "@relics:BONE_TEA.description");
        event::set_str_var(cx.g, "EmberTeaDescription", "@relics:EMBER_TEA.description");
        event::set_str_var(cx.g, "TeaOfDiscourtesyDescription", "@relics:TEA_OF_DISCOURTESY.description");
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        if g.act_index < 2 {
            // MP: `runState.Players.All(p => p.Gold >= 150)`
            return g.player_ids().all(|p| g.player(p).gold >= 150);
        }
        false
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let mut list = Vec::new();
        if Dec::from_i32(cx.player(me).gold) >= event::var(cx.g, "BoneTeaCost") {
            list.push(EventOption::new("TEA_MASTER.pages.INITIAL.options.BONE_TEA"));
        } else {
            list.push(EventOption::locked("TEA_MASTER.pages.INITIAL.options.BONE_TEA_LOCKED"));
        }
        if Dec::from_i32(cx.player(me).gold) >= event::var(cx.g, "EmberTeaCost") {
            list.push(EventOption::new("TEA_MASTER.pages.INITIAL.options.EMBER_TEA"));
        } else {
            list.push(EventOption::locked("TEA_MASTER.pages.INITIAL.options.EMBER_TEA_LOCKED"));
        }
        list.push(EventOption::new("TEA_MASTER.pages.INITIAL.options.TEA_OF_DISCOURTESY"));
        match event::choose_option(cx, me, "TEA_MASTER.pages.INITIAL.description", &list)? {
            0 => {
                // BoneTea
                let cost = event::var(cx.g, "BoneTeaCost");
                PlayerCmd::lose_gold(cx, me, cost)?;
                RelicCmd::obtain(cx, me, RelicId::BoneTea)?;
                event::finish(cx, "TEA_MASTER.pages.DONE.description")
            }
            1 => {
                // EmberTea
                let cost = event::var(cx.g, "EmberTeaCost");
                PlayerCmd::lose_gold(cx, me, cost)?;
                RelicCmd::obtain(cx, me, RelicId::EmberTea)?;
                event::finish(cx, "TEA_MASTER.pages.DONE.description")
            }
            _ => {
                // TeaOfDiscourtesy
                RelicCmd::obtain(cx, me, RelicId::TeaOfDiscourtesy)?;
                event::finish(cx, "TEA_MASTER.pages.TEA_OF_DISCOURTESY.description")
            }
        }
    }
}
