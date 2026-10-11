// PORT-STATUS: stub
//! `BigMushroom` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/BigMushroom.cs`
//
// Hooks overridden in C#: AfterRoomEntered, ModifyHandDraw
// Other overrides: Rarity, HasUponPickupEffect, AfterObtained
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class BigMushroom : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Event;
//     public override bool HasUponPickupEffect => true;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new MaxHpVar(20m),
//         new CardsVar(2)
//     });
//     public override async Task AfterObtained()
//     {
//         await CreatureCmd.GainMaxHp(Owner.Creature, DynamicVars.MaxHp.BaseValue);
//         Grow();
//     }
//     public override Task AfterRoomEntered(AbstractRoom _)
//     {
//         Grow();
//         return Task.CompletedTask;
//     }
//     public override decimal ModifyHandDraw(Player player, decimal cardsToDraw)
//     {
//         if (player != Owner)
//         {
//             return cardsToDraw;
//         }
//         if (Owner.PlayerCombatState.TurnNumber != 1)
//         {
//             return cardsToDraw;
//         }
//         return cardsToDraw - (decimal)DynamicVars.Cards.IntValue;
//     }
//     private void Grow()
//     {
//         NCombatRoom.Instance?.GetCreatureNode(Owner.Creature)?.ScaleTo(1.5f, 0.0);
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct BigMushroom;

impl Hooks<RelicRef> for BigMushroom {}

impl RelicBehavior for BigMushroom {
    fn ported(&self) -> bool {
        false
    }
}
