// PORT-STATUS: done
//! `LavaLamp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LavaLamp.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterDamageReceived, TryModifyCardRewardOptionsLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LavaLamp : RelicModel
// {
//     private bool _tookDamageThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     [SavedProperty]
//     public bool TookDamageThisCombat
//     {
//         get
//         {
//             return _tookDamageThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _tookDamageThisCombat = value;
//         }
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         TookDamageThisCombat = false;
//         return Task.CompletedTask;
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!(Owner.RunState.CurrentRoom is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         if (target != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (result.UnblockedDamage <= 0)
//         {
//             return Task.CompletedTask;
//         }
//         if (props.HasFlag(ValueProp.Unblockable))
//         {
//             return Task.CompletedTask;
//         }
//         TookDamageThisCombat = true;
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (!(Owner.RunState.CurrentRoom is CombatRoom))
//         {
//             return false;
//         }
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (TookDamageThisCombat)
//         {
//             return false;
//         }
//         foreach (CardCreationResult cardReward in cardRewards)
//         {
//             CardModel card = cardReward.Card;
//             if (card.IsUpgradable)
//             {
//                 CardModel card2 = Owner.RunState.CloneCard(card);
//                 CardCmd.Upgrade(card2);
//                 cardReward.ModifyCard(card2, this);
//             }
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_relics_run as helpers;

pub struct LavaLamp;

/// `TookDamageThisCombat` (`[SavedProperty]`)
pub const TOOK_DAMAGE_THIS_COMBAT: usize = 0;

hooks! { impl Hooks<RelicRef> for LavaLamp {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[TOOK_DAMAGE_THIS_COMBAT] = 0;
        Ok(())
    }
    fn after_damage_received(&self, cx: &mut Cx, me: RelicRef, target: CreatureId, result: &DamageResult, props: ValueProp, _dealer: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if !helpers::current_room_is_combat(cx.g) {
            return Ok(());
        }
        if target != cx.owner_creature(me) {
            return Ok(());
        }
        if result.unblocked_damage <= 0 {
            return Ok(());
        }
        if props.contains(ValueProp::UNBLOCKABLE) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[TOOK_DAMAGE_THIS_COMBAT] = 1;
        Ok(())
    }
    fn try_modify_card_reward_options_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, _options: &CardCreationOptions, modified: &mut bool) -> R {
        if !helpers::current_room_is_combat(cx.g) {
            return Ok(());
        }
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[TOOK_DAMAGE_THIS_COMBAT] != 0 {
            return Ok(());
        }
        for i in 0..cards.len() {
            if cx.card(cards[i]).is_upgradable() {
                helpers::replace_with_upgraded_clone(cx.g, cards, i);
            }
        }
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for LavaLamp {}
