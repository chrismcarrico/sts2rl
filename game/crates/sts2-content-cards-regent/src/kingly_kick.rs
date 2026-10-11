// PORT-STATUS: done
//! `KinglyKick` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/KinglyKick.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: OnPlay, OnUpgrade
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class KinglyKick : CardModel
// {
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DamageVar(27m, ValueProp.Move));
//     public KinglyKick()
//         : base(4, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash", null, "heavy_attack.mp3")
//             .Execute(choiceContext);
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(8m);
//     }
//     public override Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         EnergyCost.AddThisCombat(-1);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

pub struct KinglyKick;

hooks! { impl Hooks<CardUid> for KinglyKick {
    fn after_card_drawn(&self, cx: &mut Cx, me: CardUid, card: CardUid, _from_hand_draw: bool) -> R {
        if card != me {
            return Ok(());
        }
        cx.card_mut(me).cost.add_this_combat(-1);
        Ok(())
    }
}}

impl CardBehavior for KinglyKick {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        Ok(())
    }
}
