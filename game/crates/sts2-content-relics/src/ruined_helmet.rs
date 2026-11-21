// PORT-STATUS: done
//! `RuinedHelmet` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/RuinedHelmet.cs`
//
// Hooks overridden in C#: TryModifyPowerAmountReceived, AfterModifyingPowerAmountReceived, AfterCombatEnd
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class RuinedHelmet : RelicModel
// {
//     private bool _usedThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Rare;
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
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     public override bool TryModifyPowerAmountReceived(PowerModel canonicalPower, Creature target, decimal amount, Creature? applier, out decimal modifiedAmount)
//     {
//         modifiedAmount = amount;
//         if (!(canonicalPower is StrengthPower))
//         {
//             return false;
//         }
//         if (target != Owner.Creature)
//         {
//             return false;
//         }
//         if (amount <= 0m)
//         {
//             return false;
//         }
//         if (UsedThisCombat)
//         {
//             return false;
//         }
//         modifiedAmount *= 2m;
//         return true;
//     }
//     public override Task AfterModifyingPowerAmountReceived(PowerModel power)
//     {
//         Flash();
//         UsedThisCombat = true;
//         return Task.CompletedTask;
//     }
//     public override Task AfterCombatEnd(CombatRoom _)
//     {
//         UsedThisCombat = false;
//         return Task.CompletedTask;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct RuinedHelmet;

/// `_usedThisCombat`
const USED_THIS_COMBAT: usize = 0;

hooks! { impl Hooks<RelicRef> for RuinedHelmet {
    fn try_modify_power_amount_received(&self, g: &Game, me: RelicRef, power: PowerId, target: CreatureId, amount: Dec, _applier: Option<CreatureId>) -> Option<Dec> {
        if power != PowerId::StrengthPower {
            return None;
        }
        if target != g.owner_creature(me) {
            return None;
        }
        if amount <= Dec::ZERO {
            return None;
        }
        if g.relic(me).unwrap().state[USED_THIS_COMBAT] != 0 {
            return None;
        }
        Some(amount * dec!(2))
    }

    fn after_modifying_power_amount_received(&self, cx: &mut Cx, me: RelicRef, _power: PowerRef) -> R {
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 1;
        Ok(())
    }

    fn after_combat_end(&self, cx: &mut Cx, me: RelicRef, _room: &RoomInfo) -> R {
        cx.relic_mut(me).unwrap().state[USED_THIS_COMBAT] = 0;
        Ok(())
    }
}}

impl RelicBehavior for RuinedHelmet {}
