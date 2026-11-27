// PORT-STATUS: done
//! `WraithForm` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/WraithForm.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class WraithForm : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<IntangiblePower>(2m),
//         new PowerVar<WraithFormPower>(1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<IntangiblePower>(),
//         HoverTipFactory.FromPower<DexterityPower>()
//     });
//     public WraithForm()
//         : base(3, CardType.Power, CardRarity.Ancient, TargetType.Self)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         await CreatureCmd.TriggerAnim(Owner.Creature, "PowerUp", Owner.Character.PowerUpAnimDelay);
//         await PowerCmd.Apply<IntangiblePower>(choiceContext, Owner.Creature, DynamicVars["IntangiblePower"].BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<WraithFormPower>(choiceContext, Owner.Creature, DynamicVars["WraithFormPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars["IntangiblePower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct WraithForm;

impl Hooks<CardUid> for WraithForm {}

impl CardBehavior for WraithForm {
    fn on_play(&self, cx: &mut Cx, me: CardUid, _play: &CardPlay) -> R {
        let p = cx.owner_creature(me);
        PowerCmd::apply(cx, PowerId::IntangiblePower, p, cx.card(me).var(Var::IntangiblePower), Some(p), Some(me))?;
        PowerCmd::apply(cx, PowerId::WraithFormPower, p, cx.card(me).var(Var::WraithFormPower), Some(p), Some(me))?;
        Ok(())
    }
}
