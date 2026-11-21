// PORT-STATUS: done
//! `TungstenRod` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/TungstenRod.cs`
//
// Hooks overridden in C#: ModifyHpLostAfterOsty, AfterModifyingHpLostAfterOsty
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class TungstenRod : RelicModel
// {
//     private const string _hpLossReductionKey = "HpLossReduction";
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("HpLossReduction", 1m));
//     public override decimal ModifyHpLostAfterOsty(Creature target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner.Creature)
//         {
//             return amount;
//         }
//         return Math.Max(0m, amount - DynamicVars["HpLossReduction"].BaseValue);
//     }
//     public override Task AfterModifyingHpLostAfterOsty()
//     {
//         Flash();
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct TungstenRod;

// DROPPED(AfterModifyingHpLostAfterOsty): Flash only.

hooks! { impl Hooks<RelicRef> for TungstenRod {
    fn modify_hp_lost_after_osty(&self, g: &Game, _me: RelicRef, target: CreatureId, amount: Dec, _props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> Dec {
        if target != g.owner_creature(_me) {
            return amount;
        }
        Dec::ZERO.max(amount - g.relic_var(RelicId::TungstenRod, Var::HpLossReduction))
    }
}}

impl RelicBehavior for TungstenRod {}
