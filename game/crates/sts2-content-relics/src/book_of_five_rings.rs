// PORT-STATUS: stub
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

impl Hooks<RelicRef> for BookOfFiveRings {}

impl RelicBehavior for BookOfFiveRings {
    fn ported(&self) -> bool {
        false
    }
}
