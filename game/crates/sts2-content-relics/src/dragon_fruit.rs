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


pub struct DragonFruit;

hooks! { impl Hooks<RelicRef> for DragonFruit {
    fn after_gold_gained(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId) -> R {
        // MP: `if (player == Owner) { ... }`
        if player != cx.owner(_me) {
            return Ok(());
        }
        let amount = cx.relic_var(RelicId::DragonFruit, Var::MaxHp);
        CreatureCmd::gain_max_hp(cx, cx.owner_creature(_me), amount)
    }
}}

impl RelicBehavior for DragonFruit {
    fn is_allowed(&self, g: &Game) -> bool {
        run::is_before_act3_treasure_chest(g)
    }
}
