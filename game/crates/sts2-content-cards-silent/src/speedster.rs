// PORT-STATUS: done
//! `Speedster` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Speedster.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Speedster : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<SpeedsterPower>(2m));
//     public Speedster()
//         : base(2, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await PowerCmd.Apply<SpeedsterPower>(choiceContext, Owner.Creature, DynamicVars["SpeedsterPower"].IntValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Speedster;

impl Hooks<CardUid> for Speedster {}

impl CardBehavior for Speedster {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        let amount = Dec::from_i32(cx.card(me).var_int(Var::SpeedsterPower));
        PowerCmd::apply(cx, PowerId::SpeedsterPower, p, amount, Some(p), Some(me))?;
        Ok(())
    }
}
