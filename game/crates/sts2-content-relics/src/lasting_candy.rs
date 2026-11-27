// PORT-STATUS: done
//! `LastingCandy` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LastingCandy.cs`
//
// Hooks overridden in C#: TryModifyCardRewardOptions, AfterCombatEnd
// Other overrides: Rarity, ShowCounter, DisplayAmount, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LastingCandy : RelicModel
// {
//     private bool _isActivating;
//     private int _combatsSeen;
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return CombatsSeen % 2;
//             }
//             return 2;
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
//             InvokeDisplayAmountChanged();
//         }
//     }
//     [SavedProperty]
//     public int CombatsSeen
//     {
//         get
//         {
//             return _combatsSeen;
//         }
//         set
//         {
//             AssertMutable();
//             _combatsSeen = value;
//         }
//     }
//     private bool IsInTriggeringCombat
//     {
//         get
//         {
//             if (CombatsSeen > 0)
//             {
//                 return CombatsSeen % 2 == 0;
//             }
//             return false;
//         }
//     }
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.Players.Any((Player p) =>
//         {
//             if (p != null && p.Character is Ironclad)
//             {
//                 UnlockState unlockState = p.UnlockState;
//                 if (unlockState != null)
//                 {
//                     return unlockState.NumberOfRuns == 0;
//                 }
//             }
//             return false;
//         }))
//         {
//             return false;
//         }
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override bool TryModifyCardRewardOptions(Player player, List<CardCreationResult> options, CardCreationOptions creationOptions)
//     {
//         if (Owner != player)
//         {
//             return false;
//         }
//         if (creationOptions.Source != CardCreationSource.Encounter)
//         {
//             return false;
//         }
//         if (!IsInTriggeringCombat)
//         {
//             return false;
//         }
//         IEnumerable<CardModel> enumerable = from c in creationOptions.GetPossibleCards(player)
//             where c.Type == CardType.Power && options.TrueForAll((CardCreationResult o) => o.originalCard.Id != c.Id)
//             select c;
//         if (!enumerable.Any())
//         {
//             enumerable = from c in creationOptions.GetPossibleCards(player)
//                 where c.Type == CardType.Power
//                 select c;
//         }
//         if (!enumerable.Any())
//         {
//             return false;
//         }
//         CardCreationOptions options2 = new CardCreationOptions(enumerable, CardCreationSource.Other, creationOptions.RarityOdds).WithFlags(CardCreationFlags.NoModifyHooks | CardCreationFlags.NoCardPoolModifications);
//         CardModel cardModel = CardFactory.CreateForReward(Owner, 1, options2).FirstOrDefault()?.Card;
//         if (cardModel != null)
//         {
//             CardCreationResult cardCreationResult = new CardCreationResult(cardModel);
//             cardCreationResult.ModifyCard(cardModel, this);
//             options.Add(cardCreationResult);
//         }
//         return cardModel != null;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         CombatsSeen++;
//         if (IsInTriggeringCombat)
//         {
//             TaskHelper.RunSafely(DoActivateVisuals());
//         }
//         InvokeDisplayAmountChanged();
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


pub struct LastingCandy;

/// `CombatsSeen` (`[SavedProperty]`)
pub const COMBATS_SEEN: usize = 0;
// DROPPED: _isActivating / DoActivateVisuals: only drives the counter animation.

/// `IsInTriggeringCombat`
fn is_in_triggering_combat(g: &Game, me: RelicRef) -> bool {
    let n = g.relic(me).map_or(0, |r| r.state[COMBATS_SEEN]);
    n > 0 && n % 2 == 0
}

hooks! { impl Hooks<RelicRef> for LastingCandy {
    fn try_modify_card_reward_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, cards: &mut Vec<CardUid>, options: &CardCreationOptions, modified: &mut bool) -> R {
        // MP: `if (Owner != player) return false;`
        if cx.owner(me) != player {
            return Ok(());
        }
        if options.source != CardCreationSource::Encounter {
            return Ok(());
        }
        if !is_in_triggering_combat(cx.g, me) {
            return Ok(());
        }
        // `o.originalCard.Id`: the engine's list holds the (possibly modified) cards; a modification
        // never changes a card's id before this non-late hook runs.
        let offered: Vec<CardId> = cards.iter().map(|c| cx.card(*c).id).collect();
        // LAZY: the C# passes this un-materialised query as the custom pool; it is evaluated inside the
        // nested `CreateForReward`, before `options`/`cards` change, so evaluating it here is equivalent.
        // NOTE(core relics-run#2): in C# `creationOptions` is the object `Hook.ModifyCardRewardCreationOptions`
        // already mutated (Dingy Rug's `WithCardPools`), so with Dingy Rug the candidates include colorless
        // Powers; the engine hands this hook the unmodified options.
        // MP: `GetPossibleCards(player)`: the pool follows the player count.
        let possible = options.possible_cards_for(cx.g);
        let mut enumerable: Vec<CardId> = possible.iter().copied().filter(|c| c.def().ty == CardType::Power && !offered.contains(c)).collect();
        if enumerable.is_empty() {
            enumerable = possible.iter().copied().filter(|c| c.def().ty == CardType::Power).collect();
        }
        if enumerable.is_empty() {
            return Ok(());
        }
        // The C# constructor throws (`AssertUniformOddsIfSingleRarityPool`) if every candidate has the
        // same rarity; no character pool has single-rarity Powers, so that cannot happen here.
        let options2 = CardCreationOptions::custom(enumerable, CardCreationSource::Other, options.rarity_odds)
            .with_flags(CardCreationFlags::NO_MODIFY_HOOKS | CardCreationFlags::NO_CARD_POOL_MODIFICATIONS);
        let created = rewards::create_for_reward(cx, cx.owner(me), 1, &options2)?;
        if let Some(&card_model) = created.first() {
            cards.push(card_model);
            *modified = true;
        }
        Ok(())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[COMBATS_SEEN] += 1;
        Ok(())
    }
}}

impl RelicBehavior for LastingCandy {
    fn is_allowed(&self, g: &Game) -> bool {
        // MP-OK: `runState.Players.Any(p => p.Character is Ironclad && p.UnlockState.NumberOfRuns == 0)`
        // never holds: the engine plays with everything unlocked, for every player.
        run::is_before_act3_treasure_chest(g)
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        g.relic(me).map(|r| r.state[COMBATS_SEEN] % 2)
    }
}
