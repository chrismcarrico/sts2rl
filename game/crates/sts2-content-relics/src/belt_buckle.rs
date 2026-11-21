// PORT-STATUS: done
//! `BeltBuckle` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BeltBuckle.cs`
//
// Hooks overridden in C#: BeforeCombatStart, AfterCombatEnd, AfterPotionProcured, AfterPotionDiscarded, AfterPotionUsed, AfterCombatVictory
// Other overrides: Rarity, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BeltBuckle : RelicModel
// {
//     private bool _dexterityApplied;
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     private bool DexterityApplied
//     {
//         get
//         {
//             return _dexterityApplied;
//         }
//         set
//         {
//             AssertMutable();
//             _dexterityApplied = value;
//         }
//     }
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new PowerVar<DexterityPower>(2m));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>());
//     public override async Task AfterObtained()
//     {
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override async Task BeforeCombatStart()
//     {
//         DexterityApplied = false;
//         RefreshStatus();
//         if (!Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom room)
//     {
//         RefreshStatus();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterPotionProcured(PotionModel potion)
//     {
//         RefreshStatus();
//         if (CombatManager.Instance.IsInProgress && Owner.Potions.Any())
//         {
//             await RemoveDexterity();
//         }
//     }
//     public override async Task AfterPotionDiscarded(PotionModel potion)
//     {
//         RefreshStatus();
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override async Task AfterPotionUsed(PotionModel potion, Creature? target)
//     {
//         RefreshStatus();
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             await ApplyDexterity();
//         }
//     }
//     public override Task AfterCombatVictory(CombatRoom room)
//     {
//         DexterityApplied = false;
//         RefreshStatus();
//         return Task.CompletedTask;
//     }
//     private async Task ApplyDexterity()
//     {
//         if (!DexterityApplied)
//         {
//             DexterityApplied = true;
//             Flash();
//             await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, DynamicVars.Dexterity.BaseValue, null, null);
//         }
//     }
//     private async Task RemoveDexterity()
//     {
//         if (DexterityApplied)
//         {
//             DexterityApplied = false;
//             Flash();
//             await PowerCmd.Apply<DexterityPower>(new ThrowingPlayerChoiceContext(), Owner.Creature, -DynamicVars.Dexterity.BaseValue, null, null);
//         }
//     }
//     private void RefreshStatus()
//     {
//         if (CombatManager.Instance.IsInProgress && !Owner.Potions.Any())
//         {
//             Status = RelicStatus.Active;
//         }
//         else
//         {
//             Status = RelicStatus.Normal;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BeltBuckle;

/// `_dexterityApplied`
const DEXTERITY_APPLIED: usize = 0;

fn any_potions(g: &Game, me: RelicRef) -> bool {
    // MP: `Owner.Potions`
    g.player(g.owner(me)).potions.iter().flatten().next().is_some()
}

/// `ApplyDexterity()`
fn apply_dexterity(cx: &mut Cx, me: RelicRef) -> R {
    if cx.relic(me).is_some_and(|r| r.state[DEXTERITY_APPLIED] == 0) {
        cx.relic_mut(me).unwrap().state[DEXTERITY_APPLIED] = 1;
        let amount = cx.relic_var(RelicId::BeltBuckle, Var::DexterityPower);
        PowerCmd::apply(cx, PowerId::DexterityPower, cx.owner_creature(me), amount, None, None)?;
    }
    Ok(())
}

/// `RemoveDexterity()`
fn remove_dexterity(cx: &mut Cx, me: RelicRef) -> R {
    if cx.relic(me).is_some_and(|r| r.state[DEXTERITY_APPLIED] != 0) {
        cx.relic_mut(me).unwrap().state[DEXTERITY_APPLIED] = 0;
        let amount = cx.relic_var(RelicId::BeltBuckle, Var::DexterityPower);
        PowerCmd::apply(cx, PowerId::DexterityPower, cx.owner_creature(me), -amount, None, None)?;
    }
    Ok(())
}

hooks! { impl Hooks<RelicRef> for BeltBuckle {
    fn before_combat_start(&self, cx: &mut Cx, me: RelicRef) -> R {
        if let Some(r) = cx.relic_mut(me) {
            r.state[DEXTERITY_APPLIED] = 0;
        }
        if !any_potions(cx.g, me) {
            apply_dexterity(cx, me)?;
        }
        Ok(())
    }
    // DROPPED(AfterCombatEnd): RefreshStatus only.
    fn after_potion_procured(&self, cx: &mut Cx, me: RelicRef, _potion: PotionRef) -> R {
        if hook::in_progress(cx.g) && any_potions(cx.g, me) {
            remove_dexterity(cx, me)?;
        }
        Ok(())
    }
    fn after_potion_discarded(&self, cx: &mut Cx, me: RelicRef, _potion: PotionRef, _potion_id: PotionId) -> R {
        if hook::in_progress(cx.g) && !any_potions(cx.g, me) {
            apply_dexterity(cx, me)?;
        }
        Ok(())
    }
    fn after_potion_used(&self, cx: &mut Cx, me: RelicRef, _potion: PotionRef, _potion_id: PotionId, _target: Option<CreatureId>) -> R {
        if hook::in_progress(cx.g) && !any_potions(cx.g, me) {
            apply_dexterity(cx, me)?;
        }
        Ok(())
    }
    fn after_combat_victory(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        if let Some(r) = cx.relic_mut(me) {
            r.state[DEXTERITY_APPLIED] = 0;
        }
        Ok(())
    }
}}

impl RelicBehavior for BeltBuckle {
    fn after_obtained(&self, cx: &mut Cx, me: RelicRef) -> R {
        if hook::in_progress(cx.g) && !any_potions(cx.g, me) {
            apply_dexterity(cx, me)?;
        }
        Ok(())
    }
}
