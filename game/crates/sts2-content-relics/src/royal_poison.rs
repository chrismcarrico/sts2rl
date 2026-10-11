// PORT-STATUS: stub
//! `RoyalPoison` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RoyalPoison.cs`
//
// Hooks overridden in C#: AfterPlayerTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RoyalPoison : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(4m, ValueProp.Unblockable | ValueProp.Unpowered));
//     public override async Task AfterPlayerTurnStart(PlayerChoiceContext choiceContext, Player player)
//     {
//         if (player == Owner && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, Owner.Creature, DynamicVars.Damage, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RoyalPoison;

impl Hooks<RelicRef> for RoyalPoison {}

impl RelicBehavior for RoyalPoison {
    fn ported(&self) -> bool {
        false
    }
}
