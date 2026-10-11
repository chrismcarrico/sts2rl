// PORT-STATUS: stub
//! `FencingManual` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FencingManual.cs`
//
// Hooks overridden in C#: AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FencingManual : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new ForgeVar(10));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             await ForgeCmd.Forge(DynamicVars.Forge.BaseValue, Owner, this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FencingManual;

impl Hooks<RelicRef> for FencingManual {}

impl RelicBehavior for FencingManual {
    fn ported(&self) -> bool {
        false
    }
}
