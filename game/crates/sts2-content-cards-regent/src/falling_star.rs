// PORT-STATUS: done
//! `FallingStar` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/FallingStar.cs`
//
// Other overrides: CanonicalStarCost, OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class FallingStar : CardModel
// {
//     public override int CanonicalStarCost => 2;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new DamageVar(8m, ValueProp.Move),
//         new PowerVar<VulnerablePower>(1m),
//         new PowerVar<WeakPower>(1m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<WeakPower>(),
//         HoverTipFactory.FromPower<VulnerablePower>()
//     });
//     public FallingStar()
//         : base(0, CardType.Attack, CardRarity.Basic, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_starry_impact", "blunt_attack.mp3")
//             .Execute(choiceContext);
//         await PowerCmd.Apply<WeakPower>(choiceContext, cardPlay.Target, DynamicVars.Weak.BaseValue, Owner.Creature, this);
//         await PowerCmd.Apply<VulnerablePower>(choiceContext, cardPlay.Target, DynamicVars.Vulnerable.BaseValue, Owner.Creature, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(4m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::{attack_target, weak_then_vulnerable};

pub struct FallingStar;

impl Hooks<CardUid> for FallingStar {}

impl CardBehavior for FallingStar {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let (target, _) = attack_target(cx, me, play)?;
        weak_then_vulnerable(cx, me, target)
    }
}
