// PORT-STATUS: stub
//! `Spur` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Spur.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Spur : CardModel
// {
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Retain);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new SummonVar(3m),
//         new HealVar(5m)
//     });
//     public Spur()
//         : base(1, CardType.Skill, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, Necrobinder.GetSummonAnimIfApplicable(Owner.Character), Necrobinder.GetSummonDelayIfApplicable(Owner.Character));
//         await OstyCmd.Summon(choiceContext, Owner, DynamicVars.Summon.BaseValue, this);
//         await CreatureCmd.Heal(Owner.Osty, DynamicVars.Heal.BaseValue);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Summon.UpgradeValueBy(2m);
//         DynamicVars.Heal.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Spur;

impl Hooks<CardUid> for Spur {}

impl CardBehavior for Spur {
    fn ported(&self) -> bool {
        false
    }
}
