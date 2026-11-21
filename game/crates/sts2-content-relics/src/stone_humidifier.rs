// PORT-STATUS: done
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

// DROPPED(ModifyExtraRestSiteHealText): rest-site button text only.
// MP-OK: `LocalContext.IsMe(Owner)` only gates that text.

hooks! { impl Hooks<RelicRef> for StoneHumidifier {
    fn after_rest_site_heal(&self, cx: &mut Cx, _me: RelicRef, player: PlayerId, _is_mimicked: bool) -> R {
        // MP: `if (player == Owner)`
        if player != cx.owner(_me) {
            return Ok(());
        }
        let amount = cx.relic_var(RelicId::StoneHumidifier, Var::MaxHp);
        CreatureCmd::gain_max_hp(cx, cx.owner_creature(_me), amount)
    }
}}

impl RelicBehavior for StoneHumidifier {}
