// PORT-STATUS: stub
//! `CharonsAshes` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/CharonsAshes.cs`
//
// Hooks overridden in C#: AfterCardExhausted
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class CharonsAshes : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(3m, ValueProp.Unpowered));
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool _)
//     {
//         if (card.Owner == Owner)
//         {
//             Flash();
//             DamageVar damage = DynamicVars.Damage;
//             await CreatureCmd.Damage(choiceContext, Owner.Creature.CombatState.HittableEnemies, damage.BaseValue, damage.Props, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CharonsAshes;

impl Hooks<RelicRef> for CharonsAshes {}

impl RelicBehavior for CharonsAshes {
    fn ported(&self) -> bool {
        false
    }
}
