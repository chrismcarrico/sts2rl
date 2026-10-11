// PORT-STATUS: done
//! `OldCoin` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/OldCoin.cs`
//
// Other overrides: Rarity, IsAllowedInShops, HasUponPickupEffect, IsAllowed, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class OldCoin : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsAllowedInShops => false;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new GoldVar(300));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterObtained()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_run as helpers;

pub struct OldCoin;

impl Hooks<RelicRef> for OldCoin {}

impl RelicBehavior for OldCoin {
    fn is_allowed(&self, g: &Game) -> bool {
        helpers::is_before_act3_treasure_chest(g)
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let gold = cx.relic_var(RelicId::OldCoin, Var::Gold);
        PlayerCmd::gain_gold(cx, gold)
    }
}
