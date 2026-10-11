// PORT-STATUS: stub
//! `Hexed` (affliction). C# source: `src/MegaCrit.Sts2.Core.Models.Afflictions/Hexed.cs`
//
// Hooks overridden in C#: AfterCardEnteredCombat
//
// namespace MegaCrit.Sts2.Core.Models.Afflictions;
// public sealed class Hexed : AfflictionModel
// {
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromKeyword(CardKeyword.Ethereal));
//     public override Task AfterCardEnteredCombat(CardModel card)
//     {
//         if (card != Card)
//         {
//             return Task.CompletedTask;
//         }
//         if (card.Owner.Creature.HasPower<HexPower>())
//         {
//             return Task.CompletedTask;
//         }
//         CardCmd.ClearAffliction(Card);
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Hexed;

impl Hooks<CardUid> for Hexed {}

impl AfflictionBehavior for Hexed {
    fn ported(&self) -> bool {
        false
    }
}
