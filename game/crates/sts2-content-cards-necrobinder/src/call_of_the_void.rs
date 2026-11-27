// PORT-STATUS: done
//! `CallOfTheVoid` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/CallOfTheVoid.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class CallOfTheVoid : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public CallOfTheVoid()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<CallOfTheVoidPower>(choiceContext, Owner.Creature, DynamicVars.Cards.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CallOfTheVoid;

impl Hooks<CardUid> for CallOfTheVoid {}

impl CardBehavior for CallOfTheVoid {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PowerCmd::apply(cx, PowerId::CallOfTheVoidPower, cx.owner_creature(me), cx.card(me).var(Var::Cards), Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
