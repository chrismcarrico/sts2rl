// PORT-STATUS: done
//! `Reanimate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Reanimate.cs`
//
// Other overrides: CanonicalKeywords, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Reanimate : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new SummonVar(20m));
//     public override IEnumerable<CardKeyword> CanonicalKeywords => new _003C_003Ez__ReadOnlySingleElementList<CardKeyword>(CardKeyword.Exhaust);
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.SummonDynamic, DynamicVars.Summon));
//     public Reanimate()
//         : base(3, CardType.Skill, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, Necrobinder.GetSummonAnimIfApplicable(Owner.Character), Necrobinder.GetSummonDelayIfApplicable(Owner.Character));
//         await OstyCmd.Summon(choiceContext, Owner, DynamicVars.Summon.BaseValue, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Summon.UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Reanimate;

impl Hooks<CardUid> for Reanimate {}

impl CardBehavior for Reanimate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        OstyCmd::summon(cx, cx.owner(me), cx.card(me).var(Var::Summon), Some(ModelRef::Card(me)))?;
        Ok(())
    }
}
