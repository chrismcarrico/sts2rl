// PORT-STATUS: done
//! `Prowess` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Prowess.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Prowess : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.FromPower<DexterityPower>()
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(1m),
//         new PowerVar<DexterityPower>(1m)
//     });
//     public Prowess()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<StrengthPower>(choiceContext, Owner.Creature, DynamicVars.Strength.BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<DexterityPower>(choiceContext, Owner.Creature, DynamicVars.Dexterity.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Dexterity.UpgradeValueBy(1m);
//         DynamicVars.Strength.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Prowess;

impl Hooks<CardUid> for Prowess {}

impl CardBehavior for Prowess {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let (s, d) = (cx.card(me).var(Var::StrengthPower), cx.card(me).var(Var::DexterityPower));
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::StrengthPower, s)?;
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::DexterityPower, d)?;
        Ok(())
    }
}
