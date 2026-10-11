// PORT-STATUS: stub
//! `BoomingConch` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BoomingConch.cs`
//
// Hooks overridden in C#: ModifyHandDraw, AfterSideTurnStart
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BoomingConch : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Ancient;
//     protected override IEnumerable<IHoverTip> ExtraHoverTips => new _003C_003Ez__ReadOnlySingleElementList<IHoverTip>(HoverTipFactory.ForEnergy(this));
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(2),
//         new EnergyVar(1)
//     });
//     public override decimal ModifyHandDraw(Player player, decimal count)
//     {
//         if (player != Owner)
//         {
//             return count;
//         }
//         if (Owner.PlayerCombatState.TurnNumber > 1)
//         {
//             return count;
//         }
//         AbstractRoom? currentRoom = player.RunState.CurrentRoom;
//         if (currentRoom == null || currentRoom.RoomType != RoomType.Elite)
//         {
//             return count;
//         }
//         return count + (decimal)DynamicVars.Cards.IntValue;
//     }
//     public override async Task AfterSideTurnStart(CombatSide side, IReadOnlyList<Creature> participants, ICombatState combatState)
//     {
//         if (participants.Contains(Owner.Creature) && Owner.PlayerCombatState.TurnNumber <= 1)
//         {
//             AbstractRoom? currentRoom = combatState.RunState.CurrentRoom;
//             if (currentRoom != null && currentRoom.RoomType == RoomType.Elite)
//             {
//                 Flash();
//                 await PlayerCmd.GainEnergy(DynamicVars.Energy.BaseValue, Owner);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BoomingConch;

impl Hooks<RelicRef> for BoomingConch {}

impl RelicBehavior for BoomingConch {
    fn ported(&self) -> bool {
        false
    }
}
