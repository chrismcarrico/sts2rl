// PORT-STATUS: stub
//! `LavaLamp` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/LavaLamp.cs`
//
// Hooks overridden in C#: AfterRoomEntered, AfterDamageReceived, TryModifyCardRewardOptionsLate
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class LavaLamp : RelicModel
// {
//     private bool _tookDamageThisCombat;
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     [SavedProperty]
//     public bool TookDamageThisCombat
//     {
//         get
//         {
//             return _tookDamageThisCombat;
//         }
//         set
//         {
//             AssertMutable();
//             _tookDamageThisCombat = value;
//         }
//     }
//     public override Task AfterRoomEntered(AbstractRoom room)
//     {
//         TookDamageThisCombat = false;
//         return Task.CompletedTask;
//     }
//     public override Task AfterDamageReceived(PlayerChoiceContext choiceContext, Creature target, DamageResult result, ValueProp props, Creature? dealer, CardModel? cardSource)
//     {
//         if (!(Owner.RunState.CurrentRoom is CombatRoom))
//         {
//             return Task.CompletedTask;
//         }
//         if (target != Owner.Creature)
//         {
//             return Task.CompletedTask;
//         }
//         if (result.UnblockedDamage <= 0)
//         {
//             return Task.CompletedTask;
//         }
//         if (props.HasFlag(ValueProp.Unblockable))
//         {
//             return Task.CompletedTask;
//         }
//         TookDamageThisCombat = true;
//         return Task.CompletedTask;
//     }
//     public override bool TryModifyCardRewardOptionsLate(Player player, List<CardCreationResult> cardRewards, CardCreationOptions options)
//     {
//         if (!(Owner.RunState.CurrentRoom is CombatRoom))
//         {
//             return false;
//         }
//         if (player != Owner)
//         {
//             return false;
//         }
//         if (TookDamageThisCombat)
//         {
//             return false;
//         }
//         foreach (CardCreationResult cardReward in cardRewards)
//         {
//             CardModel card = cardReward.Card;
//             if (card.IsUpgradable)
//             {
//                 CardModel card2 = Owner.RunState.CloneCard(card);
//                 CardCmd.Upgrade(card2);
//                 cardReward.ModifyCard(card2, this);
//             }
//         }
//         return true;
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct LavaLamp;

impl Hooks<RelicRef> for LavaLamp {}

impl RelicBehavior for LavaLamp {
    fn ported(&self) -> bool {
        false
    }
}
