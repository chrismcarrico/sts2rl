// PORT-STATUS: stub
//! `PhantomBladesPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PhantomBladesPower.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat, ModifyDamageAdditive
// Other overrides: Type, StackType, AfterApplied
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PhantomBladesPower : PowerModel
// {
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Counter;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromCard<Shiv>(),
//         HoverTipFactory.FromKeyword(CardKeyword.Retain)
//     });
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (!card.Tags.Contains(CardTag.Shiv))
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Owner != Owner.Player)
//         {
//             return Task.CompletedTask;
//         }
//         CardCmd.ApplyKeyword(card, CardKeyword.Retain);
//         return Task.CompletedTask;
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         foreach (CardModel item in Owner.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.Tags.Contains(CardTag.Shiv)))
//         {
//             CardCmd.ApplyKeyword(item, CardKeyword.Retain);
//         }
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyDamageAdditive(Creature? target, decimal amount, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!props.IsPoweredAttack())
//         {
//             return 0m;
//         }
//         if (cardSource == null || !cardSource.Tags.Contains(CardTag.Shiv))
//         {
//             return 0m;
//         }
//         if (dealer != Owner)
//         {
//             return 0m;
//         }
//         int num = CombatManager.Instance.History.CardPlaysFinished.Count((CardPlayFinishedEntry e) => e.HappenedThisTurn(CombatState) && e.CardPlay.Card.Tags.Contains(CardTag.Shiv) && e.CardPlay.Card.Owner.Creature == Owner);
//         if (num > 0)
//         {
//             return 0m;
//         }
//         return Amount;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhantomBladesPower;

impl Hooks<PowerRef> for PhantomBladesPower {}

impl PowerBehavior for PhantomBladesPower {
    fn ported(&self) -> bool {
        false
    }
}
