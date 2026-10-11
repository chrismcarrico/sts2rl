// PORT-STATUS: stub
//! `FishingRod` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FishingRod.cs`
//
// Hooks overridden in C#: AfterCombatEnd
// Other overrides: Rarity, DisplayAmount, ShowCounter
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FishingRod : RelicModel
// {
//     private const string _combatsKey = "Combats";
//     private int _combatsSeen;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override int DisplayAmount => CombatsSeen % DynamicVars["Combats"].IntValue;
//     public override bool ShowCounter => true;
//     [SavedProperty]
//     public int CombatsSeen
//     {
//         get
//         {
//             return _combatsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsSeen = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Combats", 3m));
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         if (room.Encounter.RoomType != RoomType.Monster)
//         {
//             return Task.CompletedTask;
//         }
//         CombatsSeen++;
//         if (CombatsSeen % DynamicVars["Combats"].IntValue == 0)
//         {
//             Flash();
//             IEnumerable<CardModel> items = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable);
//             CardModel cardModel = Owner.RunState.Rng.Niche.NextItem(items);
//             if (cardModel != null)
//             {
//                 CardCmd.Upgrade(cardModel);
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FishingRod;

impl Hooks<RelicRef> for FishingRod {}

impl RelicBehavior for FishingRod {
    fn ported(&self) -> bool {
        false
    }
}
