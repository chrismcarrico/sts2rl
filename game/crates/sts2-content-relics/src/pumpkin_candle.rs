// PORT-STATUS: done
//! `PumpkinCandle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PumpkinCandle.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, AfterCombatEnd, TryModifyRestSiteOptions
// Other overrides: Rarity, ShowCounter, DisplayAmount, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PumpkinCandle : RelicModel
// {
//     private const string _defaultCombatCountKey = "CombatCount";
//     public const int kindleAmount = 5;
//     private int _kindleCount;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount => KindleCount;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("CombatCount", 5m),
//         new EnergyVar(1)
//     });
//     [SavedProperty]
//     public int KindleCount
//     {
//         get
//         {
//             return _kindleCount;
//         }
//         set
//         {
//             AssertMutable();
//             _kindleCount = value;
//             Status = ((KindleCount <= 0) ? RelicStatus.Disabled : RelicStatus.Normal);
//             InvokeDisplayAmountChanged();
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override Task AfterObtained()
//     {
//         Rekindle();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         if (KindleCount <= 0)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         KindleCount = Math.Max(KindleCount - 1, 0);
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyRestSiteOptions(Player player, ICollection<RestSiteOption> options)
//     {
//         if (player != Owner)
//         {
//             return false;
//         }
//         options.Add(new KindleRestSiteOption(player));
//         return true;
//     }
//     public void Rekindle()
//     {
//         KindleCount += 5;
//         Flash();
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PumpkinCandle;

/// `KindleCount` (`[SavedProperty]`)
const KINDLE_COUNT: usize = 0;
/// `kindleAmount`
const KINDLE_AMOUNT: i32 = 5;

/// `Rekindle()`
fn rekindle(cx: &mut Cx, me: RelicRef) {
    cx.relic_mut(me).unwrap().state[KINDLE_COUNT] += KINDLE_AMOUNT;
}

hooks! { impl Hooks<RelicRef> for PumpkinCandle {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        if g.relic(me).unwrap().state[KINDLE_COUNT] <= 0 {
            return amount;
        }
        amount + Dec::from_i32(g.relic_var(RelicId::PumpkinCandle, Var::Energy).trunc_i32())
    }
    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        let st = &mut cx.relic_mut(me).unwrap().state;
        st[KINDLE_COUNT] = (st[KINDLE_COUNT] - 1).max(0);
        Ok(())
    }
    fn try_modify_rest_site_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, options: &mut Vec<RestOption>, modified: &mut bool) -> R {
        // MP: `if (player != Owner) return false;`
        if player != cx.owner(me) {
            return Ok(());
        }
        options.push(RestOption::Kindle);
        *modified = true;
        Ok(())
    }
}}

impl RelicBehavior for PumpkinCandle {
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        rekindle(cx, me);
        Ok(())
    }
    /// `KindleRestSiteOption.OnSelect()`: `Owner.GetRelic<PumpkinCandle>()?.Rekindle()`
    fn on_rest_site_option(&self, cx: &mut Cx, me: RelicRef, option: RestOption) -> R {
        if option == RestOption::Kindle {
            rekindle(cx, me);
        }
        Ok(())
    }
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        Some(g.relic(me).unwrap().state[KINDLE_COUNT])
    }
}
