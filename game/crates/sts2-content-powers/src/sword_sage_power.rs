// PORT-STATUS: done
//! `SwordSagePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SwordSagePower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged, AfterCardEnteredCombat
// Other overrides: Type, StackType, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SwordSagePower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             List<IHoverTip> list = new List<IHoverTip>();
//             list.AddRange(HoverTipFactory.FromCardWithCardHoverTips<SovereignBlade>());
//             list.Add(HoverTipFactory.Static(StaticHoverTip.ReplayStatic));
//             return new _003C_003Ez__ReadOnlyList<IHoverTip>(list);
//         }
//     }
//     public override Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (!(power is SwordSagePower))
//         {
//             return Task.CompletedTask;
//         }
//         if (power.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         IEnumerable<CardModel> enumerable = Owner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             TryAddReplays(item, (int)amount);
//         }
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.IsClone)
//         {
//             return Task.CompletedTask;
//         }
//         TryAddReplays(card, Amount);
//         return Task.CompletedTask;
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         IEnumerable<CardModel> enumerable = oldOwner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>();
//         foreach (CardModel item in enumerable)
//         {
//             if (item is SovereignBlade sovereignBlade)
//             {
//                 sovereignBlade.BaseReplayCount -= Amount;
//             }
//         }
//         return Task.CompletedTask;
//     }
//     private bool TryAddReplays(CardModel card, int amount)
//     {
//         if (card.Owner != Owner.Player)
//         {
//             return false;
//         }
//         if (!(card is SovereignBlade sovereignBlade))
//         {
//             return false;
//         }
//         sovereignBlade.BaseReplayCount += amount;
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SwordSagePower;

/// `Owner.Player?.PlayerCombatState?.AllCards ?? Array.Empty<CardModel>()`
fn all_cards(g: &Game, owner: CreatureId) -> Vec<CardUid> {
    match g.player_of(owner) {
        Some(p) => g.combat_cards_of(p),
        None => Vec::new(),
    }
}

/// `TryAddReplays(card, amount)`
fn try_add_replays(g: &mut Game, me: PowerRef, card: CardUid, amount: i32) -> bool {
    // MP: `if (card.Owner != Owner.Player) return false;`
    if Some(g.card(card).owner) != g.player_of(me.owner) {
        return false;
    }
    if g.card(card).id != CardId::SovereignBlade {
        return false;
    }
    g.card_mut(card).base_replay_count += amount;
    true
}

hooks! { impl Hooks<PowerRef> for SwordSagePower {
    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, amount: Dec, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if cx.power(power).id != PowerId::SwordSagePower {
            return Ok(());
        }
        // MP: `if (power.Owner != Owner) return;`
        if power.owner != me.owner {
            return Ok(());
        }
        for item in all_cards(cx.g, me.owner) {
            try_add_replays(cx.g, me, item, amount.trunc_i32());
        }
        Ok(())
    }
    fn after_card_entered_combat(&self, cx: &mut Cx, me: PowerRef, card: CardUid) -> R {
        if cx.card(card).is_clone() {
            return Ok(());
        }
        let amount = cx.power(me).amount;
        try_add_replays(cx.g, me, card, amount);
        Ok(())
    }
}}

impl PowerBehavior for SwordSagePower {
    fn after_removed(&self, cx: &mut Cx, me: PowerRef, old_owner: CreatureId) -> R {
        let amount = cx.power(me).amount;
        for item in all_cards(cx.g, old_owner) {
            if cx.card(item).id == CardId::SovereignBlade {
                cx.card_mut(item).base_replay_count -= amount;
            }
        }
        Ok(())
    }
}
