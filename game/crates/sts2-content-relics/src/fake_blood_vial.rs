// PORT-STATUS: stub
//! `FakeBloodVial` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeBloodVial.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStartLate
// Other overrides: Rarity, MerchantCost
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeBloodVial : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override int MerchantCost => 50;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(1m));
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

pub struct FakeBloodVial;

impl Hooks<RelicRef> for FakeBloodVial {}

impl RelicBehavior for FakeBloodVial {
    fn ported(&self) -> bool {
        false
    }
}
