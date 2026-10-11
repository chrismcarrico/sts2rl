// PORT-STATUS: stub
//! `PhylacteryUnbound` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PhylacteryUnbound.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterSideTurnStart
// Other overrides: Rarity, SpawnsPets
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PhylacteryUnbound : RelicModel
// {
//     private const string _startOfCombatKey = "StartOfCombat";
//     private const string _startOfTurnKey = "StartOfTurn";
//     public override RelicRarity Rarity => RelicRarity.Starter;
//     public override bool SpawnsPets => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new SummonVar("StartOfCombat", 5m),
//         new SummonVar("StartOfTurn", 2m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonStatic));
//     public override async Task BeforeCombatStart()
//     {
//         await OstyCmd.Summon(new ThrowingPlayerChoiceContext(), Owner, DynamicVars["StartOfCombat"].BaseValue, this);
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             await OstyCmd.Summon(new ThrowingPlayerChoiceContext(), Owner, DynamicVars["StartOfTurn"].BaseValue, this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhylacteryUnbound;

impl Hooks<RelicRef> for PhylacteryUnbound {}

impl RelicBehavior for PhylacteryUnbound {
    fn ported(&self) -> bool {
        false
    }
}
