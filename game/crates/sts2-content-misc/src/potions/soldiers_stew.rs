// PORT-STATUS: done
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
    fn on_use(&self, cx: &mut Cx, _me: PotionRef, _id: PotionId, target: Option<CreatureId>) -> R {
        // PotionModel.AssertValidForTargetedPotion(target)
        let _target = target.expect("target");
        // `target.Player.PlayerCombatState.AllCards`: every card in the five combat piles.
        let pc = cx.pc(cx.player_of(_target).expect("target.Player"));
        let list: Vec<CardUid> = ALL_PILES.iter().flat_map(|p| pc.pile(*p).iter().copied()).filter(|u| cx.card(*u).tags().contains(Tags::STRIKE)).collect();
        for item in list {
            cx.card_mut(item).base_replay_count += 1;
        }
        Ok(())
    }
}
