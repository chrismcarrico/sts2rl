// PORT-STATUS: stub
//! `BloodVial` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BloodVial.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStartLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BloodVial : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(2m));
//     public override async Task AfterPlayerTurnStartLate(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.IntValue);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BloodVial;

impl Hooks<RelicRef> for BloodVial {}

impl RelicBehavior for BloodVial {
    fn ported(&self) -> bool {
        false
    }
}
