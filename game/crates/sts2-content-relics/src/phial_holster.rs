// PORT-STATUS: done
//! `PhialHolster` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PhialHolster.cs`
//
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PhialHolster : RelicModel
// {
//     private const string _potionSlotsKey = "PotionSlots";
//     private const string _potionCountKey = "Potions";
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("PotionSlots", 1m),
//         new DynamicVar("Potions", 2m)
//     });
//     public override async Task AfterObtained()
//     {
//         await PlayerCmd.GainMaxPotionCount(DynamicVars["PotionSlots"].IntValue, Owner);
//         List<PotionModel> list = PotionFactory.CreateRandomPotionsOutOfCombat(Owner, DynamicVars["Potions"].IntValue, Owner.RunState.Rng.CombatPotionGeneration);
//         foreach (PotionModel item in list)
//         {
//             await PotionCmd.TryToProcure(item.ToMutable(), Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhialHolster;

impl Hooks<RelicRef> for PhialHolster {}

impl RelicBehavior for PhialHolster {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        let slots = cx.relic_var(RelicId::PhialHolster, Var::PotionSlots).trunc_i32();
        PlayerCmd::gain_max_potion_count(cx.g, cx.owner(_me), slots);
        let count = cx.relic_var(RelicId::PhialHolster, Var::Potions).trunc_i32().max(0) as usize;
        // `PotionFactory.CreateRandomPotionsOutOfCombat(Owner, count, Rng.CombatPotionGeneration)`
        let list = run::with_rng(cx.g, RngSel::Run(Stream::CombatPotionGeneration), |g, rng| {
            relic_bag::create_random_potions(relic_bag::potion_options(g, g.owner(_me), &[]), count, rng)
        });
        for item in list {
            // A null entry (no potion of the rolled rarity left) would throw in C#; it cannot happen with the full pools.
            let item = item.expect("no potion of the rolled rarity");
            PotionCmd::try_to_procure(cx, cx.owner(_me), item)?;
        }
        Ok(())
    }
}
