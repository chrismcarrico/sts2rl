// PORT-STATUS: done
//! `Vambrace` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Vambrace.cs`
//
// Hooks overridden in C#: BeforeCombatStart, ModifyBlockMultiplicative, AfterModifyingBlockAmount, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Vambrace : RelicModel
// {
//     private CardModel? _triggeringCard;
//     private bool _blockGainedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     private CardModel? TriggeringCard
//     {
//         get
//         {
//             return _triggeringCard;
//         }
//         set
//         {
//             AssertMutable();
//             _triggeringCard = value;
//         }
//     }
//     private bool BlockGainedThisCombat
//     {
//         get
//         {
//             return _blockGainedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _blockGainedThisCombat = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override Task BeforeCombatStart()
//     {
//         TriggeringCard = null;
//         BlockGainedThisCombat = false;
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyBlockMultiplicative(Creature target, decimal block, ValueProp props, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (!props.IsCardOrMonsterMove())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (TriggeringCard != null && TriggeringCard != cardSource)
//         {
//             return 1m;
//         }
//         if (cardSource.Owner != Owner)
//         {
//             return 1m;
//         }
//         if (BlockGainedThisCombat)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override Task AfterModifyingBlockAmount(decimal modifiedAmount, CardModel? cardSource, CardPlay? cardPlay)
//     {
//         if (modifiedAmount <= 0m)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardSource == null)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         Status = RelicStatus.Normal;
//         TriggeringCard = cardSource;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card != TriggeringCard)
//         {
//             return Task.CompletedTask;
//         }
//         if (BlockGainedThisCombat)
//         {
//             return Task.CompletedTask;
//         }
//         BlockGainedThisCombat = true;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         TriggeringCard = null;
//         BlockGainedThisCombat = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Vambrace;

/// `_triggeringCard`: the card's uid + 1, 0 for null.
const TRIGGERING_CARD: usize = 0;
/// `_blockGainedThisCombat`
const BLOCK_GAINED_THIS_COMBAT: usize = 1;

fn triggering_card(g: &Game, me: RelicRef) -> Option<CardUid> {
    match g.relic(me).unwrap().state[TRIGGERING_CARD] {
        0 => None,
        n => Some(CardUid((n - 1) as u32)),
    }
}

fn reset(cx: &mut Cx, me: RelicRef) {
    let r = cx.relic_mut(me).unwrap();
    r.state[TRIGGERING_CARD] = 0;
    r.state[BLOCK_GAINED_THIS_COMBAT] = 0;
}

hooks! { impl Hooks<RelicRef> for Vambrace {
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        reset(cx, me);
        Ok(())
    }

    fn modify_block_multiplicative(&self, g: &Game, me: RelicRef, _target: CreatureId, _block: Dec, props: ValueProp, card_source: Option<CardUid>, _play: Option<&CardPlay>) -> Dec {
        if !props.is_card_or_monster_move() {
            return Dec::ONE;
        }
        let Some(card_source) = card_source else { return Dec::ONE };
        if triggering_card(g, me).is_some_and(|c| c != card_source) {
            return Dec::ONE;
        }
        // MP: `if (cardSource.Owner != Owner) return 1m;`
        if g.card(card_source).owner != g.owner(me) {
            return Dec::ONE;
        }
        if g.relic(me).unwrap().state[BLOCK_GAINED_THIS_COMBAT] != 0 {
            return Dec::ONE;
        }
        dec!(2)
    }

    fn after_modifying_block_amount(&self, cx: &mut Cx, me: RelicRef, modified_amount: Dec, card_source: Option<CardUid>, _play: Option<&CardPlay>) -> R {
        if modified_amount <= Dec::ZERO {
            return Ok(());
        }
        let Some(card_source) = card_source else { return Ok(()) };
        cx.relic_mut(me).unwrap().state[TRIGGERING_CARD] = card_source.0 as i32 + 1;
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        if Some(play.card) != triggering_card(cx.g, me) {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[BLOCK_GAINED_THIS_COMBAT] != 0 {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[BLOCK_GAINED_THIS_COMBAT] = 1;
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        reset(cx, me);
        Ok(())
    }
}}

impl RelicBehavior for Vambrace {}
