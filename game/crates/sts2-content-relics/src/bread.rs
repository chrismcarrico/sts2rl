// PORT-STATUS: stub
//! `Bread` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/Bread.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class Bread : RelicModel
// {
//     private const string _gainEnergyKey = "GainEnergy";
//     private const string _loseEnergyKey = "LoseEnergy";
//     public override RelicRarity Rarity => RelicRarity.Shop;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new EnergyVar("GainEnergy", 1),
//         new EnergyVar("LoseEnergy", 2)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         PlayerCombatState? playerCombatState = Owner.PlayerCombatState;
//         if (playerCombatState != null && playerCombatState.TurnNumber == 1)
//         {
//             return amount;
//         }
//         return amount + DynamicVars["GainEnergy"].BaseValue;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber == 1)
//         {
//             await PlayerCmd.LoseEnergy(DynamicVars["LoseEnergy"].BaseValue, Owner);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct Bread;

impl Hooks<RelicRef> for Bread {}

impl RelicBehavior for Bread {
    fn ported(&self) -> bool {
        false
    }
}
