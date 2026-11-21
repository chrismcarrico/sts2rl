// PORT-STATUS: done
//! `BowlerHat` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BowlerHat.cs`
//
// Hooks overridden in C#: ModifyGoldGained, AfterModifyingGoldGained
// Other overrides: Rarity, IsAllowedInShops, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BowlerHat : RelicModel
// {
//     private const string _goldIncreaseKey = "GoldIncrease";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool IsAllowedInShops => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("GoldIncrease", 1.25m));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override decimal ModifyGoldGained(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount * DynamicVars["GoldIncrease"].BaseValue;
//     }
//     public override Task AfterModifyingGoldGained(Player player, decimal amount)
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct BowlerHat;

hooks! { impl Hooks<RelicRef> for BowlerHat {
    fn modify_gold_gained(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return ...;`
        if player != g.owner(me) {
            return amount;
        }
        amount * g.relic_var(RelicId::BowlerHat, Var::GoldIncrease)
    }
    // DROPPED(AfterModifyingGoldGained): Flash only.
}}

impl RelicBehavior for BowlerHat {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
}
