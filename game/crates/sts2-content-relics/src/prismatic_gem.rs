// PORT-STATUS: done
//! `PrismaticGem` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PrismaticGem.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, ModifyCardRewardCreationOptions
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PrismaticGem : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new EnergyVar(1));
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
//     public override CardCreationOptions ModifyCardRewardCreationOptions(Player player, CardCreationOptions options)
//     {
//         if (Owner != player)
//         {
//             return options;
//         }
//         if (options.Flags.HasFlag(CardCreationFlags.NoCardPoolModifications))
//         {
//             return options;
//         }
//         if (!options.Flags.HasFlag(CardCreationFlags.IsCardReward))
//         {
//             return options;
//         }
//         if (options.CustomCardPool != null)
//         {
//             return options;
//         }
//         if (options.CardPools.All((CardPoolModel p) => p.IsColorless))
//         {
//             return options;
//         }
//         IEnumerable<CardPoolModel> pools = player.UnlockState.CharacterCardPools.Union(options.CardPools);
//         return options.WithCardPools(pools, options.CardPoolFilter);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;


pub struct PrismaticGem;

hooks! { impl Hooks<RelicRef> for PrismaticGem {
    fn modify_max_energy(&self, g: &Game, me: RelicRef, player: PlayerId, amount: Dec) -> Dec {
        // MP: `if (player != Owner) return amount;`
        if player != g.owner(me) {
            return amount;
        }
        amount + Dec::from_i32(g.relic_var(RelicId::PrismaticGem, Var::Energy).trunc_i32())
    }
    fn modify_card_reward_creation_options(&self, cx: &mut Cx, me: RelicRef, player: PlayerId, options: &mut CardCreationOptions) -> R {
        // MP: `if (Owner != player) return options;`
        if cx.owner(me) != player {
            return Ok(());
        }
        if options.flags.contains(CardCreationFlags::NO_CARD_POOL_MODIFICATIONS) {
            return Ok(());
        }
        if !options.flags.contains(CardCreationFlags::IS_CARD_REWARD) {
            return Ok(());
        }
        if options.custom_pool.is_some() {
            return Ok(());
        }
        if options.card_pools.iter().all(|p| p.is_colorless()) {
            return Ok(());
        }
        // `player.UnlockState.CharacterCardPools.Union(options.CardPools)`: every character's pool
        // (`ModelDb.AllCharacters` order, everything unlocked), then the remaining pools; distinct.
        let mut pools: Vec<CardPoolId> = Vec::new();
        for p in CHARACTER_ORDER.iter().filter_map(|c| c.def().card_pool).chain(options.card_pools.iter().copied()) {
            if !pools.contains(&p) {
                pools.push(p);
            }
        }
        // `WithCardPools(pools, options.CardPoolFilter)`
        options.card_pools = pools;
        options.custom_pool = None;
        Ok(())
    }
}}

impl RelicBehavior for PrismaticGem {}
