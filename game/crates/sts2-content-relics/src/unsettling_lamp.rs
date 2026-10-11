// PORT-STATUS: stub
//! `UnsettlingLamp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/UnsettlingLamp.cs`
//
// Hooks overridden in C#: BeforeCombatStart, BeforePowerAmountChanged, ModifyPowerAmountGivenMultiplicative, AfterCardPlayed, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class UnsettlingLamp : RelicModel
// {
//     private CardModel? _triggeringCard;
//     private List<PowerModel>? _doubledPowers;
//     private bool _isFinishedTriggering;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     private CardModel? TriggeringCard
//     {
//         get
//         {
//             return _triggeringCard;
//         }
//         set
//         {
//             AssertMutable();
//             _triggeringCard = value;
//         }
//     }
//     private List<PowerModel> DoubledPowers
//     {
//         get
//         {
//             AssertMutable();
//             if (_doubledPowers == null)
//             {
//                 _doubledPowers = new List<PowerModel>();
//             }
//             return _doubledPowers;
//         }
//     }
//     private bool IsFinishedTriggering
//     {
//         get
//         {
//             return _isFinishedTriggering;
//         }
//         set
//         {
//             AssertMutable();
//             _isFinishedTriggering = value;
//         }
//     }
//     public override Task BeforeCombatStart()
//     {
//         TriggeringCard = null;
//         DoubledPowers.Clear();
//         IsFinishedTriggering = false;
//         Status = RelicStatus.Active;
//         return Task.CompletedTask;
//     }
//     public override Task BeforePowerAmountChanged(PowerModel power, decimal amount, Creature target, Creature? applier, CardModel? cardSource)
//     {
//         if (TriggeringCard != null)
//         {
//             return Task.CompletedTask;
//         }
//         if (IsFinishedTriggering)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardSource == null)
//         {
//             return Task.CompletedTask;
//         }
//         if (applier != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (target.Side == Owner.Creature.Side)
//         {
//             return Task.CompletedTask;
//         }
//         if (!power.IsVisible)
//         {
//             return Task.CompletedTask;
//         }
//         if (power.GetTypeForAmount(amount) != PowerType.Debuff)
//         {
//             return Task.CompletedTask;
//         }
//         TriggeringCard = cardSource;
//         DoubledPowers.Add(power);
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyPowerAmountGivenMultiplicative(PowerModel power, Creature giver, decimal amount, Creature? target, CardModel? cardSource)
//     {
//         if (TriggeringCard == null)
//         {
//             return 1m;
//         }
//         if (cardSource != TriggeringCard)
//         {
//             return 1m;
//         }
//         if (IsFinishedTriggering)
//         {
//             return 1m;
//         }
//         if (HasDoubledTemporaryPowerSource(power))
//         {
//             return 1m;
//         }
//         if (power.GetTypeForAmount(amount) != PowerType.Debuff)
//         {
//             return 1m;
//         }
//         return 2m;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card != TriggeringCard)
//         {
//             return Task.CompletedTask;
//         }
//         if (IsFinishedTriggering)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         IsFinishedTriggering = true;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         TriggeringCard = null;
//         DoubledPowers.Clear();
//         IsFinishedTriggering = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     private bool HasDoubledTemporaryPowerSource(PowerModel power)
//     {
//         return DoubledPowers.OfType<ITemporaryPower>().Any((ITemporaryPower p) => p.InternallyAppliedPower.GetType() == power.GetType());
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct UnsettlingLamp;

impl Hooks<RelicRef> for UnsettlingLamp {}

impl RelicBehavior for UnsettlingLamp {
    fn ported(&self) -> bool {
        false
    }
}
