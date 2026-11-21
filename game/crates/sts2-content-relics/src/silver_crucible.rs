// PORT-STATUS: done
//! `SilverCrucible` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SilverCrucible.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptionsLate, AfterModifyingCardRewardOptions, AfterRoomEntered, ShouldGenerateTreasure
// Other overrides: Rarity, IsUsedUp, ShowCounter, DisplayAmount, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SilverCrucible : RelicModel
// {
//     private int _timesUsed;
//     private int _treasureRoomsEntered;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool IsUsedUp
//     {
//         get
//         {
//             if (TimesUsed >= DynamicVars.Cards.IntValue)
//             {
//                 return TreasureRoomsEntered > 0;
//             }
//             return false;
//         }
//     }
//     public override bool ShowCounter
//     {
//         get
//         {
//             if (DynamicVars.Cards.IntValue > 0)
//             {
//                 return TimesUsed < DynamicVars.Cards.IntValue;
//             }
//             return false;
//         }
//     }
//     public override int DisplayAmount => DynamicVars.Cards.IntValue - TimesUsed;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(3));
//     [SavedProperty]
//     public int TimesUsed
//     {
//         get
//         {
//             return _timesUsed;
//         }
//         set
//         {
//             AssertMutable();
//             _timesUsed = value;
//             InvokeDisplayAmountChanged();
//             CheckIfUsedUp();
//         }
//     }
//     [SavedProperty]
//     public int TreasureRoomsEntered
//     {
//         get
//         {
//             return _treasureRoomsEntered;
//         }
//         set
//         {
//             AssertMutable();
//             _treasureRoomsEntered = value;
//             CheckIfUsedUp();
//         }
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         return runState.Players.Count == 1;
//     }
//     private void CheckIfUsedUp()
//     {
//         if (IsUsedUp)
//         {
//             Status = RelicStatus.Disabled;
//         }
//     }
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (TimesUsed >= DynamicVars.Cards.IntValue)
//         {
//             return false;
//         }
//         if (!options.Flags.HasFlag(CardCreationFlags.IsCardReward))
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
//     public override Task AfterModifyingCardRewardOptions()
//     {
//         if (TimesUsed >= DynamicVars.Cards.IntValue)
//         {
//             return Task.CompletedTask;
//         }
//         TimesUsed++;
//         return Task.CompletedTask;
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is TreasureRoom)
//         {
//             TreasureRoomsEntered++;
//         }
//         return Task.CompletedTask;
//     }
//     public override bool ShouldGenerateTreasure(Player player)
//     {
//         if (player != Owner)
//         {
//             return true;
//         }
//         return TreasureRoomsEntered > 1;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SilverCrucible;

/// `TimesUsed` (`[SavedProperty]`)
const TIMES_USED: usize = 0;
/// `TreasureRoomsEntered` (`[SavedProperty]`)
const TREASURE_ROOMS_ENTERED: usize = 1;

fn cards_var(g: &Game) -> i32 {
    g.relic_var(RelicId::SilverCrucible, Var::Cards).trunc_i32()
}

hooks! { impl Hooks<RelicRef> for SilverCrucible {
    fn try_modify_card_reward_options_late(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, options: &CardCreationOptions, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        if cx.relic(me).unwrap().state[TIMES_USED] >= cards_var(cx.g) {
            return Ok(());
        }
        if !options.flags.contains(CardCreationFlags::IS_CARD_REWARD) {
            return Ok(());
        }
        for card_reward in cards.iter_mut() {
            let card = *card_reward;
            if cx.card(card).is_upgradable() {
                let card2 = run::clone_card(cx.g, card);
                CardCmd::upgrade(cx.g, card2);
                // `cardReward.ModifyCard(card2, this)`
                *card_reward = card2;
            }
        }
        *modified = true;
        Ok(())
    }
    fn after_modifying_card_reward_options(&self, cx: &mut Cx, me: RelicRef) -> R {
        if cx.relic(me).unwrap().state[TIMES_USED] >= cards_var(cx.g) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[TIMES_USED] += 1;
        Ok(())
    }
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if room.room_type == RoomType::Treasure {
            cx.relic_mut(me).unwrap().state[TREASURE_ROOMS_ENTERED] += 1;
        }
        Ok(())
    }
    fn should_generate_treasure(&self, g: &Game, me: RelicRef, player: PlayerId) -> bool {
        // MP: `if (player != Owner) return true;`
        if player != g.owner(me) {
            return true;
        }
        g.relic(me).unwrap().state[TREASURE_ROOMS_ENTERED] > 1
    }
}}

impl RelicBehavior for SilverCrucible {
    /// `runState.Players.Count == 1`
    fn is_allowed(&self, g: &Game) -> bool {
        // MP: `return runState.Players.Count == 1;`
        g.players.len() == 1
    }
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        let st = g.relic(me).unwrap().state;
        if st[TIMES_USED] >= cards_var(g) {
            return st[TREASURE_ROOMS_ENTERED] > 0;
        }
        false
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        let used = g.relic(me).unwrap().state[TIMES_USED];
        if cards_var(g) > 0 && used < cards_var(g) {
            return Some(cards_var(g) - used);
        }
        None
    }
}
