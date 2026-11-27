// PORT-STATUS: done
//! `Anticipate` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Anticipate.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Anticipate : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DexterityPower>(2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>());
//     public Anticipate()
//         : base(0, CardType.Skill, CardRarity.Common, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "Cast", Owner.Character.CastAnimDelay);
//         await PowerCmd.Apply<AnticipatePower>(choiceContext, Owner.Creature, DynamicVars.Dexterity.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Dexterity.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Anticipate;

impl Hooks<CardUid> for Anticipate {}

impl CardBehavior for Anticipate {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::AnticipatePower, p, cx.card(me).var(Var::DexterityPower), Some(p), Some(me))?;
        Ok(())
    }
}
