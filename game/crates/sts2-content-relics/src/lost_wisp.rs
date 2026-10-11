// PORT-STATUS: stub
//! `LostWisp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LostWisp.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LostWisp : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(8m, ValueProp.Unpowered));
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner && CombatManager.Instance.IsInProgress && cardPlay.Card.Type == CardType.Power)
//         {
//             Flash();
//             await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, DynamicVars.Damage.BaseValue, DynamicVars.Damage.Props, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LostWisp;

impl Hooks<RelicRef> for LostWisp {}

impl RelicBehavior for LostWisp {
    fn ported(&self) -> bool {
        false
    }
}
