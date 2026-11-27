// PORT-STATUS: done
//! `CureAll` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/CureAll.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class CureAll : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Uncommon;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar(1),
//         new CardsVar(2)
//     });
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     protected override async Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("a296a3"));
//         await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, target.Player);
//         await CardPileCmd.Draw(choiceContext, DynamicVars.Cards.BaseValue, target.Player);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CureAll;

impl Hooks<PotionRef> for CureAll {}

impl PotionBehavior for CureAll {
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let target = target.expect("target");
        // MP: `target.Player` (an AnyPlayer potion can be thrown to a teammate).
        let tp = cx.player_of(target).expect("AnyPlayer potion target is a player");
        PlayerCmd::gain_energy(cx, tp, cx.potion_var(PotionId::CureAll, Var::Energy))?;
        CardPileCmd::draw(cx, tp, cx.potion_var(PotionId::CureAll, Var::Cards), false)?;
        Ok(())
    }
}
