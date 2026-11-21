// PORT-STATUS: done
//! `PenNib` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PenNib.cs`
//
// Hooks overridden in C#: ModifyDamageMultiplicative, BeforeCardPlayed, AfterCardPlayed
// Other overrides: Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PenNib : RelicModel
// {
//     private const int _attacksThreshold = 10;
//     private bool _isActivating;
//     private int _attacksPlayed;
//     private CardModel? _attackToDouble;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return AttacksPlayed % 10;
//             }
//             return 10;
//         }
//     }
//     private bool IsActivating
//     {
//         get
//         {
//             return _isActivating;
//         }
//         set
//         {
//             AssertMutable();
//             _isActivating = value;
//             UpdateDisplay();
//         }
//     }
//     [SavedProperty]
//     public int AttacksPlayed
//     {
//         get
//         {
//             return _attacksPlayed;
//         }
//         private set
//         {
//             AssertMutable();
//             _attacksPlayed = value % 10;
//             UpdateDisplay();
//         }
//     }
//     private CardModel? AttackToDouble
//     {
//         get
//         {
//             return _attackToDouble;
//         }
//         set
//         {
//             AssertMutable();
//             _attackToDouble = value;
//         }
//     }
//     private void UpdateDisplay()
//     {
//         if (IsActivating)
//         {
//             Status = RelicStatus.Normal;
//         }
//         else
//         {
//             Status = ((AttacksPlayed == 9) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public void NotifyAttackPlayed()
//     {
//         AttacksPlayed++;
//         if (AttacksPlayed == 0)
//         {
//             TaskHelper.RunSafely(DoActivateVisuals());
//         }
//     }
//     public override decimal ModifyDamageMultiplicative(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 1m;
//         }
//         if (cardSource == null)
//         {
//             return 1m;
//         }
//         if (dealer != Owner.Creature && dealer != Owner.Osty)
//         {
//             return 1m;
//         }
//         if (AttackToDouble == null)
//         {
//             CardPile? pile = cardSource.Pile;
//             if ((pile == null || pile.Type != PileType.Play) && AttacksPlayed == 9)
//             {
//                 return 2m;
//             }
//             return 1m;
//         }
//         if (cardSource == AttackToDouble)
//         {
//             return 2m;
//         }
//         return 1m;
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Type != CardType.Attack)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card.Owner != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         NotifyAttackPlayed();
//         if (AttacksPlayed == 0)
//         {
//             AttackToDouble = cardPlay.Card;
//         }
//         return Task.CompletedTask;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (AttackToDouble == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card != AttackToDouble)
//         {
//             return Task.CompletedTask;
//         }
//         AttackToDouble = null;
//         return Task.CompletedTask;
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PenNib;

/// `_attacksThreshold`
const ATTACKS_THRESHOLD: i32 = 10;
/// `AttacksPlayed` (`[SavedProperty]`; the setter stores `value % 10`)
pub const ATTACKS_PLAYED: usize = 0;
/// `_attackToDouble`: the card's uid + 1, 0 for null, `STALE` for a card of a finished combat.
const ATTACK_TO_DOUBLE: usize = 1;
/// C# keeps a reference to the combat card. If the doubled attack ends the combat, `AfterCardPlayed`
/// is not dispatched and the reference stays non-null but can never equal a later card. Card uids
/// are reused here, so `after_combat_end` turns a leftover reference into this sentinel.
const STALE: i32 = -1;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: flash and status only.

/// `AttackToDouble`: `None` for null, `Some(None)` for a stale reference, `Some(Some(card))` otherwise.
fn attack_to_double(g: &Game, me: RelicRef) -> Option<Option<CardUid>> {
    match g.relic(me).unwrap().state[ATTACK_TO_DOUBLE] {
        0 => None,
        STALE => Some(None),
        n => Some(Some(CardUid((n - 1) as u32))),
    }
}

hooks! { impl Hooks<RelicRef> for PenNib {
    fn modify_damage_multiplicative(&self, g: &Game, me: RelicRef, _target: Option<CreatureId>, _amount: Dec, props: ValueProp, dealer: Option<CreatureId>, card_source: Option<CardUid>) -> Dec {
        if !props.is_powered_attack() {
            return Dec::ONE;
        }
        let Some(card_source) = card_source else { return Dec::ONE };
        // Literal: with no dealer and no Osty, `null != Owner.Osty` is false and the check passes.
        if dealer != Some(g.owner_creature(me)) && dealer != g.osty_of(g.owner(me)) {
            return Dec::ONE;
        }
        match attack_to_double(g, me) {
            None => {
                if g.card(card_source).pile != PileType::Play && g.relic(me).unwrap().state[ATTACKS_PLAYED] == ATTACKS_THRESHOLD - 1 {
                    return dec!(2);
                }
                Dec::ONE
            }
            Some(c) => {
                if Some(card_source) == c {
                    return dec!(2);
                }
                Dec::ONE
            }
        }
    }

    fn before_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        if cx.card(play.card).ty() != CardType::Attack {
            return Ok(());
        }
        // MP: `if (cardPlay.Card.Owner != Owner) return;`
        if cx.card(play.card).owner != cx.owner(me) {
            return Ok(());
        }
        // `NotifyAttackPlayed()`
        let r = cx.relic_mut(me).unwrap();
        r.state[ATTACKS_PLAYED] = (r.state[ATTACKS_PLAYED] + 1) % ATTACKS_THRESHOLD;
        if r.state[ATTACKS_PLAYED] == 0 {
            r.state[ATTACK_TO_DOUBLE] = play.card.0 as i32 + 1;
        }
        Ok(())
    }

    fn after_card_played(&self, cx: &mut Cx, me: RelicRef, play: &CardPlay) -> R {
        let Some(c) = attack_to_double(cx.g, me) else { return Ok(()) };
        if Some(play.card) != c {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[ATTACK_TO_DOUBLE] = 0;
        Ok(())
    }

    // Not a C# override: see `STALE`.
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        let r = cx.relic_mut(me).unwrap();
        if r.state[ATTACK_TO_DOUBLE] != 0 {
            r.state[ATTACK_TO_DOUBLE] = STALE;
        }
        Ok(())
    }
}}

impl RelicBehavior for PenNib {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[ATTACKS_PLAYED] % ATTACKS_THRESHOLD)
    }
}
