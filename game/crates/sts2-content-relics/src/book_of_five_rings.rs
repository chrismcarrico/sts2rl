// PORT-STATUS: done
//! `BookOfFiveRings` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BookOfFiveRings.cs`
//
// Hooks overridden in C#: AfterCardChangedPiles
// Other overrides: Rarity, ShowCounter, DisplayAmount, IsAllowed
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BookOfFiveRings : RelicModel
// {
//     private bool _isActivating;
//     private int _cardsAdded;
//     public override RelicRarity Rarity => RelicRarity.Common;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return CardsAddedSinceLastTrigger;
//             }
//             return DynamicVars.Cards.IntValue;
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
//     public int CardsAdded
//     {
//         get
//         {
//             return _cardsAdded;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsAdded = value;
//             InvokeDisplayAmountChanged();
//         }
//     }
//     private int CardsAddedSinceLastTrigger => CardsAdded % DynamicVars.Cards.IntValue;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(5),
//         new HealVar(20m)
//     });
//     public override bool IsAllowed(IRunState runState)
//     {
//         return RelicModel.IsBeforeAct3TreasureChest(runState);
//     }
//     public override async Task AfterCardChangedPiles(CardModel card, PileType oldPileType, AbstractModel? clonedBy)
//     {
//         if (Owner.Creature.IsDead || card.Owner != Owner)
//         {
//             return;
//         }
//         CardPile? pile = card.Pile;
//         if (pile != null && pile.Type == PileType.Deck)
//         {
//             CardsAdded++;
//             if (CardsAddedSinceLastTrigger == 0)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CreatureCmd.Heal(Owner.Creature, DynamicVars.Heal.BaseValue);
//             }
//         }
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

pub struct BookOfFiveRings;

/// `CardsAdded` (`[SavedProperty]`)
const CARDS_ADDED: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals`: flash and counter animation only.

hooks! { impl Hooks<RelicRef> for BookOfFiveRings {
    fn after_card_changed_piles(&self, cx: &mut Cx, me: RelicRef, card: CardUid, _old_pile: PileType, _cloned_by: Option<ModelRef>) -> R {
        // MP: `if (Owner.Creature.IsDead || card.Owner != Owner) return;`
        if cx.is_dead(cx.owner_creature(me)) || cx.card(card).owner != cx.owner(me) {
            return Ok(());
        }
        if cx.card(card).pile == PileType::Deck {
            cx.relic_mut(me).unwrap().state[CARDS_ADDED] += 1;
            let cards = cx.relic_var(RelicId::BookOfFiveRings, Var::Cards).trunc_i32();
            if cx.relic(me).unwrap().state[CARDS_ADDED] % cards == 0 {
                let heal = cx.relic_var(RelicId::BookOfFiveRings, Var::Heal);
                CreatureCmd::heal(cx, cx.owner_creature(me), heal)?;
            }
        }
        Ok(())
    }
}}

impl RelicBehavior for BookOfFiveRings {
    fn is_allowed(&self, g: &Game) -> bool {
        // `RelicModel.IsBeforeAct3TreasureChest(runState)`: `TotalFloor < 41` in single player.
        let total_floor = if g.in_run() { run::total_floor_of(g) } else { g.total_floor };
        total_floor < 41
    }

    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        // `CardsAddedSinceLastTrigger` (the `IsActivating` branch is an animation window).
        Some(g.relic(me).unwrap().state[CARDS_ADDED] % g.relic_var(RelicId::BookOfFiveRings, Var::Cards).trunc_i32())
    }
}
