// PORT-STATUS: done
//! `KnockoutBlow` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/KnockoutBlow.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class KnockoutBlow : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(30m, ValueProp.Move),
//         new StarsVar(5)
//     });
//     public KnockoutBlow()
//         : base(3, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         if ((await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt", null, "blunt_attack.mp3")
//             .Execute(choiceContext)).Results.SelectMany((List<DamageResult> r) => r).Any((DamageResult r) => r.WasTargetKilled))
//         {
//             await PlayerCmd.GainStars(DynamicVars.Stars.BaseValue, Owner);
//         }
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(8m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct KnockoutBlow;

impl Hooks<CardUid> for KnockoutBlow {}

impl CardBehavior for KnockoutBlow {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        let (_, attack_command) = attack_target(cx, me, play)?;
        if attack_command.all_results().any(|r| r.was_target_killed) {
            PlayerCmd::gain_stars(cx, cx.owner(me), cx.card(me).var(Var::Stars))?;
        }
        Ok(())
    }
}
