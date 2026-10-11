// PORT-STATUS: done
//! `DragonFruit` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DragonFruit.cs`
//
// Hooks overridden in C#: AfterGoldGained
// Other overrides: Rarity, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DragonFruit : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(1m));
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterGoldGained(Player player)
//     {
//         if (player == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_run as helpers;

pub struct DragonFruit;

hooks! { impl Hooks<RelicRef> for DragonFruit {
    fn after_gold_gained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let amount = cx.relic_var(RelicId::DragonFruit, Var::MaxHp);
        CreatureCmd::gain_max_hp(cx, cx.player_creature(), amount)
    }
}}

impl RelicBehavior for DragonFruit {
    fn is_allowed(&self, g: &Game) -> bool {
        helpers::is_before_act3_treasure_chest(g)
    }
}
