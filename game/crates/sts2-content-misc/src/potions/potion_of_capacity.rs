// PORT-STATUS: done
//! `PotionOfCapacity` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/PotionOfCapacity.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class PotionOfCapacity : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new RepeatVar(2));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color("91a19f"));
//         await OrbCmd.AddSlots(Owner, DynamicVars.Repeat.IntValue);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PotionOfCapacity;

impl Hooks<PotionRef> for PotionOfCapacity {}

impl PotionBehavior for PotionOfCapacity {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let amount = cx.potion_var(PotionId::PotionOfCapacity, Var::Repeat).trunc_i32();
        OrbCmd::add_slots(cx, cx.owner(_me), amount)?;
        Ok(())
    }
}
