// PORT-STATUS: done
//! `KinglyPunch` (card). C# source: `src/MegaCrit.Sts2.Core.Models.Cards/KinglyPunch.cs`
//
// Hooks overridden in C#: AfterCardDrawn
// Other overrides: OnPlay, OnUpgrade, AfterDowngraded
//
// namespace MegaCrit.Sts2.Core.Models.Cards;
// public sealed class KinglyPunch : CardModel
// {
//     private const string _increaseKey = "Increase";
//     private decimal _extraDamage;
//     private decimal ExtraDamage
//     {
//         get
//         {
//             return _extraDamage;
//         }
//         set
//         {
//             AssertMutable();
//             _extraDamage = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DamageVar(8m, ValueProp.Move),
//         new DynamicVar("Increase", 4m)
//     });
//     public KinglyPunch()
//         : base(1, CardType.Attack, CardRarity.Uncommon, TargetType.AnyEnemy)
//     {
//     }
//     protected override async Task OnPlay(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         ArgumentNullException.ThrowIfNull(cardPlay.Target, "cardPlay.Target");
//         await DamageCmd.Attack(DynamicVars.Damage.BaseValue).FromCard(this).Targeting(cardPlay.Target)
//             .WithHitFx("vfx/vfx_attack_slash")
//             .Execute(choiceContext);
//     }
//     public override Task AfterCardDrawn(PlayerChoiceContext choiceContext, CardModel card, bool fromHandDraw)
//     {
//         if (card != this)
//         {
//             return Task.CompletedTask;
//         }
//         decimal baseValue = DynamicVars["Increase"].BaseValue;
//         DynamicVars.Damage.BaseValue += baseValue;
//         ExtraDamage += baseValue;
//         return Task.CompletedTask;
//     }
//     protected override void OnUpgrade()
//     {
//         DynamicVars.Damage.UpgradeValueBy(2m);
//         DynamicVars["Increase"].UpgradeValueBy(2m);
//     }
//     protected override void AfterDowngraded()
//     {
//         base.AfterDowngraded();
//         DynamicVars.Damage.BaseValue += ExtraDamage;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_regent::attack_target;

// `_extraDamage` (a `decimal`) lives in `dec_state`.

pub struct KinglyPunch;

hooks! { impl Hooks<CardUid> for KinglyPunch {
    fn after_card_drawn(&self, cx: &mut Cx, me: CardUid, card: CardUid, _from_hand_draw: bool) -> R {
        if card != me {
            return Ok(());
        }
        let base_value = cx.card(me).var(Var::Increase);
        cx.card_mut(me).add_var(Var::Damage, base_value);
        cx.card_mut(me).dec_state += base_value;
        Ok(())
    }
}}

impl CardBehavior for KinglyPunch {
    fn on_play(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        attack_target(cx, me, play)?;
        Ok(())
    }
    fn after_downgraded(&self, g: &mut Game, me: CardUid) {
        let extra = g.card(me).dec_state;
        g.card_mut(me).add_var(Var::Damage, extra);
    }
}
