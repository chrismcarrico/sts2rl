// PORT-STATUS: done
//! `BookRepairKnife` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BookRepairKnife.cs`
//
// Hooks overridden in C#: AfterDiedToDoom
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BookRepairKnife : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DoomPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(3m));
//     public override Task AfterDiedToDoom(PlayerChoiceContext choiceContext, IReadOnlyList<Creature> creatures)
//     {
//         int num = creatures.Count((Creature c) => c != Owner.Creature && c.Powers.All((PowerModel p) => p.ShouldOwnerDeathTriggerFatal()));
//         if (num == 0)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue * (decimal)num);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BookRepairKnife;

hooks! { impl Hooks<RelicRef> for BookRepairKnife {
    fn after_died_to_doom(&self, cx: &mut Cx, _me: RelicRef, creatures: &[CreatureId]) -> R {
        let num = creatures
            .iter()
            .filter(|&&c| c != cx.owner_creature(_me) && cx.powers_of(c).all(|p| power_b(cx.power(p).id).should_owner_death_trigger_fatal(cx.g, p)))
            .count();
        if num == 0 {
            return Ok(());
        }
        let heal = cx.relic_var(RelicId::BookRepairKnife, Var::Heal) * Dec::from_i32(num as i32);
        CreatureCmd::heal(cx, cx.owner_creature(_me), heal)
    }
}}

impl RelicBehavior for BookRepairKnife {}
