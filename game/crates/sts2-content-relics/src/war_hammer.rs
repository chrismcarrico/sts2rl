// PORT-STATUS: stub
//! `WarHammer` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/WarHammer.cs`
//
// Hooks overridden in C#: AfterCombatVictory
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class WarHammer : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(4));
//     public override Task AfterCombatVictory(CombatRoom room)
//     {
//         if (room.RoomType != RoomType.Elite)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         IEnumerable<CardModel> enumerable = PileType.Deck.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable).ToList().StableShuffle(Owner.RunState.Rng.Niche)
//             .Take(DynamicVars.Cards.IntValue);
//         foreach (CardModel item in enumerable)
//         {
//             CardCmd.Upgrade(item);
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WarHammer;

impl Hooks<RelicRef> for WarHammer {}

impl RelicBehavior for WarHammer {
    fn ported(&self) -> bool {
        false
    }
}
