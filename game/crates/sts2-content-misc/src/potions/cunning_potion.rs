// PORT-STATUS: done
//! `CunningPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/CunningPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class CunningPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard<Shiv>(upgrade: true));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         foreach (CardModel item in await Shiv.CreateInHand(Owner, DynamicVars.Cards.IntValue, Owner.Creature.CombatState))
//         {
//             CardCmd.Upgrade(item);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CunningPotion;

impl Hooks<PotionRef> for CunningPotion {}

impl PotionBehavior for CunningPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        let count = cx.potion_var(PotionId::CunningPotion, Var::Cards).trunc_i32();
        for item in shared::shiv::create_in_hand(cx, cx.owner(_me), count)? {
            CardCmd::upgrade(cx.g, item);
        }
        Ok(())
    }

}
