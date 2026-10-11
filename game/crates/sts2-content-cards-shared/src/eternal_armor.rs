// PORT-STATUS: done
//! `EternalArmor` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/EternalArmor.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class EternalArmor : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<PlatingPower>(),
//         HoverTipFactory.Static(StaticHoverTip.Block)
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PlatingPower>(9m));
//     public EternalArmor()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<PlatingPower>(choiceContext, Owner.Creature, DynamicVars["PlatingPower"].IntValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["PlatingPower"].UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EternalArmor;

impl Hooks<CardUid> for EternalArmor {}

impl CardBehavior for EternalArmor {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = Dec::from_i32(cx.card(me).var_int(Var::PlatingPower));
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::PlatingPower, amount)?;
        Ok(())
    }
}
