// PORT-STATUS: done
//! `PossessSpeedPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PossessSpeedPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged, AfterDeath
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PossessSpeedPower : PowerModel
// {
//     private class Data
//     {
//         public Dictionary<Creature, decimal> stolenDexterity = new Dictionary<Creature, decimal>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<DexterityPower>());
//     private Dictionary<Creature, decimal> StolenDexterity => GetInternalData<Data>().stolenDexterity;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task AfterPowerAmountChanged(PlayerChoiceContext choiceContext, PowerModel power, decimal amount, Creature? applier, CardModel? cardSource)
//     {
//         if (applier != Owner)
//         {
//             return Task.CompletedTask;
//         }
//         if (!power.Owner.IsPlayer)
//         {
//             return Task.CompletedTask;
//         }
//         if (!(power is DexterityPower))
//         {
//             return Task.CompletedTask;
//         }
//         if (amount >= 0m)
//         {
//             return Task.CompletedTask;
//         }
//         if (!StolenDexterity.ContainsKey(power.Owner))
//         {
//             StolenDexterity.Add(power.Owner, 0m);
//         }
//         StolenDexterity[power.Owner] += amount;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented || creature != Owner)
//         {
//             return;
//         }
//         foreach (KeyValuePair<Creature, decimal> item in StolenDexterity)
//         {
//             await PowerCmd.Apply<DexterityPower>(choiceContext, item.Key, -item.Value, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PossessSpeedPower;

// `Data.stolenDexterity` is a `Dictionary<Creature, decimal>` keyed by player creatures; there is one player, so it is
// "has an entry" plus that entry's value. Power amounts are whole numbers, so the value fits an `i32`.
/// Whether `StolenDexterity` has an entry for the player.
const HAS_ENTRY: usize = 0;
/// `StolenDexterity[player]` (zero or negative).
const STOLEN: usize = 1;

hooks! { impl Hooks<PowerRef> for PossessSpeedPower {
    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, amount: Dec, applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if applier != Some(me.owner) {
            return Ok(());
        }
        if !cx.creature(power.owner).is_player {
            return Ok(());
        }
        if cx.power(power).id != PowerId::DexterityPower {
            return Ok(());
        }
        if amount >= Dec::ZERO {
            return Ok(());
        }
        let p = cx.power_mut(me);
        p.data[HAS_ENTRY] = 1;
        p.data[STOLEN] += amount.trunc_i32();
        Ok(())
    }

    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if was_removal_prevented || creature != me.owner {
            return Ok(());
        }
        if cx.power(me).data[HAS_ENTRY] != 0 {
            let stolen = cx.power(me).data[STOLEN];
            PowerCmd::apply(cx, PowerId::DexterityPower, CreatureId::PLAYER, Dec::from_i32(-stolen), None, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for PossessSpeedPower {}
