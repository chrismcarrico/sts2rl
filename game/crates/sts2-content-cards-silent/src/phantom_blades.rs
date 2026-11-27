// PORT-STATUS: done
//! `PhantomBlades` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/PhantomBlades.cs`
//
// Other overrides: CanonicalTags, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class PhantomBlades : CardModel
// {
//     protected override HashSet<CardTag> CanonicalTags => new HashSet<CardTag>();
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromCard<Shiv>(),
//         HoverTipFactory.FromKeyword(CardKeyword.Retain)
//     });
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<PhantomBladesPower>(9m));
//     public PhantomBlades()
//         : base(1, CardType.Power, CardRarity.Uncommon, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<PhantomBladesPower>(choiceContext, Owner.Creature, DynamicVars["PhantomBladesPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["PhantomBladesPower"].UpgradeValueBy(3m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhantomBlades;

impl Hooks<CardUid> for PhantomBlades {}

impl CardBehavior for PhantomBlades {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::PhantomBladesPower, p, cx.card(me).var(Var::PhantomBladesPower), Some(p), Some(me))?;
        Ok(())
    }
}
