// PORT-STATUS: done
//! `EntropicBrew` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/EntropicBrew.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class EntropicBrew : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.AnyTime;
//     public override TargetType TargetType => TargetType.Self;
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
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

pub struct EntropicBrew;

impl Hooks<PotionRef> for EntropicBrew {}

impl PotionBehavior for EntropicBrew {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        while PotionCmd::has_open_potion_slots(cx.g, cx.owner(_me)) {
            // `PotionFactory.CreateRandomPotionOutOfCombat(Owner, Rng.CombatPotionGeneration).ToMutable()`:
            // a null pick (no potion of the rolled rarity) throws in C#.
            let potion = run::with_rng(cx.g, RngSel::Run(Stream::CombatPotionGeneration), |g, r| relic_bag::create_random_potion_out_of_combat(g, g.owner(_me), r, &[]))
                .expect("CreateRandomPotionOutOfCombat returned null");
            if !PotionCmd::try_to_procure(cx, cx.owner(_me), potion)? {
                break;
            }
        }
        Ok(())
    }
}
