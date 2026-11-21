// PORT-STATUS: done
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

hooks! { impl Hooks<CardUid> for Hexed {
    fn after_card_entered_combat(&self, cx: &mut Cx, me: CardUid, card: CardUid) -> R {
        if card != me {
            return Ok(());
        }
        if cx.has_power(cx.owner_creature(me), PowerId::HexPower) {
            return Ok(());
        }
        CardCmd::clear_affliction(cx.g, me);
        Ok(())
    }
}}

impl AfflictionBehavior for Hexed {}
