// PORT-STATUS: done
//! `LizardTail` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LizardTail.cs`
//
// Hooks overridden in C#: ShouldDieLate, AfterPreventingDeath
// Other overrides: Rarity, IsUsedUp
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LizardTail : RelicModel
// {
//     private bool _wasUsed;
//     public override RelicRarity Rarity => RelicRarity.Rare;
//     public override bool IsUsedUp => _wasUsed;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new HealVar(50m));
//     [SavedProperty]
//     public bool WasUsed
//     {
//         get
//         {
//             return _wasUsed;
//         }
//         set
//         {
//             AssertMutable();
//             _wasUsed = value;
//             if (IsUsedUp)
//             {
//                 Status = RelicStatus.Disabled;
//             }
//         }
//     }
//     public override bool ShouldDieLate(Creature creature)
//     {
//         if (creature != Owner.Creature)
//         {
//             return true;
//         }
//         if (WasUsed)
//         {
//             return true;
//         }
//         return false;
//     }
//     public override async Task AfterPreventingDeath(Creature creature)
//     {
//         Flash();
//         WasUsed = true;
//         decimal amount = Math.Max(1m, (decimal)creature.MaxHp * (DynamicVars.Heal.BaseValue / 100m));
//         await CreatureCmd.Heal(creature, amount);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LizardTail;

/// `WasUsed` (`[SavedProperty]`)
const WAS_USED: usize = 0;

hooks! { impl Hooks<RelicRef> for LizardTail {
    fn should_die_late(&self, g: &Game, me: RelicRef, creature: CreatureId) -> bool {
        if creature != g.owner_creature(me) {
            return true;
        }
        if g.relic(me).unwrap().state[WAS_USED] != 0 {
            return true;
        }
        false
    }

    fn after_preventing_death(&self, cx: &mut Cx, me: RelicRef, creature: CreatureId) -> R {
        cx.relic_mut(me).unwrap().state[WAS_USED] = 1;
        let heal = cx.relic_var(RelicId::LizardTail, Var::Heal);
        let amount = Dec::ONE.max(Dec::from_i32(cx.creature(creature).max_hp) * (heal / dec!(100)));
        CreatureCmd::heal(cx, creature, amount)?;
        Ok(())
    }
}}

impl RelicBehavior for LizardTail {
    fn is_used_up(&self, g: &Game, me: RelicRef) -> bool {
        g.relic(me).unwrap().state[WAS_USED] != 0
    }
}
