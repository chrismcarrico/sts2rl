// PORT-STATUS: stub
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

impl Hooks<RelicRef> for BookRepairKnife {}

impl RelicBehavior for BookRepairKnife {
    fn ported(&self) -> bool {
        false
    }
}
