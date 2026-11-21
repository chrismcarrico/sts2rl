// PORT-STATUS: done
//! `DelicateFrond` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/DelicateFrond.cs`
//
// Hooks overridden in C#: BeforeCombatStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class DelicateFrond : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override async Task BeforeCombatStart()
//     {
//         Flash();
//         while (Owner.HasOpenPotionSlots)
//         {
//             PotionModel potion = PotionFactory.CreateRandomPotionOutOfCombat(Owner, Owner.RunState.Rng.CombatPotionGeneration).ToMutable();
//             if (!(await PotionCmd.TryToProcure(potion, Owner)).success)
//             {
//                 break;
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DelicateFrond;

hooks! { impl Hooks<RelicRef> for DelicateFrond {
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        while PotionCmd::has_open_potion_slots(cx.g, cx.owner(_me)) {
            let potion = run::with_rng(cx.g, RngSel::Run(Stream::CombatPotionGeneration), |g, r| relic_bag::create_random_potion_out_of_combat(g, g.owner(_me), r, &[]));
            let potion = potion.expect("CreateRandomPotionOutOfCombat");
            if !PotionCmd::try_to_procure(cx, cx.owner(_me), potion)? {
                break;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for DelicateFrond {}
