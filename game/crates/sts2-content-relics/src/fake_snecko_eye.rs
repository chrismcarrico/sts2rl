// PORT-STATUS: done
//! `FakeSneckoEye` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/FakeSneckoEye.cs`
//
// Hooks overridden in C#: BeforeCombatStart
// Other overrides: Rarity, MerchantCost, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class FakeSneckoEye : RelicModel
// {
//     private int _testEnergyCostOverride = -1;
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override int MerchantCost => 50;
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

pub struct FakeSneckoEye;

// DROPPED: SetTestEnergyCostOverride / ApplyTestEnergyCostOverrideToPower: TestMode only (`_testEnergyCostOverride` stays -1).

/// `ApplyPower()`
fn apply_power(cx: &mut Cx, me: RelicRef) -> R {
    // MP: `Owner.Creature`
    let owner = cx.owner_creature(me);
    PowerCmd::apply(cx, PowerId::ConfusedPower, owner, Dec::ONE, Some(owner), None)?;
    Ok(())
}

hooks! { impl Hooks<RelicRef> for FakeSneckoEye {
    fn before_combat_start(&self, cx: &mut Cx, _me: RelicRef) -> R {
        apply_power(cx, _me)
    }
}}

impl RelicBehavior for FakeSneckoEye {
    fn after_obtained(&self, cx: &mut Cx, _me: RelicRef) -> R {
        if hook::in_progress(cx.g) {
            apply_power(cx, _me)?;
        }
        Ok(())
    }
}
