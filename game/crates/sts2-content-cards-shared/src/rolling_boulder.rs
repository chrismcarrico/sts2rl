// PORT-STATUS: done
//! `RollingBoulder` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/RollingBoulder.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class RollingBoulder : CardModel
// {
//     public const int incrementAmount = 5;
//     private const string _incrementAmountKey = "IncrementAmount";
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<RollingBoulderPower>(5m),
//         new DynamicVar("IncrementAmount", 5m)
//     });
//     public RollingBoulder()
//         : base(3, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<RollingBoulderPower>(choiceContext, Owner.Creature, DynamicVars["RollingBoulderPower"].IntValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["RollingBoulderPower"].UpgradeValueBy(5m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RollingBoulder;

impl Hooks<CardUid> for RollingBoulder {}

impl CardBehavior for RollingBoulder {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let amount = Dec::from_i32(cx.card(me).var_int(Var::RollingBoulderPower));
        crate::helpers_cards_shared::apply_self(cx, me, PowerId::RollingBoulderPower, amount)?;
        Ok(())
    }
}
