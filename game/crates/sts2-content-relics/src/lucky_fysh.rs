// PORT-STATUS: stub
//! `LuckyFysh` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LuckyFysh.cs`
//
// Hooks overridden in C#: AfterCardChangedPiles
// Other overrides: Rarity, IsAllowedInShops, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LuckyFysh : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool IsAllowedInShops => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(15));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterCardChangedPiles(CardModel card, PileType oldPileType, AbstractModel? clonedBy)
//     {
//         CardPile? pile = card.Pile;
//         if (pile != null && pile.Type == PileType.Deck && card.Owner == Owner)
//         {
//             Flash();
//             await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LuckyFysh;

impl Hooks<RelicRef> for LuckyFysh {}

impl RelicBehavior for LuckyFysh {
    fn ported(&self) -> bool {
        false
    }
}
