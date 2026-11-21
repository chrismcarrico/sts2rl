// PORT-STATUS: done
//! `HiddenCache` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/HiddenCache.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class HiddenCache : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StarsVar(1),
//         new PowerVar<StarNextTurnPower>(3m)
//     });
//     public HiddenCache()
//         : base(1, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         await PowerCmd.Apply<StarNextTurnPower>(choiceContext, Owner.Creature, DynamicVars["StarNextTurnPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["StarNextTurnPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use sts2_core::cmd::power::apply_self;

pub struct HiddenCache;

impl Hooks<CardUid> for HiddenCache {}

impl CardBehavior for HiddenCache {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        PlayerCmd::gain_stars(cx, cx.owner(me), cx.card(me).var(Var::Stars))?;
        apply_self(cx, me, PowerId::StarNextTurnPower, cx.card(me).var(Var::StarNextTurnPower))?;
        Ok(())
    }
}
