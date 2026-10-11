// PORT-STATUS: stub
//! `StoneHumidifier` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/StoneHumidifier.cs`
//
// Hooks overridden in C#: AfterRestSiteHeal, ModifyExtraRestSiteHealText
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class StoneHumidifier : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new MaxHpVar(5m));
//     public override async Task AfterRestSiteHeal(Player player, bool isMimicked)
//     {
//         if (player == Owner)
//         {
//             Flash();
//             await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         }
//     }
//     public override IReadOnlyList<LocString> ModifyExtraRestSiteHealText(Player player, IReadOnlyList<LocString> currentExtraText)
//     {
//         if (!LocalContext.IsMe(Owner))
//         {
//             return currentExtraText;
//         }
//         int num = 0;
//         LocString[] array = new LocString[1 + currentExtraText.Count];
//         foreach (LocString item in currentExtraText)
//         {
//             array[num] = item;
//             num++;
//         }
//         array[num] = AdditionalRestSiteHealText;
//         return new _003C_003Ez__ReadOnlyArray<LocString>(array);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StoneHumidifier;

impl Hooks<RelicRef> for StoneHumidifier {}

impl RelicBehavior for StoneHumidifier {
    fn ported(&self) -> bool {
        false
    }
}
