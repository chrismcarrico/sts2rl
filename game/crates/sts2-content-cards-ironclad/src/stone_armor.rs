// PORT-STATUS: done
//! `StoneArmor` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/StoneArmor.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class StoneArmor : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PlatingPower>(4m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<PlatingPower>(),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     public StoneArmor()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<PlatingPower>(choiceContext, Owner.Creature, DynamicVars["PlatingPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["PlatingPower"].UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StoneArmor;

impl Hooks<CardUid> for StoneArmor {}

impl CardBehavior for StoneArmor {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::PlatingPower, cx.owner_creature(me), cx.card(me).var(Var::PlatingPower), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
