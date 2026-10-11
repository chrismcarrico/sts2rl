// PORT-STATUS: stub
//! `FakeOrichalcum` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeOrichalcum.cs`
//
// Hooks overridden in C#: BeforeSideTurnEndVeryEarly, BeforeSideTurnEnd, BeforeSideTurnStart
// Other overrides: Rarity, MerchantCost
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeOrichalcum : RelicModel
// {
//     private bool _shouldTrigger;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new BlockVar(3m, ValueProp.Unpowered));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     private bool ShouldTrigger
//     {
//         get
//         {
//             return _shouldTrigger;
//         }
//         set
//         {
//             AssertMutable();
//             _shouldTrigger = value;
//         }
//     }
//     public override Task BeforeSideTurnEndVeryEarly(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         if (Owner.Creature.Block > 0)
//         {
//             return Task.CompletedTask;
//         }
//         ShouldTrigger = true;
//         return Task.CompletedTask;
//     }
//     public override async Task BeforeSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (ShouldTrigger)
//         {
//             ShouldTrigger = false;
//             Flash();
//             await CreatureCmd.GainBlock(Owner.Creature, DynamicVars.Block, null);
//         }
//     }
//     public override Task BeforeSideTurnStart(PlayerChoiceContext choiceContext, CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (!participants.Contains(Owner.Creature))
//         {
//             return Task.CompletedTask;
//         }
//         ShouldTrigger = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FakeOrichalcum;

impl Hooks<RelicRef> for FakeOrichalcum {}

impl RelicBehavior for FakeOrichalcum {
    fn ported(&self) -> bool {
        false
    }
}
