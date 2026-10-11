// PORT-STATUS: stub
//! `JossPaper` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/JossPaper.cs`
//
// Hooks overridden in C#: AfterCardExhausted, AfterSideTurnEnd, AfterCombatEnd
// Other overrides: FlashSfx, Rarity, ShowCounter, DisplayAmount
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class JossPaper : RelicModel
// {
//     private const string _exhaustAmountKey = "ExhaustAmount";
//     private bool _isActivating;
//     private int _cardsExhausted;
//     private int _etherealCount;
//     public override string FlashSfx => "event:/sfx/ui/relic_activate_draw";
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return CardsExhausted;
//             }
//             return DynamicVars["ExhaustAmount"].IntValue;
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
//     [SavedProperty(SerializationCondition.SaveIfNotTypeDefault)]
//     public int CardsExhausted
//     {
//         get
//         {
//             return _cardsExhausted;
//         }
//         set
//         {
//             AssertMutable();
//             _cardsExhausted = value;
//             Status = (((decimal)_cardsExhausted == DynamicVars["ExhaustAmount"].BaseValue - 1m) ? RelicStatus.Active : RelicStatus.Normal);
//             InvokeDisplayAmountChanged();
//         }
//     }
//     private int EtherealCount
//     {
//         get
//         {
//             return _etherealCount;
//         }
//         set
//         {
//             AssertMutable();
//             _etherealCount = value;
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Exhaust));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("ExhaustAmount", 5m),
//         new CardsVar(1)
//     });
//     public override async Task AfterCardExhausted(PlayerChoiceContext choiceContext, CardModel card, bool causedByEthereal)
//     {
//         if (card.Owner == Owner)
//         {
//             if (causedByEthereal)
//             {
//                 EtherealCount++;
//                 return;
//             }
//             CardsExhausted++;
//             await DrawIfThresholdMet(choiceContext);
//         }
//     }
//     public override async Task AfterSideTurnEnd(PlayerChoiceContext choiceContext, CombatSide side, IEnumerable<Creature> participants)
//     {
//         if (participants.Contains(Owner.Creature))
//         {
//             CardsExhausted += EtherealCount;
//             EtherealCount = 0;
//             await DrawIfThresholdMet(choiceContext);
//         }
//     }
//     private async Task DrawIfThresholdMet(PlayerChoiceContext choiceContext)
//     {
//         if (!((decimal)CardsExhausted < DynamicVars["ExhaustAmount"].BaseValue))
//         {
//             TaskHelper.RunSafely(DoActivateVisuals());
//             await CardPileCmd.Draw(choiceContext, (int)((decimal)CardsExhausted / DynamicVars["ExhaustAmount"].BaseValue), Owner);
//             CardsExhausted %= DynamicVars["ExhaustAmount"].IntValue;
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         EtherealCount = 0;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct JossPaper;

impl Hooks<RelicRef> for JossPaper {}

impl RelicBehavior for JossPaper {
    fn ported(&self) -> bool {
        false
    }
}
