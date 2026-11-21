// PORT-STATUS: done
//! `SlipperyBridge` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SlipperyBridge.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SlipperyBridge : EventModel
// {
//     private const string _randomCardKey = "RandomCard";
//     private const string _hpLossKey = "HpLoss";
//     private const string _overcomeLocKey = "SLIPPERY_BRIDGE.pages.INITIAL.options.OVERCOME";
//     private const int _initialHpLoss = 3;
//     private int _numberOfHoldOns;
//     private CardModel? _randomCardToLose;
//     private HashSet<CardModel>? _skippedRemovals;
//     private int NumberOfHoldOns
//     {
//         get
//         {
//             return _numberOfHoldOns;
//         }
//         set
//         {
//             AssertMutable();
//             _numberOfHoldOns = value;
//         }
//     }
//     private CardModel? RandomCardToLose
//     {
//         get
//         {
//             return _randomCardToLose;
//         }
//         set
//         {
//             AssertMutable();
//             _randomCardToLose = value;
//         }
//     }
//     private HashSet<CardModel>? SkippedRemovals
//     {
//         get
//         {
//             return _skippedRemovals;
//         }
//         set
//         {
//             AssertMutable();
//             _skippedRemovals = value;
//         }
//     }
//     private int CurrentHpLoss => 3 + NumberOfHoldOns;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StringVar("RandomCard"),
//         new DynamicVar("HpLoss", CurrentHpLoss)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         if (runState.TotalFloor > 6)
//         {
//             return runState.Players.All((Player p) => p.Deck.Cards.Any((CardModel c) => c.IsRemovable));
//         }
//         return false;
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         GetNewRandomCard();
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Overcome, "SLIPPERY_BRIDGE.pages.INITIAL.options.OVERCOME", HoverTipFactory.FromCard(RandomCardToLose)),
//             new EventOption(this, HoldOn, "SLIPPERY_BRIDGE.pages.INITIAL.options.HOLD_ON_0").ThatDoesDamage(CurrentHpLoss)
//         });
//     }
//     public override void OnRoomEnter()
//     {
//         NEventRoom.Instance?.VfxContainer?.AddChildSafely(NRainVfx.Create());
//     }
//     private void GetNewRandomCard()
//     {
//         List<CardModel> list;
//         if (RandomCardToLose == null)
//         {
//             list = Owner.Deck.Cards.Where((CardModel c) => c.Rarity != CardRarity.Basic).ToList();
//         }
//         else
//         {
//             if (SkippedRemovals == null)
//             {
//                 HashSet<CardModel> hashSet = (SkippedRemovals = new HashSet<CardModel>());
//             }
//             SkippedRemovals.Add(RandomCardToLose);
//             list = Owner.Deck.Cards.Where((CardModel c) => c.GetType() != RandomCardToLose.GetType()).ToList();
//         }
//         list.RemoveAll((CardModel c) => !c.IsRemovable || (SkippedRemovals?.Contains(c) ?? false));
//         if (list.Count == 0)
//         {
//             list = Owner.Deck.Cards.Where((CardModel c) => c.IsRemovable).ToList();
//         }
//         RandomCardToLose = Rng.NextItem(list);
//         StringVar stringVar = (StringVar)DynamicVars["RandomCard"];
//         stringVar.StringValue = RandomCardToLose.Title;
//     }
//     private async Task Overcome()
//     {
//         await CardPileCmd.RemoveFromDeck(RandomCardToLose);
//         SetEventFinished(L10NLookup("SLIPPERY_BRIDGE.pages.OVERCOME.description"));
//     }
//     private async Task HoldOn()
//     {
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, CurrentHpLoss, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         NumberOfHoldOns++;
//         DynamicVars["HpLoss"].BaseValue = CurrentHpLoss;
//         GetNewRandomCard();
//         string holdOnSuffix = GetHoldOnSuffix(NumberOfHoldOns - 1);
//         string holdOnSuffix2 = GetHoldOnSuffix(NumberOfHoldOns);
//         string textKey = "SLIPPERY_BRIDGE.pages.HOLD_ON_" + holdOnSuffix + ".options.HOLD_ON_" + holdOnSuffix2;
//         SetEventState(L10NLookup("SLIPPERY_BRIDGE.pages.HOLD_ON_" + holdOnSuffix + ".description"), new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, Overcome, "SLIPPERY_BRIDGE.pages.INITIAL.options.OVERCOME", HoverTipFactory.FromCard(RandomCardToLose)),
//             new EventOption(this, HoldOn, textKey).ThatDoesDamage(CurrentHpLoss)
//         }));
//     }
//     private string GetHoldOnSuffix(int holdOnNumber)
//     {
//         if (holdOnNumber >= 7)
//         {
//             return "LOOP";
//         }
//         return holdOnNumber.ToString();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct SlipperyBridge;

// DROPPED: `OnRoomEnter` (rain VFX).
//
// The instance fields (`_numberOfHoldOns`, `_randomCardToLose`, `_skippedRemovals`) are locals of
// `run`: the whole function replays from the event's start whenever a choice is answered.

/// `_initialHpLoss`
const INITIAL_HP_LOSS: i32 = 3;

/// `CurrentHpLoss`
fn current_hp_loss(number_of_hold_ons: i32) -> i32 {
    INITIAL_HP_LOSS + number_of_hold_ons
}

/// `GetNewRandomCard()`
fn get_new_random_card(cx: &mut Cx, random_card_to_lose: &mut Option<CardUid>, skipped_removals: &mut Vec<CardUid>) {
    let me = event::owner(cx.g);
    let deck: Vec<CardUid> = cx.player(me).deck.clone();
    let mut list: Vec<CardUid> = match *random_card_to_lose {
        None => deck.iter().copied().filter(|c| cx.card(*c).rarity() != CardRarity::Basic).collect(),
        Some(prev) => {
            // HashSet.Add
            if !skipped_removals.contains(&prev) {
                skipped_removals.push(prev);
            }
            let prev_id = cx.card(prev).id;
            deck.iter().copied().filter(|c| cx.card(*c).id != prev_id).collect()
        }
    };
    list.retain(|c| !(!card::is_removable(cx.g, *c) || skipped_removals.contains(c)));
    if list.is_empty() {
        list = deck.iter().copied().filter(|c| card::is_removable(cx.g, *c)).collect();
    }
    *random_card_to_lose = event::with_rng(cx, |r| r.next_item(&list));
    // `RandomCardToLose.Title` throws on null in the C#.
    assert!(random_card_to_lose.is_some(), "SlipperyBridge: no removable card");
    // `((StringVar)DynamicVars["RandomCard"]).StringValue = RandomCardToLose.Title` (display only).
    // `CardModel.Title`: the title, plus `+` (or `+<level>` when `MaxUpgradeLevel > 1`) once upgraded.
    if let Some(c) = *random_card_to_lose {
        let ci = cx.card(c);
        let title = if !ci.is_upgraded() {
            ci.id.title().to_string()
        } else if ci.def().max_upgrade > 1 {
            format!("{}+{}", ci.id.title(), ci.upgrade)
        } else {
            format!("{}+", ci.id.title())
        };
        event::set_str_var(cx.g, "RandomCard", title);
    }
}

/// `GetHoldOnSuffix(holdOnNumber)`
fn get_hold_on_suffix(hold_on_number: i32) -> String {
    if hold_on_number >= 7 {
        return "LOOP".to_string();
    }
    hold_on_number.to_string()
}

impl EventBehavior for SlipperyBridge {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_var(cx.g, "HpLoss", Dec::from_i32(current_hp_loss(0)));
        Ok(())
    }

    fn is_allowed(&self, g: &Game) -> bool {
        if run::total_floor_of(g) > 6 {
            // MP: `runState.Players.All(p => p.Deck.Cards.Any(c => c.IsRemovable))`
            return g.player_ids().all(|p| g.player(p).deck.iter().any(|c| card::is_removable(g, *c)));
        }
        false
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let mut number_of_hold_ons = 0;
        let mut random_card_to_lose: Option<CardUid> = None;
        let mut skipped_removals: Vec<CardUid> = Vec::new();
        // GenerateInitialOptions
        get_new_random_card(cx, &mut random_card_to_lose, &mut skipped_removals);
        let mut page = "SLIPPERY_BRIDGE.pages.INITIAL.description".to_string();
        let mut hold_on_key = "SLIPPERY_BRIDGE.pages.INITIAL.options.HOLD_ON_0".to_string();
        loop {
            let options = [EventOption::new("SLIPPERY_BRIDGE.pages.INITIAL.options.OVERCOME"), EventOption::new(hold_on_key.clone())];
            if event::choose_option(cx, me, &page, &options)? == 0 {
                // Overcome
                let card = random_card_to_lose.expect("RandomCardToLose");
                CardPileCmd::remove_from_deck(cx, &[card])?;
                return event::finish(cx, "SLIPPERY_BRIDGE.pages.OVERCOME.description");
            }
            // HoldOn
            hp_loss(cx, Dec::from_i32(current_hp_loss(number_of_hold_ons)))?;
            number_of_hold_ons += 1;
            event::set_var(cx.g, "HpLoss", Dec::from_i32(current_hp_loss(number_of_hold_ons)));
            get_new_random_card(cx, &mut random_card_to_lose, &mut skipped_removals);
            let hold_on_suffix = get_hold_on_suffix(number_of_hold_ons - 1);
            let hold_on_suffix2 = get_hold_on_suffix(number_of_hold_ons);
            hold_on_key = format!("SLIPPERY_BRIDGE.pages.HOLD_ON_{hold_on_suffix}.options.HOLD_ON_{hold_on_suffix2}");
            page = format!("SLIPPERY_BRIDGE.pages.HOLD_ON_{hold_on_suffix}.description");
            // The run is over once the damage has killed the player: no further page is shown.
            if cx.is_dead(me.creature()) {
                return Ok(());
            }
        }
    }
}
