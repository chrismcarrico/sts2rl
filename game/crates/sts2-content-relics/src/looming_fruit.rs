// PORT-STATUS: done
//! `LoomingFruit` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LoomingFruit.cs`
//
// Other overrides: Rarity, IconBaseName, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LoomingFruit : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override string IconBaseName
//     {
//         get
//         {
//             if (!HasCornucopia())
//             {
//                 return base.IconBaseName + "_2";
//             }
//             return base.IconBaseName;
//         }
//     }
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(31m));
//     private static bool HasCornucopia()
//     {
//         string uniqueId = SaveManager.Instance.Progress.UniqueId;
//         if (string.IsNullOrEmpty(uniqueId))
//         {
//             return false;
//         }
//         return uniqueId[uniqueId.Length - 1] % 2 == 0;
//     }
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LoomingFruit;

// DROPPED: IconBaseName / HasCornucopia: icon choice only.

impl Hooks<RelicRef> for LoomingFruit {}

impl RelicBehavior for LoomingFruit {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let max_hp = cx.relic_var(RelicId::LoomingFruit, Var::MaxHp);
        CreatureCmd::gain_max_hp(cx, cx.owner_creature(_me), max_hp)
    }
}
