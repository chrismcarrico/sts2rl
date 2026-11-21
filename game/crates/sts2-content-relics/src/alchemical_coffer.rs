// PORT-STATUS: done
//! `AlchemicalCoffer` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/AlchemicalCoffer.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class AlchemicalCoffer : RelicModel
// {
//     private const string _potionSlotsKey = "PotionSlots";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("PotionSlots", 4m));
//     public override async Task AfterObtained()
//     {
//         int originalSlotCount = Owner.MaxPotionCount;
//         await PlayerCmd.GainMaxPotionCount(DynamicVars["PotionSlots"].IntValue, Owner);
//         List<PotionModel> potions = PotionFactory.CreateRandomPotionsOutOfCombat(Owner, DynamicVars["PotionSlots"].IntValue, Owner.RunState.Rng.CombatPotionGeneration);
//         for (int i = 0; i < potions.Count; i++)
//         {
//             await PotionCmd.TryToProcure(potions[i].ToMutable(), Owner, originalSlotCount + i);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct AlchemicalCoffer;

impl Hooks<RelicRef> for AlchemicalCoffer {}

impl RelicBehavior for AlchemicalCoffer {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let slots = cx.relic_var(RelicId::AlchemicalCoffer, Var::PotionSlots).trunc_i32();
        // MP: `Owner` is the relic holder, not the first player
        let original_slot_count = cx.player(cx.owner(_me)).potions.len();
        PlayerCmd::gain_max_potion_count(cx.g, cx.owner(_me), slots);
        let potions = run::with_rng(cx.g, RngSel::Run(Stream::CombatPotionGeneration), |g, r| {
            relic_bag::create_random_potions(relic_bag::potion_options(g, g.owner(_me), &[]), slots as usize, r)
        });
        for (i, p) in potions.into_iter().enumerate() {
            let p = p.expect("potions[i]");
            PotionCmd::try_to_procure_at(cx, cx.owner(_me), p, Some(original_slot_count + i))?;
        }
        Ok(())
    }
}
