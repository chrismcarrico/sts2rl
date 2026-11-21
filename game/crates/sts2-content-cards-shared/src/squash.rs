// PORT-STATUS: done
//! `Squash` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Squash.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Squash : CardModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<VulnerablePower>());
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(10m, ValueProp.Move),
//         new PowerVar<VulnerablePower>(2m)
//     });
//     public Squash()
//         : base(1, CardType.Attack, CardRarity.Event, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, cardPlay.Target, DynamicVars.Vulnerable.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         DynamicVars.Vulnerable.UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Squash;

impl Hooks<CardUid> for Squash {}

impl CardBehavior for Squash {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        let amount = cx.card(me).var(Var::VulnerablePower);
        PowerCmd::apply(cx, PowerId::VulnerablePower, target, amount, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
