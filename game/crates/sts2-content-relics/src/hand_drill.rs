// PORT-STATUS: done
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

hooks! { impl Hooks<RelicRef> for HandDrill {
    fn after_damage_given(&self, cx: &mut Cx, _me: RelicRef, dealer: Option<CreatureId>, result: &DamageResult, _props: ValueProp, target: CreatureId, _card_source: Option<CardUid>) -> R {
        let owner = cx.owner_creature(_me);
        // MP: `dealer == Owner.Creature || dealer?.PetOwner == Owner`
        let by_owner = dealer.is_some_and(|d| d == owner || cx.creature(d).pet_owner == Some(cx.owner(_me)));
        if by_owner && !cx.creature(target).is_player && result.was_block_broken {
            let vulnerable = cx.relic_var(RelicId::HandDrill, Var::VulnerablePower);
            PowerCmd::apply(cx, PowerId::VulnerablePower, target, vulnerable, Some(owner), None)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for HandDrill {}
