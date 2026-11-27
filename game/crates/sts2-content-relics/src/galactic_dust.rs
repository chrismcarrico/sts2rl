// PORT-STATUS: done
//! `GalacticDust` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/GalacticDust.cs`
//
// Hooks overridden in C#: AfterStarsSpent
// Other overrides: ShowCounter, DisplayAmount, Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class GalacticDust : RelicModel
// {
//     private bool _isActivating;
//     private int _starsSpent;
//     public override bool ShowCounter => true;
//     public override int DisplayAmount
//     {
//         get
//         {
//             if (!IsActivating)
//             {
//                 return StarsSpent % DynamicVars.Stars.IntValue;
//             }
//             return DynamicVars.Stars.IntValue;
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
//             UpdateDisplay();
//         }
//     }
//     [SavedProperty]
//     public int StarsSpent
//     {
//         get
//         {
//             return _starsSpent;
//         }
//         set
//         {
//             AssertMutable();
//             _starsSpent = value;
//             UpdateDisplay();
//         }
//     }
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.Static(StaticHoverTip.Block));
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new StarsVar(10),
//         new BlockVar(10m, ValueProp.Unpowered)
//     });
//     private void UpdateDisplay()
//     {
//         if (IsActivating)
//         {
//             Status = RelicStatus.Normal;
//         }
//         else
//         {
//             int intValue = DynamicVars.Stars.IntValue;
//             Status = ((StarsSpent == intValue - 1) ? RelicStatus.Active : RelicStatus.Normal);
//         }
//         InvokeDisplayAmountChanged();
//     }
//     public override async Task AfterStarsSpent(int amount, Player spender)
//     {
//         if (spender == Owner)
//         {
//             StarsSpent += amount;
//             if (StarsSpent >= DynamicVars.Stars.IntValue)
//             {
//                 TaskHelper.RunSafely(DoActivateVisuals());
//                 await CreatureCmd.GainBlock(Owner.Creature, Mathf.FloorToInt((float)StarsSpent / (float)DynamicVars.Stars.IntValue) * DynamicVars.Block.IntValue, ValueProp.Unpowered, null);
//                 StarsSpent %= DynamicVars.Stars.IntValue;
//             }
//             InvokeDisplayAmountChanged();
//         }
//     }
//     private async Task DoActivateVisuals()
//     {
//         IsActivating = true;
//         Flash();
//         await Cmd.Wait(1f);
//         IsActivating = false;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

/// `StarsSpent` (`[SavedProperty]`)
const STARS_SPENT: usize = 0;
// DROPPED: `_isActivating` / `DoActivateVisuals` / `UpdateDisplay`: only drive the counter display
// (the counter shows the threshold for one second after a trigger).

pub struct GalacticDust;

hooks! { impl Hooks<RelicRef> for GalacticDust {
    fn after_stars_spent(&self, cx: &mut Cx, me: RelicRef, spender: PlayerId, amount: i32) -> R {
        // MP: `spender == Owner`
        if spender != cx.owner(me) {
            return Ok(());
        }
        cx.relic_mut(me).unwrap().state[STARS_SPENT] += amount;
        let stars = cx.relic_var(RelicId::GalacticDust, Var::Stars).trunc_i32();
        if cx.relic(me).unwrap().state[STARS_SPENT] >= stars {
            let stars_spent = cx.relic(me).unwrap().state[STARS_SPENT];
            // `Mathf.FloorToInt((float)StarsSpent / (float)Stars) * Block`
            let times = (stars_spent as f32 / stars as f32).floor() as i32;
            let block = times * cx.relic_var(RelicId::GalacticDust, Var::Block).trunc_i32();
            CreatureCmd::gain_block(cx, cx.owner_creature(me), Dec::from_i32(block), ValueProp::UNPOWERED, None)?;
            cx.relic_mut(me).unwrap().state[STARS_SPENT] %= stars;
        }
        Ok(())
    }
}}

impl RelicBehavior for GalacticDust {
    fn display_amount(&self, g: &Game, me: RelicRef) -> Option<i32> {
        let stars = g.relic_var(RelicId::GalacticDust, Var::Stars).trunc_i32();
        Some(g.relic(me).unwrap().state[STARS_SPENT] % stars)
    }
}
