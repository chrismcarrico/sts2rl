// PORT-STATUS: done
//! `DampenPower` (power). C# source: `src/MegaCrit.Sts2.Core.Models.Powers/DampenPower.cs`
//
// Hooks overridden in C#: AfterDeath
// Other overrides: Type, StackType, InitInternalData, AfterApplied, AfterRemoved
//
// namespace MegaCrit.Sts2.Core.Models.Powers;
// public sealed class DampenPower : PowerModel
// {
//     private class Data
//     {
//         public readonly HashSet<Creature> casters = new HashSet<Creature>();
//         public readonly Dictionary<CardModel, int> downgradedCardsToOldUpgradeLevels = new Dictionary<CardModel, int>();
//     }
//     public override PowerType Type => PowerType.Debuff;
//     public override PowerStackType StackType => PowerStackType.None;
//     protected override object InitInternalData()
//     {
//         return new Data();
//     }
//     public override Task AfterApplied(Creature? applier, CardModel? cardSource)
//     {
//         IEnumerable<CardModel> enumerable = Owner.Player.PlayerCombatState.AllCards.Where((CardModel c) => c.IsUpgraded);
//         foreach (CardModel item in enumerable)
//         {
//             GetInternalData<Data>().downgradedCardsToOldUpgradeLevels.Add(item, item.CurrentUpgradeLevel);
//             CardCmd.Downgrade(item);
//         }
//         Flash();
//         return Task.CompletedTask;
//     }
//     public override async Task AfterDeath(PlayerChoiceContext choiceContext, Creature creature, bool wasRemovalPrevented, float deathAnimLength)
//     {
//         if (wasRemovalPrevented)
//         {
//             return;
//         }
//         Data internalData = GetInternalData<Data>();
//         if (internalData.casters.Contains(creature))
//         {
//             internalData.casters.Remove(creature);
//             if (internalData.casters.Count == 0)
//             {
//                 await PowerCmd.Remove(this);
//             }
//         }
//     }
//     public override Task AfterRemoved(Creature oldOwner)
//     {
//         foreach (var (card, num2) in GetInternalData<Data>().downgradedCardsToOldUpgradeLevels)
//         {
//             for (int i = 0; i < num2; i++)
//             {
//                 CardCmd.Upgrade(card);
//             }
//         }
//         return Task.CompletedTask;
//     }
//     public void AddCaster(Creature creature)
//     {
//         GetInternalData<Data>().casters.Add(creature);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct DampenPower;

// `Data.casters` (a `HashSet<Creature>`) is a bit set over creature handles in `data[0..4]`; `MagiKnight` adds
// itself through `AddCaster` by setting its bit. Only membership, removal and emptiness are ever queried.
// `Data.downgradedCardsToOldUpgradeLevels` is `cards` (insertion order).

fn casters_contains(g: &Game, me: PowerRef, creature: CreatureId) -> bool {
    let i = creature.0 as usize;
    i < 128 && g.power(me).data[i / 32] & (1i32 << (i % 32)) != 0
}

/// `AddCaster(creature)`
pub fn add_caster(g: &mut Game, me: PowerRef, creature: CreatureId) {
    let i = creature.0 as usize;
    assert!(i < 128, "DampenPower caster set holds creature handles below 128");
    g.power_mut(me).data[i / 32] |= 1i32 << (i % 32);
}

hooks! { impl Hooks<PowerRef> for DampenPower {
    fn after_death(&self, cx: &mut Cx, me: PowerRef, creature: CreatureId, was_removal_prevented: bool) -> R {
        if was_removal_prevented {
            return Ok(());
        }
        if casters_contains(cx.g, me, creature) {
            let i = creature.0 as usize;
            cx.power_mut(me).data[i / 32] &= !(1i32 << (i % 32));
            if cx.power(me).data == [0; 4] {
                PowerCmd::remove(cx, me)?;
            }
        }
        Ok(())
    }
}}

impl PowerBehavior for DampenPower {
    fn after_applied(&self, cx: &mut Cx, me: PowerRef, _applier: Option<CreatureId>, _card_source: Option<CardUid>) -> R {
        // Owner.Player.PlayerCombatState.AllCards.Where(c => c.IsUpgraded)
        let all_cards: Vec<CardUid> = ALL_PILES.iter().flat_map(|p| cx.combat().pile(*p).iter().copied()).collect();
        for item in all_cards {
            // LAZY: the filter runs per card as the loop reaches it (a downgrade only touches that card).
            if !cx.card(item).is_upgraded() {
                continue;
            }
            let level = cx.card(item).upgrade as i32;
            cx.power_mut(me).cards.push((item, level));
            CardCmd::downgrade(cx.g, item);
        }
        Ok(())
    }

    fn after_removed(&self, cx: &mut Cx, me: PowerRef, _old_owner: CreatureId) -> R {
        let cards = cx.power(me).cards.clone();
        for (card, num2) in cards {
            for _ in 0..num2 {
                CardCmd::upgrade(cx.g, card);
            }
        }
        Ok(())
    }
}
