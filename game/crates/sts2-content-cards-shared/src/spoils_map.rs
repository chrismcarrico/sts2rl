// PORT-STATUS: stub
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

impl Hooks<CardUid> for SpoilsMap {}

impl CardBehavior for SpoilsMap {
    fn ported(&self) -> bool {
        false
    }
}
