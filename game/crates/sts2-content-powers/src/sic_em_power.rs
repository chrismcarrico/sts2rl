// PORT-STATUS: done
//! `SicEmPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SicEmPower.cs`
//
// Hooks overridden in C#: AfterDamageGiven, AfterSideTurnEnd
// Other overrides: Type, StackType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SicEmPower : PowerModel
// {
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonStatic));
//     public override async Task AfterDamageGiven(PlayerChoiceContext choiceContext, Creature? dealer, DamageResult result, ValueProp props, Creature target, CardModel? cardSource)
//     {
//         if (dealer?.Monster is Osty osty && osty.Creature.PetOwner != null && Applier != null && osty.Creature.PetOwner.Creature == Applier && target == Owner)
//         {
//             await OstyCmd.Summon(choiceContext, dealer.PetOwner, Amount, this);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner))
//         {
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;
// MP-OK: `PetOwner` is the Osty's own player (`pet_owner`).
// MP-OK: `PetOwner` is the Osty's own player (`pet_owner`).

pub struct SicEmPower;

hooks! { impl Hooks<PowerRef> for SicEmPower {
    fn after_damage_given(&self, cx: &mut Cx, me: PowerRef, dealer: Option<CreatureId>, _result: &DamageResult, _props: ValueProp, target: CreatureId, _card_source: Option<CardUid>) -> R {
        let Some(dealer) = dealer else { return Ok(()) };
        if cx.creature(dealer).monster_id() != Some(MonsterId::Osty) {
            return Ok(());
        }
        // osty.Creature.PetOwner != null && Applier != null && PetOwner.Creature == Applier && target == Owner
        let pet_owner = cx.g.pet_owner_creature(dealer);
        let applier = cx.power(me).applier;
        if pet_owner.is_some() && applier.is_some() && pet_owner == applier && target == me.owner {
            let amount = Dec::from_i32(cx.power(me).amount);
            // `OstyCmd.Summon(.., dealer.PetOwner, ..)`
            let pet_owner = cx.creature(dealer).pet_owner.expect("dealer.PetOwner");
            OstyCmd::summon(cx, pet_owner, amount, Some(ModelRef::Power(me)))?;
        }
        Ok(())
    }

    fn after_side_turn_end(&self, cx: &mut Cx, me: PowerRef, _side: CombatSide, participants: &[CreatureId]) -> R {
        if participants.contains(&me.owner) {
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for SicEmPower {}
