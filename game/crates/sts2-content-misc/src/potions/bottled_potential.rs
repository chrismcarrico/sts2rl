// PORT-STATUS: done
//! `BottledPotential` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/BottledPotential.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class BottledPotential : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(5));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("e645db"));
//         await CardPileCmd.Add(PileType.Hand.GetPile(target.Player).Cards, PileType.Draw);
//         await CardPileCmd.Shuffle(choiceContext, target.Player);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, target.Player);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BottledPotential;

impl Hooks<PotionRef> for BottledPotential {}

impl PotionBehavior for BottledPotential {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        // MP: `target.Player` (an AnyPlayer potion can be thrown to a teammate).
        let tp = cx.player_of(target).expect("AnyPlayer potion target is a player");
        let hand: Vec<CardUid> = cx.pc(tp).hand.clone();
        CardPileCmd::add_many(cx, &hand, PileType::Draw, CardPilePosition::Bottom, None)?;
        CardPileCmd::shuffle(cx, tp)?;
        CardPileCmd::draw(cx, tp, cx.potion_var(PotionId::BottledPotential, Var::Cards), false)?;
        Ok(())
    }
}
