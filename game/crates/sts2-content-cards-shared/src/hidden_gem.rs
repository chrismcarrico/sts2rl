// PORT-STATUS: stub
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
    fn ported(&self) -> bool {
        false
    }
}
