// PORT-STATUS: stub
//! `PhilosophersStone` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/PhilosophersStone.cs`
//
// Hooks overridden in C#: ModifyMaxEnergy, AfterCreatureAddedToCombat, AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class PhilosophersStone : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new PowerVar<StrengthPower>(1m),
//         new EnergyVar(1)
//     });
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlyArray<IHoverTip>(new IHoverTip[2]
//     {
//         HoverTipFactory.FromPower<StrengthPower>(),
//         HoverTipFactory.ForEnergy(this)
//     });
//     public override decimal ModifyMaxEnergy(Player player, decimal amount)
//     {
//         if (player != Owner)
//         {
//             return amount;
//         }
//         return amount + (decimal)DynamicVars.Energy.IntValue;
//     }
//     public override Task AfterCreatureAddedToCombat(Creature creature)
//     {
//         if (creature.Side == Owner.Creature.Side)
//         {
//             return Task.CompletedTask;
//         }
//         Flash();
//         return PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), creature, DynamicVars["StrengthPower"].BaseValue, null, null);
//     }
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             IEnumerable<Creature> targets = from c in Owner.Creature.CombatState.GetOpponentsOf(Owner.Creature)
//                 where c.IsAlive
//                 select c;
//             Flash();
//             await PowerCmd.Apply<StrengthPower>(new ThrowingPlayerChoiceContext(), targets, DynamicVars["StrengthPower"].BaseValue, null, null);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct PhilosophersStone;

impl Hooks<RelicRef> for PhilosophersStone {}

impl RelicBehavior for PhilosophersStone {
    fn ported(&self) -> bool {
        false
    }
}
