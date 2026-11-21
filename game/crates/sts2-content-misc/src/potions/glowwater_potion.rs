// PORT-STATUS: done
//! `GlowwaterPotion` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/GlowwaterPotion.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class GlowwaterPotion : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Event;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.Self;
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(10));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         NCombatRoom.Instance?.PlaySplashVfx(Owner.Creature, new Color("83ebdf"));
//         List<CardModel> list = PileType.Hand.GetPile(Owner).Cards.ToList();
//         foreach (CardModel item in list)
//         {
//             await CardCmd.Exhaust(choiceContext, item);
//         }
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, Owner);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct GlowwaterPotion;

impl Hooks<PotionRef> for GlowwaterPotion {}

impl PotionBehavior for GlowwaterPotion {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, _target: Option<CreatureId>) -> R {
        // MP: `PileType.Hand.GetPile(Owner)`: the potion owner's hand.
        let list: Vec<CardUid> = cx.pc(cx.owner(_me)).hand.clone();
        for item in list {
            CardCmd::exhaust(cx, item, false)?;
        }
        CardPileCmd::draw(cx, cx.owner(_me), cx.potion_var(PotionId::GlowwaterPotion, Var::Cards), false)?;
        Ok(())
    }
}
