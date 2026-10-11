// PORT-STATUS: stub
//! `Cleanse` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Cleanse.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Cleanse : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new SummonVar(3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon),
//         HoverTipFactory.FromKeyword(CardKeyword.Exhaust)
//     });
//     public Cleanse()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, Necrobinder.GetSummonAnimIfApplicable(Owner.Character), Necrobinder.GetSummonDelayIfApplicable(Owner.Character));
//         await OstyCmd.Summon(choiceContext, Owner, DynamicVars.Summon.BaseValue, this);
//         CardModel cardModel = (await CardSelectCmd.FromCombatPile(choiceContext, PileType.Draw.GetPile(Owner), Owner, new CardSelectorPrefs(CardSelectorPrefs.ExhaustSelectionPrompt, 1))).FirstOrDefault();
//         if (cardModel != null)
//         {
//             await CardCmd.Exhaust(choiceContext, cardModel);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Summon.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Cleanse;

impl Hooks<CardUid> for Cleanse {}

impl CardBehavior for Cleanse {
    fn ported(&self) -> bool {
        false
    }
}
