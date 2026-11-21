// PORT-STATUS: done
//! `PossessStrengthPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/PossessStrengthPower.cs`
//
// Hooks overridden in C#: AfterPowerAmountChanged, AfterDeath
// Other overrides: Type, StackType, InitInternalData
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class PossessStrengthPower : PowerModel
// {
//     private class Data
//     {
//         public Dictionary<Creature, decimal> stolenStrength = new Dictionary<Creature, decimal>();
//     }
//     public override PowerType Type => PowerType.Buff;
//     public override PowerStackType StackType => PowerStackType.Single;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.FromPower<StrengthPower>());
//     private Dictionary<Creature, decimal> StolenStrength => GetInternalData<Data>().stolenStrength;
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
//         if (!(power is StrengthPower))
//         {
//             return Task.CompletedTask;
//         }
//         if (amount >= 0m)
//         {
//             return Task.CompletedTask;
//         }
//         if (!StolenStrength.ContainsKey(power.Owner))
//         {
//             StolenStrength.Add(power.Owner, 0m);
//         }
//         StolenStrength[power.Owner] += amount;
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented || creature != Owner)
//         {
//             return;
//         }
//         foreach (KeyValuePair<Creature, decimal> item in StolenStrength)
//         {
//             await PowerCmd.Apply<StrengthPower>(choiceContext, item.Key, -item.Value, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PossessStrengthPower;

// `Data.stolenStrength` (`Dictionary<Creature, decimal>`, insertion order) lives in `PowerInst::cards`:
// one `(CardUid(creature id), amount)` entry per player creature the power has stolen from.
// MP: one entry per player (the single-player port kept one counter for the only player).

hooks! { impl Hooks<PowerRef> for PossessStrengthPower {
    fn after_power_amount_changed(&self, cx: &mut Cx, me: PowerRef, power: PowerRef, amount: Dec, applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        if applier != Some(me.owner) {
            return Ok(());
        }
        if !cx.creature(power.owner).is_player {
            return Ok(());
        }
        if cx.power(power).id != PowerId::StrengthPower {
            return Ok(());
        }
        if amount >= Dec::ZERO {
            return Ok(());
        }
        let key = CardUid(power.owner.0 as u32);
        let p = cx.power_mut(me);
        match p.cards.iter_mut().find(|(c, _)| *c == key) {
            Some((_, v)) => *v += amount.trunc_i32(),
            None => p.cards.push((key, amount.trunc_i32())),
        }
        Ok(())
    }

    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if was_removal_prevented || creature != me.owner {
            return Ok(());
        }
        // `foreach (item in StolenStrength) PowerCmd.Apply<StrengthPower>(item.Key, -item.Value)`
        let entries: Vec<(CardUid, i32)> = cx.power(me).cards.clone();
        for (key, stolen) in entries {
            PowerCmd::apply(cx, PowerId::StrengthPower, CreatureId(key.0 as u16), Dec::from_i32(-stolen), None, None)?;
        }
        Ok(())
    }
}}

impl PowerBehavior for PossessStrengthPower {}
