// PORT-STATUS: stub
//! `HandDrill` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/HandDrill.cs`
//
// Hooks overridden in C#: AfterDamageGiven
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class HandDrill : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<VulnerablePower>(2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if ((dealer == Owner.Creature || dealer?.PetOwner == Owner) && !target.IsPlayer && result.WasBlockBroken)
//         {
//             Flash();
//             await PowerCmd.Apply<VulnerablePower>(choiceContext, target, DynamicVars.Vulnerable.BaseValue, Owner.Creature, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HandDrill;

impl Hooks<RelicRef> for HandDrill {}

impl RelicBehavior for HandDrill {
    fn ported(&self) -> bool {
        false
    }
}
