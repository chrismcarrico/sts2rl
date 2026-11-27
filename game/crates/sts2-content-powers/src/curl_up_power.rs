// PORT-STATUS: done
//! `CurlUpPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/CurlUpPower.cs`
//
// Hooks overridden in C#: AfterDamageReceived, AfterCardPlayed
// Other overrides: Type, StackType, ShouldScaleInMultiplayer, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class CurlUpPower : PowerModel
// {
//     private class Data
//     {
//         public CardModel? playedCard;
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     public override bool ShouldScaleInMultiplayer => true;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult _, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (target != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!props.IsPoweredAttack())
//         {
//             return Task.CompletedTask;
//         }
//         if (cardSource == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (GetInternalData<Data>().playedCard != null && cardSource != GetInternalData<Data>().playedCard)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().playedCard = cardSource;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card == GetInternalData<Data>().playedCard)
//         {
//             GetInternalData<Data>().playedCard = null;
//             SfxCmd.Play("event:/sfx/enemy/enemy_attacks/giant_louse/giant_louse_curl");
//             await CreatureCmd.TriggerAnim(Owner, "Curl", 0.25f);
//             await CreatureCmd.GainBlock(Owner, Amount, ValueProp.Unpowered, null);
//             if (Owner.Monster is LouseProgenitor louseProgenitor)
//             {
//                 louseProgenitor.Curled = true;
//             }
//             await PowerCmd.Remove(this);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct CurlUpPower;

use sts2_core::shared::hive::LOUSE_PROGENITOR_CURLED;

// `Data.playedCard` is `PowerInst::card`.

hooks! { impl Hooks<PowerRef> for CurlUpPower {
    fn after_damage_received(&self, cx: &mut Cx, me: PowerRef, target: CreatureId, _result: &DamageResult, props: ValueProp, _dealer: Option<CreatureId>, card_source: Option<CardUid>) -> R {
        if target != me.owner {
            return Ok(());
        }
        if !props.is_powered_attack() {
            return Ok(());
        }
        if card_source.is_none() {
            return Ok(());
        }
        let played = cx.power(me).card;
        if played.is_some() && card_source != played {
            return Ok(());
        }
        cx.power_mut(me).card = card_source;
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: PowerRef, play: &CardPlay) -> R {
        if Some(play.card) == cx.power(me).card {
            cx.power_mut(me).card = None;
            let amount = cx.power(me).amount;
            CreatureCmd::gain_block(cx, me.owner, Dec::from_i32(amount), ValueProp::UNPOWERED, None)?;
            if cx.creature(me.owner).monster_id() == Some(MonsterId::LouseProgenitor) {
                // `louseProgenitor.Curled = true`
                cx.monster_mut(me.owner).state[LOUSE_PROGENITOR_CURLED] = 1;
            }
            PowerCmd::remove(cx, me)?;
        }
        Ok(())
    }
}}

// MP: the `ShouldScaleInMultiplayer` override (listed in "Other overrides") is ported here.
impl PowerBehavior for CurlUpPower {
    // MP: `ShouldScaleInMultiplayer => true` (the amount an enemy receives is scaled by the base
    // `GetScaledAmountForMultiplayer`).
    fn should_scale_in_multiplayer(&self) -> bool {
        true
    }
}
