// PORT-STATUS: stub
//! `SoldiersStew` (potion). C# source: `src/MegaCrit.Sts2.Core.Models.Potions/SoldiersStew.cs`
//
// Other overrides: Rarity, Usage, TargetType, OnUse
//
// namespace MegaCrit.Sts2.Core.Models.Potions;
// public sealed class SoldiersStew : PotionModel
// {
//     public override PotionRarity Rarity => PotionRarity.Rare;
//     public override PotionUsage Usage => PotionUsage.CombatOnly;
//     public override TargetType TargetType => TargetType.AnyPlayer;
//     public override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.ReplayStatic));
//     protected override Task OnUse(PlayerChoiceContext choiceContext, Creature? target)
//     {
//         PotionModel.AssertValidForTargetedPotion(target);
//         NCombatRoom.Instance?.PlaySplashVfx(target, new Color("e6a045"));
//         List<CardModel> list = target.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Tags.Contains(CardTag.Strike)).ToList();
//         foreach (CardModel item in list)
//         {
//             item.BaseReplayCount++;
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SoldiersStew;

impl Hooks<PotionRef> for SoldiersStew {}

impl PotionBehavior for SoldiersStew {
    fn ported(&self) -> bool {
        false
    }
}
