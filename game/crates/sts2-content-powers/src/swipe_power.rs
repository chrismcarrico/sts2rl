// PORT-STATUS: stub
//! `SwipePower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SwipePower.cs`
//
// Hooks overridden in C#: BeforeDeath
// Other overrides: Type, StackType, InstanceType
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SwipePower : PowerModel
// {
//     private CardModel? _stolenCard;
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     public override PowerInstanceType InstanceType => PowerInstanceType.Instanced;
//     public CardModel? StolenCard
//     {
//         get
//         {
//             return _stolenCard;
//         }
//         set
//         {
//             AssertMutable();
//             _stolenCard = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips
//     {
//         get
//         {
//             if (StolenCard == null)
//             {
//                 return Array.Empty<IHoverTip>();
//             }
//             return new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromCard(StolenCard));
//         }
//     }
//     public override Task BeforeDeath(Creature target)
//     {
//         if (Owner != target)
//         {
//             return Task.CompletedTask;
//         }
//         if (StolenCard?.DeckVersion == null)
//         {
//             return Task.CompletedTask;
//         }
//         IRunState runState = CombatState.RunState;
//         runState.AddCard(StolenCard.DeckVersion, Target.Player);
//         SpecialCardReward specialCardReward = new SpecialCardReward(StolenCard.DeckVersion, Target.Player);
//         specialCardReward.SetCustomDescriptionEncounterSource(ModelDb.Encounter<ThievingHopperWeak>().Id);
//         ((CombatRoom)runState.CurrentRoom).AddExtraReward(Target.Player, specialCardReward);
//         runState.CurrentMapPointHistoryEntry?.GetEntry(Target.Player.NetId).MarkLootReturned();
//         return Task.CompletedTask;
//     }
//     public async Task Steal(CardModel card)
//     {
//         Target = card.Owner.Creature;
//         StolenCard = card;
//         if (card.DeckVersion != null)
//         {
//             await CardPileCmd.RemoveFromDeck(card.DeckVersion, showPreview: false);
//             card.Owner.RunState.CurrentMapPointHistoryEntry?.GetEntry(card.Owner.NetId).MarkLootStolen();
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SwipePower;

impl Hooks<PowerRef> for SwipePower {}

impl PowerBehavior for SwipePower {
    fn ported(&self) -> bool {
        false
    }
}
