// PORT-STATUS: done
//! `RegalPillow` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RegalPillow.cs`
//
// Hooks overridden in C#: ModifyRestSiteHealAmount, AfterRestSiteHeal, ModifyExtraRestSiteHealText, AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RegalPillow : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(15m));
//     public override decimal ModifyRestSiteHealAmount(Creature creature, decimal amount)
//     {
//         if (creature.Player != Owner && creature.PetOwner != Owner)
//         {
//             return amount;
//         }
//         return amount + DynamicVars.Heal.BaseValue;
//     }
//     public override Task AfterRestSiteHeal(Player player, bool isMimicked)
//     {
//         if (player != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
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
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         Status = ((room is RestSiteRoom) ? RelicStatus.Active : RelicStatus.Normal);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RegalPillow;

hooks! { impl Hooks<RelicRef> for RegalPillow {
    fn modify_rest_site_heal_amount(&self, g: &Game, _me: RelicRef, creature: CreatureId, amount: Dec) -> Dec {
        // MP: `if (creature.Player != Owner && creature.PetOwner != Owner) return amount;`
        if g.controller_of(creature) != Some(g.owner(_me)) {
            return amount;
        }
        amount + g.relic_var(RelicId::RegalPillow, Var::Heal)
    }
    // DROPPED(AfterRestSiteHeal): Flash / Status only.
    // MP-OK: AfterRestSiteHeal's `if (player != Owner)` only guards that Flash.
    // DROPPED(ModifyExtraRestSiteHealText): rest-site button text.
    // MP-OK: its `LocalContext.IsMe(Owner)` check is part of that dropped text.
    // DROPPED(AfterRoomEntered): Status only.
}}

impl RelicBehavior for RegalPillow {}
