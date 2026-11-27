// PORT-STATUS: done
//! `SunkenStatue` (event). C# source: `src/MegaCrit.Sts2.Core.Models.Events/SunkenStatue.cs`
//
//
// namespace MegaCrit.Sts2.Core.Models.Events;
// public sealed class SunkenStatue : EventModel
// {
//     private const string _relicKey = "Relic";
//     private const string _hpLossKey = "HpLoss";
//     private const int _goldVariance = 10;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[3]
//     {
//         new StringVar("Relic", ModelDb.Relic<SwordOfStone>().Title.GetFormattedText()),
//         new GoldVar(111),
//         new DynamicVar("HpLoss", 7m)
//     });
//     public override void CalculateVars()
//     {
//         DynamicVars.Gold.BaseValue += (decimal)Rng.NextInt(-10, 11);
//     }
//     protected override IReadOnlyList<EventOption> GenerateInitialOptions()
//     {
//         return new _003C_003Ez__ReadOnlyArray<EventOption>(new EventOption[2]
//         {
//             new EventOption(this, GrabSword, "SUNKEN_STATUE.pages.INITIAL.options.GRAB_SWORD", HoverTipFactory.FromRelic<SwordOfStone>()),
//             new EventOption(this, DiveIntoWater, "SUNKEN_STATUE.pages.INITIAL.options.DIVE_INTO_WATER").ThatDoesDamage(DynamicVars["HpLoss"].BaseValue)
//         });
//     }
//     private async Task GrabSword()
//     {
//         await RelicCmd.Obtain<SwordOfStone>(Owner);
//         SetEventFinished(L10NLookup("SUNKEN_STATUE.pages.GRAB_SWORD.description"));
//     }
//     private async Task DiveIntoWater()
//     {
//         await PlayerCmd.GainGold(DynamicVars.Gold.BaseValue, Owner);
//         await CreatureCmd.Damage(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars["HpLoss"].BaseValue, ValueProp.Unblockable | ValueProp.Unpowered, null, null);
//         SetEventFinished(L10NLookup("SUNKEN_STATUE.pages.DIVE_INTO_WATER.description"));
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

use crate::helpers_events_b::hp_loss;

pub struct SunkenStatue;

/// `_goldVariance`
const GOLD_VARIANCE: i32 = 10;

impl EventBehavior for SunkenStatue {
    fn calculate_vars(&self, cx: &mut Cx) -> R {
        event::set_str_var(cx.g, "Relic", RelicId::SwordOfStone.title());
        event::set_var(cx.g, "Gold", dec!(111));
        event::set_var(cx.g, "HpLoss", dec!(7));
        // CalculateVars
        let d = event::with_rng(cx, |r| r.next_int_range(-GOLD_VARIANCE, GOLD_VARIANCE + 1));
        let gold = event::var(cx.g, "Gold") + Dec::from_i32(d);
        event::set_var(cx.g, "Gold", gold);
        Ok(())
    }

    fn run(&self, cx: &mut Cx) -> R {
        let me = event::owner(cx.g);
        let options =
            [EventOption::new("SUNKEN_STATUE.pages.INITIAL.options.GRAB_SWORD"), EventOption::new("SUNKEN_STATUE.pages.INITIAL.options.DIVE_INTO_WATER")];
        match event::choose_option(cx, me, "SUNKEN_STATUE.pages.INITIAL.description", &options)? {
            0 => {
                // GrabSword
                RelicCmd::obtain(cx, me, RelicId::SwordOfStone)?;
                event::finish(cx, "SUNKEN_STATUE.pages.GRAB_SWORD.description")
            }
            _ => {
                // DiveIntoWater
                let gold = event::var(cx.g, "Gold");
                PlayerCmd::gain_gold(cx, me, gold)?;
                let loss = event::var(cx.g, "HpLoss");
                hp_loss(cx, loss)?;
                event::finish(cx, "SUNKEN_STATUE.pages.DIVE_INTO_WATER.description")
            }
        }
    }
}
