// PORT-STATUS: stub
//! `VitalSparkPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/VitalSparkPower.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterCardEnteredCombat, AfterCardPlayed, AfterPowerAmountChanged
// Other overrides: Type, StackType, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class VitalSparkPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new StringVar("AfflictionTitle", ModelDb.Affliction<Tainted>().Title.GetFormattedText()));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => HoverTipFactory.FromAffliction<Tainted>(Amount);
//     public override async Task BeforeCombatStart()
//     {
//         foreach (Creature item in Owner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Type == CardType.Skill);
//             foreach (CardModel item2 in enumerable)
//             {
//                 await CardCmd.Afflict<Tainted>(item2, Amount);
//             }
//         }
//     }
//     public override async Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card.Affliction == null && card.Type == CardType.Skill)
//         {
//             await CardCmd.Afflict<Tainted>(card, Amount);
//         }
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Affliction is Tainted)
//         {
//             Flash();
//             await PowerCmd.Apply<TaintedPower>(choiceContext, cardPlay.Card.Owner.Creature, Amount, null, null);
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         if (oldOwner.CombatState == null)
//         {
//             return Task.CompletedTask;
//         }
//         foreach (Creature item in oldOwner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Affliction is Tainted);
//             foreach (CardModel item2 in enumerable)
//             {
//                 CardCmd.ClearAffliction(item2);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     public override Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (power != this)
//         {
//             return Task.CompletedTask;
//         }
//         foreach (Creature item in Owner.CombatState.Allies.ToList())
//         {
//             if (!item.IsPlayer)
//             {
//                 continue;
//             }
//             IEnumerable<CardModel> enumerable = item.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Affliction is Tainted);
//             foreach (CardModel item2 in enumerable)
//             {
//                 item2.Affliction.Amount = Amount;
//             }
//         }
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct VitalSparkPower;

impl Hooks<PowerRef> for VitalSparkPower {}

impl PowerBehavior for VitalSparkPower {
    fn ported(&self) -> bool {
        false
    }
}
