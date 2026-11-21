// PORT-STATUS: done
//! `SneckoEye` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/SneckoEye.cs`
//
// Hooks overridden in C#: BeforeCombatStart, ModifyHandDraw
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class SneckoEye : RelicModel
// {
//     private int _testEnergyCostOverride = -1;
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<ConfusedPower>());
//     public override async Task AfterObtained()
//     {
//         if (CombatManager.Instance.IsInProgress)
//         {
//             await ApplyPower();
//         }
//     }
//     public override async Task BeforeCombatStart()
//     {
//         await ApplyPower();
//     }
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         return count + DynamicVars.Cards.BaseValue;
//     }
//     private async Task ApplyPower()
//     {
//         await PowerCmd.Apply<ConfusedPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, 1m, Owner.Creature, null);
//         ApplyTestEnergyCostOverrideToPower();
//     }
//     public void SetTestEnergyCostOverride(int value)
//     {
//         TestMode.AssertOn();
//         AssertMutable();
//         _testEnergyCostOverride = value;
//         ApplyTestEnergyCostOverrideToPower();
//     }
//     private void ApplyTestEnergyCostOverrideToPower()
//     {
//         if (_testEnergyCostOverride >= 0)
//         {
//             ConfusedPower power = Owner.Creature.GetPower<ConfusedPower>();
//             if (power != null)
//             {
//                 power.TestEnergyCostOverride = _testEnergyCostOverride;
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct SneckoEye;

// DROPPED: `_testEnergyCostOverride` / `SetTestEnergyCostOverride` (test-mode only).

/// `ApplyPower()`
fn apply_power(cx: &mut Cx, me: RelicRef) -> R {
    // MP: `Owner.Creature`
    let owner = cx.owner_creature(me);
    PowerCmd::apply(cx, PowerId::ConfusedPower, owner, Dec::ONE, Some(owner), None)?;
    Ok(())
}

hooks! { impl Hooks<RelicRef> for SneckoEye {
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        apply_power(cx, _me)
    }
    fn modify_hand_draw(&self, g: &Game, me: RelicRef, player: PlayerId, count: Dec) -> Dec {
        // MP: `if (player != Owner) return count;`
        if player != g.owner(me) {
            return count;
        }
        count + g.relic_var(RelicId::SneckoEye, Var::Cards)
    }
}}

impl RelicBehavior for SneckoEye {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        if hook::in_progress(cx.g) {
            apply_power(cx, _me)?;
        }
        Ok(())
    }
}
