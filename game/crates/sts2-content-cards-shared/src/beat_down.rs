// PORT-STATUS: done
//! `BeatDown` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/BeatDown.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class BeatDown : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     public BeatDown()
//         : base(3, CardType.Skill, CardRarity.Rare, TargetType.RandomEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         CardPile pile = PileType.Discard.GetPile(Owner);
//         IEnumerable<CardModel> enumerable = pile.Cards.Where((CardModel c) => c.Type == CardType.Attack && !c.Keywords.Contains(CardKeyword.Unplayable)).ToList().StableShuffle(Owner.RunState.Rng.Shuffle)
//             .Take(DynamicVars.Cards.IntValue);
//         foreach (CardModel item in enumerable)
//         {
//             if (!CombatManager.Instance.IsOverOrEnding)
//             {
//                 if (item.TargetType == TargetType.AnyEnemy)
//                 {
//                     Creature target = Owner.RunState.Rng.CombatTargets.NextItem(CombatState.HittableEnemies);
//                     await CardCmd.AutoPlay(choiceContext, item, target);
//                 }
//                 else
//                 {
//                     await CardCmd.AutoPlay(choiceContext, item, null);
//                 }
//                 continue;
//             }
//             break;
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Cards.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeatDown;

impl Hooks<CardUid> for BeatDown {}

impl CardBehavior for BeatDown {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let mut list: Vec<CardUid> = cx
            .pc(cx.owner(me))
            .discard
            .iter()
            .copied()
            .filter(|&c| cx.card(c).ty() == CardType::Attack && !card::has_keyword(cx.g, c, Keywords::UNPLAYABLE))
            .collect();
        CardPileCmd::stable_shuffle_cards(cx.g, &mut list, Stream::Shuffle);
        let take = cx.card(me).var_int(Var::Cards).max(0) as usize;
        for item in list.into_iter().take(take) {
            if !hook::is_over_or_ending(cx.g) {
                if card::target_type(cx.g, item) == TargetType::AnyEnemy {
                    let enemies = cx.hittable_enemies();
                    let target = cx.rng(Stream::CombatTargets).next_item(&enemies);
                    CardCmd::auto_play(cx, item, target, AutoPlayType::Default, false)?;
                } else {
                    CardCmd::auto_play(cx, item, None, AutoPlayType::Default, false)?;
                }
                continue;
            }
            break;
        }
        Ok(())
    }
}
