// PORT-STATUS: done
//! `Knockdown` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/Knockdown.cs`
//
// Other overrides: MultiplayerConstraint, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class Knockdown : CardModel
// {
//     public override CardMultiplayerConstraint MultiplayerConstraint => CardMultiplayerConstraint.MultiplayerOnly;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(10m, ValueProp.Move),
//         new PowerVar<KnockdownPower>(2m)
//     });
//     public Knockdown()
//         : base(3, CardType.Attack, CardRarity.Rare, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<KnockdownPower>(choiceContext, cardPlay.Target, DynamicVars["KnockdownPower"].BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//         DynamicVars["KnockdownPower"].UpgradeValueBy(1m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Knockdown;

impl Hooks<CardUid> for Knockdown {}

// Multiplayer only (`MultiplayerConstraint`): cannot appear in single player; ported literally.
impl CardBehavior for Knockdown {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let target = play.target.expect("cardPlay.Target");
        crate::helpers_cards_shared::attack_target(cx, me, play)?;
        let amount = cx.card(me).var(Var::KnockdownPower);
        PowerCmd::apply(cx, PowerId::KnockdownPower, target, amount, Some(cx.owner_creature(me)), Some(me))?;
        Ok(())
    }
}
