// PORT-STATUS: blocked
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
    fn ported(&self) -> bool {
        false
    }
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let _original_slot_count = cx.player.potions.len();
        let slots = cx.relic_var(RelicId::AlchemicalCoffer, Var::PotionSlots).trunc_i32();
        PlayerCmd::gain_max_potion_count(cx.g, slots);
        let potions = run::with_rng(cx.g, RngSel::Run(Stream::CombatPotionGeneration), |g, r| {
            relic_bag::create_random_potions(relic_bag::potion_options(g, &[]), slots as usize, r)
        });
        for p in potions {
            // BLOCKED(core): potion-procure-at-slot. C# procures into slot `originalSlotCount + i`;
            // the engine only fills the first free slot, which differs when older slots are empty.
            let p = p.expect("potions[i]");
            PotionCmd::try_to_procure(cx, p)?;
        }
        Ok(())
    }
}
