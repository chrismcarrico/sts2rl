// PORT-STATUS: done
//! `RedSkull` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RedSkull.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterCombatEnd, AfterCurrentHpChanged
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RedSkull : RelicModel
// {
//     private const string _hpThresholdKey = "HpThreshold";
//     private bool _strengthApplied;
//     public override RelicRarity Rarity => RelicRarity.Common;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new DynamicVar("HpThreshold", 50m),
//         new PowerVar<StrengthPower>(3m)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     private bool StrengthApplied
//     {
//         get
//         {
//             return _strengthApplied;
//         }
//         set
//         {
//             AssertMutable();
//             _strengthApplied = value;
//         }
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             await ModifyStrengthIfNecessary();
//         }
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         StrengthApplied = false;
//         Status = RelicStatus.Normal;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterCurrentHpChanged(Creature creature, decimal _)
//     {
//         if (CombatManager.Instance.IsInProgress)
//         {
//             await ModifyStrengthIfNecessary();
//         }
//     }
//     private async Task ModifyStrengthIfNecessary()
//     {
//         Creature creature = Owner.Creature;
//         bool flag = (decimal)creature.CurrentHp > (decimal)creature.MaxHp * (DynamicVars["HpThreshold"].BaseValue / 100m);
//         Status = ((!flag) ? RelicStatus.Active : RelicStatus.Normal);
//         decimal baseValue = DynamicVars.Strength.BaseValue;
//         if (flag && StrengthApplied)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), creature, -baseValue, creature, null);
//             StrengthApplied = false;
//         }
//         else if (!flag && !StrengthApplied)
//         {
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), creature, baseValue, creature, null);
//             StrengthApplied = true;
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RedSkull;

/// `_strengthApplied`
const STRENGTH_APPLIED: usize = 0;

/// `ModifyStrengthIfNecessary()`
fn modify_strength_if_necessary(cx: &mut Cx, me: RelicRef) -> R {
    let creature = cx.owner_creature(me);
    let threshold = cx.relic_var(RelicId::RedSkull, Var::HpThreshold);
    let flag = Dec::from_i32(cx.creature(creature).hp) > Dec::from_i32(cx.creature(creature).max_hp) * (threshold / dec!(100));
    let base_value = cx.relic_var(RelicId::RedSkull, Var::StrengthPower);
    let strength_applied = cx.relic(me).unwrap().state[STRENGTH_APPLIED] != 0;
    if flag && strength_applied {
        PowerCmd::apply(cx, PowerId::StrengthPower, creature, -base_value, Some(creature), None)?;
        cx.relic_mut(me).unwrap().state[STRENGTH_APPLIED] = 0;
    } else if !flag && !strength_applied {
        PowerCmd::apply(cx, PowerId::StrengthPower, creature, base_value, Some(creature), None)?;
        cx.relic_mut(me).unwrap().state[STRENGTH_APPLIED] = 1;
    }
    Ok(())
}

hooks! { impl Hooks<RelicRef> for RedSkull {
    fn after_room_entered(&self, cx: &mut Cx, me: RelicRef, room: &RoomInfo) -> R {
        if room.is_combat {
            modify_strength_if_necessary(cx, me)?;
        }
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[STRENGTH_APPLIED] = 0;
        Ok(())
    }

    fn after_current_hp_changed(&self, cx: &mut Cx, me: RelicRef, _creature: CreatureId, _delta: Dec) -> R {
        if hook::in_progress(cx.g) {
            modify_strength_if_necessary(cx, me)?;
        }
        Ok(())
    }
}}

impl RelicBehavior for RedSkull {}
