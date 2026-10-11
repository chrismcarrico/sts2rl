// PORT-STATUS: done
//! `Glam` (enchantment). C# source: `src/MegaCrit.Sts2.Core.Models.Enchantments/Glam.cs`
//
// Hooks overridden in C#: AfterCardPlayed
// Other overrides: EnchantPlayCount
//
// namespace MegaCrit.Sts2.Core.Models.Enchantments;
// public sealed class Glam : EnchantmentModel
// {
//     private const string _timesKey = "Times";
//     private bool _usedThisCombat;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new DynamicVar("Times", 1m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.ReplayDynamic, DynamicVars["Times"]));
//     private bool UsedThisCombat
//     {
//         get
//         {
//             return _usedThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _usedThisCombat = value;
//         }
//     }
//     public override int EnchantPlayCount(int originalPlayCount)
//     {
//         if (UsedThisCombat)
//         {
//             return originalPlayCount;
//         }
//         return originalPlayCount + DynamicVars["Times"].IntValue;
//     }
//     public override Task AfterCardPlayed(PlayerChoiceContext choiceContext, CardPlay cardPlay)
//     {
//         if (UsedThisCombat)
//         {
//             return Task.CompletedTask;
//         }
//         if (cardPlay.Card != Card)
//         {
//             return Task.CompletedTask;
//         }
//         UsedThisCombat = true;
//         Status = EnchantmentStatus.Disabled;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_misc::*;

pub struct Glam;

/// `_usedThisCombat`
const USED_THIS_COMBAT: usize = 0;

hooks! { impl Hooks<CardUid> for Glam {
    fn after_card_played(&self, cx: &mut Cx, me: CardUid, play: &CardPlay) -> R {
        if enchantment(cx.g, me).state[USED_THIS_COMBAT] != 0 {
            return Ok(());
        }
        if play.card != me {
            return Ok(());
        }
        let e = enchantment_mut(cx.g, me);
        e.state[USED_THIS_COMBAT] = 1;
        // `Status = EnchantmentStatus.Disabled`
        e.disabled = true;
        Ok(())
    }
}}

impl EnchantmentBehavior for Glam {
    fn enchant_play_count(&self, g: &Game, card: CardUid, original: i32) -> i32 {
        if enchantment(g, card).state[USED_THIS_COMBAT] != 0 {
            return original;
        }
        original + enchantment_var(EnchantmentId::Glam, Var::Times).trunc_i32()
    }
}
