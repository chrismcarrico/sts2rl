// PORT-STATUS: stub
//! `EternalFeather` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/EternalFeather.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class EternalFeather : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlyArray<DynamicVar>(new DynamicVar[2]
//     {
//         new CardsVar(5),
//         new HealVar(3m)
//     });
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is RestSiteRoom)
//         {
//             Flash();
//             int num = PileType.Deck.GetPile(Owner).Cards.Count / DynamicVars.Cards.IntValue;
//             decimal healAmount = DynamicVars.Heal.BaseValue * (decimal)num;
//             await CreatureCmd.Heal(Owner.Creature, healAmount);
//             if (LocalContext.IsMe(Owner))
//             {
//                 PlayerFullscreenHealVfx.Play(Owner, healAmount, NRestSiteRoom.Instance);
//             }
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct EternalFeather;

impl Hooks<RelicRef> for EternalFeather {}

impl RelicBehavior for EternalFeather {
    fn ported(&self) -> bool {
        false
    }
}
