// PORT-STATUS: done
//! `HiddenGem` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HiddenGem.cs`
//
// Other overrides: CanBeGeneratedInCombat, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HiddenGem : CardModel
// {
//     private const string _replayKey = "Replay";
//     public override bool CanBeGeneratedInCombat => false;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new IntVar("Replay", 2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.ReplayStatic));
//     public HiddenGem()
//         : base(1, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         List<CardModel> list = PileType.Draw.GetPile(Owner).Cards.ToList();
//         if (list.Count == 0)
//         {
//             return;
//         }
//         List<CardModel> list2 = list.Where((CardModel c) =>
//         {
//             bool flag = !c.Keywords.Contains(CardKeyword.Unplayable);
//             bool flag2 = flag;
//             if (flag2)
//             {
//                 CardType type = c.Type;
//                 bool flag3 = (uint)(type - 5) <= 1u;
//                 flag2 = !flag3;
//             }
//             return flag2 && c.GetEnchantedReplayCount() < 1;
//         }).ToList();
//         List<CardModel> list3 = list2.Where((CardModel c) =>
//         {
//             CardType type = c.Type;
//             return (uint)(type - 1) <= 2u;
//         }).ToList();
//         IEnumerable<CardModel> items = ((list3.Count == 0) ? list2 : list3);
//         CardModel cardModel = Owner.RunState.Rng.CombatCardSelection.NextItem(items);
//         if (cardModel != null)
//         {
//             cardModel.BaseReplayCount += DynamicVars["Replay"].IntValue;
//             CardCmd.Preview(cardModel);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Replay"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct HiddenGem;

impl Hooks<CardUid> for HiddenGem {}

impl CardBehavior for HiddenGem {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let list: Vec<CardUid> = cx.pc(cx.owner(me)).draw.clone();
        if list.is_empty() {
            return Ok(());
        }
        let list2: Vec<CardUid> = list
            .iter()
            .copied()
            .filter(|&c| {
                let flag = !card::has_keyword(cx.g, c, Keywords::UNPLAYABLE);
                // `(uint)(type - 5) <= 1u`: Curse or Quest.
                let flag2 = flag && !matches!(cx.card(c).ty(), CardType::Curse | CardType::Quest);
                flag2 && card::enchanted_replay_count(cx.g, c) < 1
            })
            .collect();
        // `(uint)(type - 1) <= 2u`: Attack, Skill or Power.
        let list3: Vec<CardUid> =
            list2.iter().copied().filter(|&c| matches!(cx.card(c).ty(), CardType::Attack | CardType::Skill | CardType::Power)).collect();
        let items = if list3.is_empty() { list2 } else { list3 };
        let card_model = cx.rng(Stream::CombatCardSelection).next_item(&items);
        if let Some(c) = card_model {
            let replay = cx.card(me).var_int(Var::Replay);
            cx.card_mut(c).base_replay_count += replay;
        }
        Ok(())
    }
}
