// PORT-STATUS: blocked
//! `SpoilsMap` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/SpoilsMap.cs`
//
// Hooks overridden in C#: ModifyGeneratedMap, ModifyGeneratedMapLate, AfterMapGenerated, BeforeCardRemoved
// Other overrides: MaxUpgradeLevel, CanonicalKeywords, AfterCreated
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class SpoilsMap : CardModel
// {
//     private int _spoilsActIndex = -1;
//     public override int MaxUpgradeLevel => 0;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(600));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Unplayable);
//     [SavedProperty]
//     public int SpoilsActIndex
//     {
//         get
//         {
//             return _spoilsActIndex;
//         }
//         set
//         {
//             AssertMutable();
//             _spoilsActIndex = value;
//         }
//     }
//     public MapCoord? SpoilsCoord { get; private set; }
//     public SpoilsMap()
//         : base(-1, CardType.Quest, CardRarity.Quest, TargetType.Self)
//     {
//     }
//     public override void AfterCreated()
//     {
//         SpoilsActIndex = 1;
//     }
//     public override ActMap ModifyGeneratedMap(IRunState runState, ActMap map, int actIndex)
//     {
//         if (actIndex != SpoilsActIndex)
//         {
//             return map;
//         }
//         CardPile? pile = Pile;
//         if (pile == null || pile.Type != PileType.Deck)
//         {
//             return map;
//         }
//         return new SpoilsActMap(runState);
//     }
//     public override ActMap ModifyGeneratedMapLate(IRunState runState, ActMap map, int actIndex)
//     {
//         if (actIndex != SpoilsActIndex)
//         {
//             return map;
//         }
//         CardPile? pile = Pile;
//         if (pile == null || pile.Type != PileType.Deck)
//         {
//             return map;
//         }
//         MapPoint mapPoint = map.GetAllMapPoints().FirstOrDefault((MapPoint p) => p.PointType == MapPointType.Treasure);
//         if (mapPoint != null)
//         {
//             SpoilsCoord = mapPoint.coord;
//         }
//         return map;
//     }
//     public override Task AfterMapGenerated(ActMap map, int actIndex)
//     {
//         CardPile? pile = Pile;
//         if (pile == null || pile.Type != PileType.Deck)
//         {
//             return Task.CompletedTask;
//         }
//         if (actIndex != SpoilsActIndex)
//         {
//             return Task.CompletedTask;
//         }
//         if (SpoilsCoord.HasValue && map.HasPoint(SpoilsCoord.Value))
//         {
//             map.GetPoint(SpoilsCoord.Value)?.AddQuest(this);
//         }
//         return Task.CompletedTask;
//     }
//     public override Task BeforeCardRemoved(CardModel card)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         if (SpoilsActIndex != Owner.RunState.CurrentActIndex)
//         {
//             return Task.CompletedTask;
//         }
//         if (!SpoilsCoord.HasValue)
//         {
//             return Task.CompletedTask;
//         }
//         Owner.RunState.Map.GetPoint(SpoilsCoord.Value)?.RemoveQuest(this);
//         return Task.CompletedTask;
//     }
//     public async Task<int> OnQuestComplete()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         PlayerCmd.CompleteQuest(this);
//         await CardPileCmd.RemoveFromDeck(this);
//         return DynamicVars.Gold.IntValue;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SpoilsMap;

/// `_spoilsActIndex` (`[SavedProperty] SpoilsActIndex`)
pub const SPOILS_ACT_INDEX: usize = 0;
/// `SpoilsCoord.HasValue`
pub const HAS_SPOILS_COORD: usize = 1;
/// `SpoilsCoord.Value.col`
pub const SPOILS_COORD_COL: usize = 2;
/// `SpoilsCoord.Value.row`
pub const SPOILS_COORD_ROW: usize = 3;

/// `SpoilsCoord`
fn spoils_coord(g: &Game, me: CardUid) -> Option<(i32, i32)> {
    let c = g.card(me);
    (c.state[HAS_SPOILS_COORD] != 0).then(|| (c.state[SPOILS_COORD_COL], c.state[SPOILS_COORD_ROW]))
}

hooks! { impl Hooks<CardUid> for SpoilsMap {
    fn modify_generated_map(&self, cx: &mut Cx, me: CardUid, act_index: i32) -> R {
        if act_index != cx.card(me).state[SPOILS_ACT_INDEX] {
            return Ok(());
        }
        if cx.card(me).pile != PileType::Deck {
            return Ok(());
        }
        // BLOCKED(core): spoils-act-map. `return new SpoilsActMap(runState);` — the hourglass map
        // generator is not in the engine, so the standard map is kept.
        Ok(())
    }
    fn modify_generated_map_late(&self, cx: &mut Cx, me: CardUid, act_index: i32) -> R {
        if act_index != cx.card(me).state[SPOILS_ACT_INDEX] {
            return Ok(());
        }
        if cx.card(me).pile != PileType::Deck {
            return Ok(());
        }
        let coord = {
            let Some(map) = cx.run().map.as_ref() else { return Ok(()) };
            map.all_map_points().into_iter().find(|&p| map.p(p).ty == sts2_core::map::MapPointType::Treasure).map(|p| map.p(p).coord)
        };
        if let Some(coord) = coord {
            let c = cx.card_mut(me);
            c.state[HAS_SPOILS_COORD] = 1;
            c.state[SPOILS_COORD_COL] = coord.col;
            c.state[SPOILS_COORD_ROW] = coord.row;
        }
        Ok(())
    }
    fn after_map_generated(&self, cx: &mut Cx, me: CardUid, act_index: i32) -> R {
        if cx.card(me).pile != PileType::Deck {
            return Ok(());
        }
        if act_index != cx.card(me).state[SPOILS_ACT_INDEX] {
            return Ok(());
        }
        if let Some((col, row)) = spoils_coord(cx.g, me) {
            if let Some(map) = cx.run_mut().map.as_mut() {
                // `map.HasPoint(coord)` + `map.GetPoint(coord)?.AddQuest(this)`
                if let Some(p) = map.get_point(col, row) {
                    map.points[p as usize].quests.push(CardId::SpoilsMap);
                }
            }
        }
        Ok(())
    }
    fn before_card_removed(&self, cx: &mut Cx, me: CardUid, card: CardUid) -> R {
        if card != me {
            return Ok(());
        }
        if cx.card(me).state[SPOILS_ACT_INDEX] != cx.act_index {
            return Ok(());
        }
        let Some((col, row)) = spoils_coord(cx.g, me) else { return Ok(()) };
        if !cx.in_run() {
            return Ok(());
        }
        if let Some(map) = cx.run_mut().map.as_mut() {
            // `Map.GetPoint(coord)?.RemoveQuest(this)`
            if let Some(p) = map.get_point(col, row) {
                let quests = &mut map.points[p as usize].quests;
                if let Some(i) = quests.iter().position(|q| *q == CardId::SpoilsMap) {
                    quests.remove(i);
                }
            }
        }
        Ok(())
    }
}}

impl CardBehavior for SpoilsMap {
    fn ported(&self) -> bool {
        false
    }
    fn after_created(&self, g: &mut Game, me: CardUid) {
        g.card_mut(me).state[SPOILS_ACT_INDEX] = 1;
    }
}

/// `OnQuestComplete()`: called by `OneOffSynchronizer.TryHandleSpoilsMap` when the marked treasure
/// room's chest is opened; returns the gold given.
// BLOCKED(core): spoils-quest-complete. The engine's `run::treasure_extra_gold` is an empty stub
// and cannot reach this function.
pub fn on_quest_complete(cx: &mut Cx, me: CardUid) -> R<i32> {
    let (gold, gold_int) = (cx.card(me).var(Var::Gold), cx.card(me).var_int(Var::Gold));
    PlayerCmd::gain_gold(cx, gold)?;
    // DROPPED: `PlayerCmd.CompleteQuest(this)` (run-history bookkeeping only).
    CardPileCmd::remove_from_deck(cx, &[me])?;
    Ok(gold_int)
}
