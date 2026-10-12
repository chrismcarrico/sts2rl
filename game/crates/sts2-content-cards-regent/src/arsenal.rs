// PORT-STATUS: done
//! `Arsenal` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Arsenal.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Arsenal : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<ArsenalPower>(1m));
//     public Arsenal()
//         : base(1, CardType.Power, CardRarity.Rare, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<ArsenalPower>(choiceContext, Owner.Creature, DynamicVars["ArsenalPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         AddKeyword(CardKeyword.Innate);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

pub struct Arsenal;

impl Hooks<CardUid> for Arsenal {}

impl CardBehavior for Arsenal {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        apply_self(cx, me, PowerId::ArsenalPower, cx.card(me).var(Var::ArsenalPower))?;
        Ok(())
    }
}
