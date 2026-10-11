// PORT-STATUS: stub
//! `StoneCracker` (relic). C# source: `src/MegaCrit.Sts2.Core.Models.Relics/StoneCracker.cs`
//
// Hooks overridden in C#: AfterRoomEntered
// Other overrides: Rarity
//
// namespace MegaCrit.Sts2.Core.Models.Relics;
// public sealed class StoneCracker : RelicModel
// {
//     public override RelicRarity Rarity => RelicRarity.Uncommon;
//     protected override IEnumerable<DynamicVar> CanonicalVars => new _003C_003Ez__ReadOnlySingleElementList<DynamicVar>(new CardsVar(2));
//     public override async Task AfterRoomEntered(AbstractRoom room)
//     {
//         if (room is CombatRoom)
//         {
//             Flash();
//             List<CardModel> cards = PileType.Draw.GetPile(Owner).Cards.Where((CardModel c) => c.IsUpgradable).ToList().StableShuffle(Owner.RunState.Rng.CombatCardSelection)
//                 .Take(DynamicVars.Cards.IntValue)
//                 .ToList();
//             CardCmd.Upgrade(cards, CardPreviewStyle.HorizontalLayout);
//             CardCmd.Preview(cards);
//             await Cmd.CustomScaledWait(0.5f, 1f);
//         }
//     }
// }

#[allow(unused_imports)]
use sts2_core::prelude::*;

pub struct StoneCracker;

impl Hooks<RelicRef> for StoneCracker {}

impl RelicBehavior for StoneCracker {
    fn ported(&self) -> bool {
        false
    }
}
