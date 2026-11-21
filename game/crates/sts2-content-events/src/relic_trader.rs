// PORT-STATUS: done
//! `RelicTrader` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/RelicTrader.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class RelicTrader : EventModel
// {
//     private const string _topRelicOwnedKey = "TopRelicOwned";
//     private const string _topRelicNewKey = "TopRelicNew";
//     private const string _middleRelicOwnedKey = "MiddleRelicOwned";
//     private const string _middleRelicNewKey = "MiddleRelicNew";
//     private const string _bottomRelicOwnedKey = "BottomRelicOwned";
//     private const string _bottomRelicNewKey = "BottomRelicNew";
//     private IReadOnlyList<RelicModel>? _ownedRelics;
//     private IReadOnlyList<RelicModel>? _newRelics;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[6]
//     {
//         new StringVar("TopRelicOwned"),
//         new StringVar("TopRelicNew"),
//         new StringVar("MiddleRelicOwned"),
//         new StringVar("MiddleRelicNew"),
//         new StringVar("BottomRelicOwned"),
//         new StringVar("BottomRelicNew")
//     });
//     private IReadOnlyList<RelicModel> OwnedRelics
//     {
//         get
//         {
//             AssertMutable();
//             if (_ownedRelics == null)
//             {
//                 _ownedRelics = GetValidRelics(Owner).ToList().StableShuffle(Rng).Take(3)
//                     .ToList();
//             }
//             return _ownedRelics;
//         }
//     }
//     private IReadOnlyList<RelicModel> NewRelics
//     {
//         get
//         {
//             AssertMutable();
//             if (_newRelics == null)
//             {
//                 RelicModel[] array = new RelicModel[3];
//                 for (int i = 0; i < array.Length; i++)
//                 {
//                     array[i] = RelicFactory.PullNextRelicFromFront(Owner);
//                 }
//                 _newRelics = array;
//             }
//             return _newRelics;
//         }
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         List<EventOption> list = new List<EventOption>();
//         if (OwnedRelics.Count >= 1)
//         {
//             list.Add(new EventOption(this, Top, "RELIC_TRADER.pages.INITIAL.options.TOP", GetRelicHoverTips(0)));
//         }
//         if (OwnedRelics.Count >= 2)
//         {
//             list.Add(new EventOption(this, Middle, "RELIC_TRADER.pages.INITIAL.options.MIDDLE", GetRelicHoverTips(1)));
//         }
//         if (OwnedRelics.Count >= 3)
//         {
//             list.Add(new EventOption(this, Bottom, "RELIC_TRADER.pages.INITIAL.options.BOTTOM", GetRelicHoverTips(2)));
//         }
//         if (list.Count == 0)
//         {
//             list.Add(new EventOption(this, Done, "PROCEED"));
//         }
//         return list;
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.CurrentActIndex == 0)
//         {
//             return false;
//         }
//         return runState.Players.All((Player p) => GetValidRelics(p).Count() >= 5);
//     }
//     private IEnumerable<RelicModel> GetValidRelics(Player player)
//     {
//         return player.Relics.Where((RelicModel r) => r.IsTradable);
//     }
//     public override void CalculateVars()
//     {
//         if (OwnedRelics.Count > 0 && NewRelics.Count > 0)
//         {
//             ((StringVar)DynamicVars["TopRelicOwned"]).StringValue = OwnedRelics[0].Title.GetFormattedText();
//             ((StringVar)DynamicVars["TopRelicNew"]).StringValue = NewRelics[0].Title.GetFormattedText();
//         }
//         if (OwnedRelics.Count > 1 && NewRelics.Count > 1)
//         {
//             ((StringVar)DynamicVars["MiddleRelicOwned"]).StringValue = OwnedRelics[1].Title.GetFormattedText();
//             ((StringVar)DynamicVars["MiddleRelicNew"]).StringValue = NewRelics[1].Title.GetFormattedText();
//         }
//         if (OwnedRelics.Count > 2 && NewRelics.Count > 2)
//         {
//             ((StringVar)DynamicVars["BottomRelicOwned"]).StringValue = OwnedRelics[2].Title.GetFormattedText();
//             ((StringVar)DynamicVars["BottomRelicNew"]).StringValue = NewRelics[2].Title.GetFormattedText();
//         }
//     }
//     private async Task Top()
//     {
//         await Trade(0);
//     }
//     private async Task Middle()
//     {
//         await Trade(1);
//     }
//     private async Task Bottom()
//     {
//         await Trade(2);
//     }
//     private async Task Trade(int index)
//     {
//         await RelicCmd.Remove(OwnedRelics[index]);
//         await RelicCmd.Obtain(NewRelics[index].ToMutable(), Owner);
//         await Done();
//     }
//     private Task Done()
//     {
//         SetEventFinished(L10NLookup("RELIC_TRADER.pages.DONE.description"));
//         return Task.CompletedTask;
//     }
//     private IEnumerable<IHoverTip> GetRelicHoverTips(int index)
//     {
//         if (OwnedRelics.Count <= index || NewRelics.Count <= index)
//         {
//             return Array.Empty<IHoverTip>();
//         }
//         List<IHoverTip> list = new List<IHoverTip>();
//         list.AddRange(OwnedRelics.ElementAt(index).HoverTips);
//         list.AddRange(NewRelics.ElementAt(index).HoverTips);
//         return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::valid_relics;

pub struct RelicTrader;

/// `_ownedRelics.Count`
const OWNED_COUNT: usize = 0;
/// `_ownedRelics[i]` as `RelicRef.0` (slots 1..=3)
const OWNED: usize = 1;
/// `_newRelics[i]` as the `RelicId` index (slots 4..=6)
const NEW: usize = 4;
/// Whether `_newRelics` has been generated.
const NEW_GENERATED: usize = 7;

/// `OwnedRelics`: `GetValidRelics(Owner).ToList().StableShuffle(Rng).Take(3).ToList()`.
/// `StableShuffle` is `List.Sort()` by `AbstractModel.CompareTo` (model id), then `UnstableShuffle`.
fn owned_relics(cx: &mut Cx) -> Vec<RelicRef> {
    let mut list = valid_relics(cx.g, event::owner(cx.g));
    sts2_core::dotnet::introsort::sort_by(&mut list, |a, b| if a.0 == b.0 { std::cmp::Ordering::Equal } else { a.1.sort_rank().cmp(&b.1.sort_rank()) });
    event::with_rng(cx, |r| r.shuffle(&mut list));
    list.truncate(3);
    list.into_iter().map(|(r, _)| r).collect()
}

/// `NewRelics` (lazy): three `RelicFactory.PullNextRelicFromFront(Owner)`.
fn ensure_new_relics(cx: &mut Cx) {
    let me = event::owner(cx.g);
    if event::state(cx.g).state[NEW_GENERATED] != 0 {
        return;
    }
    for i in 0..3 {
        let relic = relic_bag::pull_next_relic_from_front(cx.g, me);
        event::state_mut(cx.g).state[NEW + i] = relic as i32;
    }
    event::state_mut(cx.g).state[NEW_GENERATED] = 1;
}

impl EventBehavior for RelicTrader {
    fn is_allowed(&self, g: &Game) -> bool {
        if g.act_index == 0 {
            return false;
        }
        // MP: `runState.Players.All(p => GetValidRelics(p).Count() >= 5)`
        g.player_ids().all(|p| valid_relics(g, p).len() >= 5)
    }

    fn calculate_vars(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // CalculateVars: the first access of `OwnedRelics`, and of `NewRelics` if anything is owned
        // (`OwnedRelics.Count > 0 && NewRelics.Count > 0`).
        let owned = owned_relics(cx);
        let s = event::state_mut(cx.g);
        s.state[OWNED_COUNT] = owned.len() as i32;
        for (i, r) in owned.iter().enumerate() {
            s.state[OWNED + i] = r.0 as i32;
        }
        if !owned.is_empty() {
            ensure_new_relics(cx);
        }
        // `<Top|Middle|Bottom>Relic<Owned|New>`: the relics' titles (display only). `NewRelics` always
        // holds three once generated, so slot `i` is set whenever `OwnedRelics.Count > i`.
        for (i, slot) in ["Top", "Middle", "Bottom"].into_iter().enumerate().take(owned.len()) {
            let owned_title = cx.player(me).relics.iter().find(|r| r.uid == owned[i]).map(|r| r.id.title());
            if let Some(title) = owned_title {
                event::set_str_var(cx.g, &format!("{slot}RelicOwned"), title);
            }
            let new = RelicId::from_idx(event::state(cx.g).state[NEW + i] as usize);
            event::set_str_var(cx.g, &format!("{slot}RelicNew"), new.title());
        }
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        // GenerateInitialOptions
        let owned_count = event::state(cx.g).state[OWNED_COUNT];
        let mut list = Vec::new();
        if owned_count >= 1 {
            list.push(EventOption::new("RELIC_TRADER.pages.INITIAL.options.TOP"));
        }
        if owned_count >= 2 {
            list.push(EventOption::new("RELIC_TRADER.pages.INITIAL.options.MIDDLE"));
        }
        if owned_count >= 3 {
            list.push(EventOption::new("RELIC_TRADER.pages.INITIAL.options.BOTTOM"));
        }
        if list.is_empty() {
            list.push(EventOption::new("PROCEED"));
        }
        let index = event::choose_option(cx, me, "RELIC_TRADER.pages.INITIAL.description", &list)?;
        if owned_count > 0 {
            // Trade(index)
            let owned = RelicRef(event::state(cx.g).state[OWNED + index] as _);
            RelicCmd::remove(cx, owned)?;
            ensure_new_relics(cx);
            let new = RelicId::from_idx(event::state(cx.g).state[NEW + index] as usize);
            RelicCmd::obtain(cx, me, new)?;
        }
        // Done
        event::finish(cx, "RELIC_TRADER.pages.DONE.description")
    }
}
