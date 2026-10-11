// PORT-STATUS: stub
//! `SerpentFormPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/SerpentFormPower.cs`
//
// Hooks overridden in C#: BeforeCardPlayed, AfterCardPlayed
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class SerpentFormPower : PowerModel
// {
//     private class Data
//     {
//         public readonly Dictionary<CardModel, int> amountsForPlayedCards = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task BeforeCardPlayed(CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         GetInternalData<Data>().amountsForPlayedCards.Add(cardPlay.Card, Amount);
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (cardPlay.Card.Owner == Owner.Player && GetInternalData<Data>().amountsForPlayedCards.Remove(cardPlay.Card, out var damage) && damage > 0)
//         {
//             await Cmd.CustomScaledWait(0.1f, 0.2f);
//             Creature creature = Owner.Player.RunState.Rng.CombatTargets.NextItem(Owner.CombatState.HittableEnemies);
//             if (creature != null)
//             {
//                 VfxCmd.PlayOnCreatureCenter(creature, "vfx/vfx_attack_blunt");
//                 await CreatureCmd.Damage(choiceContext, creature, damage, ValueProp.Unpowered, Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SerpentFormPower;

impl Hooks<PowerRef> for SerpentFormPower {}

impl PowerBehavior for SerpentFormPower {
    fn ported(&self) -> bool {
        false
    }
}
