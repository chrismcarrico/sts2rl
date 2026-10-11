// PORT-STATUS: stub
//! `LunarPastry` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LunarPastry.cs`
//
// Hooks overridden in C#: AfterSideTurnEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LunarPastry : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StarsVar(1));
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LunarPastry;

impl Hooks<RelicRef> for LunarPastry {}

impl RelicBehavior for LunarPastry {
    fn ported(&self) -> bool {
        false
    }
}
