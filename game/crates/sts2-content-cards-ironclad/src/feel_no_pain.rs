// PORT-STATUS: done
//! `FeelNoPain` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FeelNoPain.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FeelNoPain : CardModel
// {
//     private const string _powerVarName = "Power";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Power", 3m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromKeyword(CardKeyword.Exhaust),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     public FeelNoPain()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<FeelNoPainPower>(choiceContext, Owner.Creature, DynamicVars["Power"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["Power"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct FeelNoPain;

impl Hooks<CardUid> for FeelNoPain {}

impl CardBehavior for FeelNoPain {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::FeelNoPainPower, cx.owner_creature(me), cx.card(me).var(Var::Power), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
