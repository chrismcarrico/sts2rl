// PORT-STATUS: done
//! `WroughtInWar` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/WroughtInWar.cs`
//
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class WroughtInWar : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(7m, ValueProp.Move),
//         new ForgeVar(7)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromForge();
//     public WroughtInWar()
//         : base(1, CardType.Attack, CardRarity.Common, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_blunt")
//             .Execute(choiceContext);
//         await ForgeCmd.Forge(DynamicVars.Forge.IntValue, Owner, this);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         DynamicVars.Forge.UpgradeValueBy(2m);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::{attack_target, forge_var};

pub struct WroughtInWar;

impl Hooks<CardUid> for WroughtInWar {}

impl CardBehavior for WroughtInWar {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        forge_var(cx, me)
    }
}
